//! In-process event bus backed by a Tokio broadcast channel.
//!
//! Publishers attach an explicit audience (`recipients`); every WebSocket
//! connection subscribes and forwards only messages whose audience contains
//! its user id. The implementation is single-instance and can be replaced by
//! a Redis pub/sub adapter later behind the same [`EventBus`] trait.

use std::fmt;

use tokio::sync::broadcast;
use uuid::Uuid;
use vimto_common::ServerEvent;

/// Default broadcast channel capacity.
pub const DEFAULT_EVENT_BUS_CAPACITY: usize = 1024;

/// A published event plus its audience.
#[derive(Debug, Clone)]
pub struct BusMessage {
    /// User ids that should receive the event (deduplicated by publishers).
    pub recipients: Vec<Uuid>,
    /// Typed protocol event; serializes to the standard WS envelope.
    pub event: ServerEvent,
}

impl BusMessage {
    /// Whether this message is addressed to `user_id`.
    pub fn is_for(&self, user_id: Uuid) -> bool {
        self.recipients.contains(&user_id)
    }
}

/// Fan-out bus for server events.
pub trait EventBus: fmt::Debug + Send + Sync {
    /// Publish `event` to `recipients`. Publishing with no recipients is a
    /// no-op; publishing with no subscribers is allowed (events are dropped).
    fn publish(&self, recipients: Vec<Uuid>, event: ServerEvent);

    /// Create a new subscription for one WebSocket connection.
    fn subscribe(&self) -> broadcast::Receiver<BusMessage>;
}

/// Tokio broadcast-backed event bus.
#[derive(Debug)]
pub struct InMemoryEventBus {
    sender: broadcast::Sender<BusMessage>,
}

impl InMemoryEventBus {
    /// Create a bus with the given channel capacity (minimum 1).
    pub fn new(capacity: usize) -> Self {
        let (sender, _) = broadcast::channel(capacity.max(1));
        Self { sender }
    }

    /// Create a bus with [`DEFAULT_EVENT_BUS_CAPACITY`].
    pub fn with_default_capacity() -> Self {
        Self::new(DEFAULT_EVENT_BUS_CAPACITY)
    }

    /// Number of active subscribers.
    pub fn subscriber_count(&self) -> usize {
        self.sender.receiver_count()
    }
}

impl Default for InMemoryEventBus {
    fn default() -> Self {
        Self::with_default_capacity()
    }
}

impl EventBus for InMemoryEventBus {
    fn publish(&self, recipients: Vec<Uuid>, event: ServerEvent) {
        if recipients.is_empty() {
            return;
        }
        // An error only means there are currently no subscribers.
        let _ = self.sender.send(BusMessage { recipients, event });
    }

    fn subscribe(&self) -> broadcast::Receiver<BusMessage> {
        self.sender.subscribe()
    }
}

#[cfg(test)]
mod tests {
    use tokio::sync::broadcast::error::RecvError;
    use vimto_common::{PresenceStatus, PresenceUpdatedPayload, ServerEvent};

    use super::*;

    fn presence_event(user_id: Uuid, status: PresenceStatus) -> ServerEvent {
        ServerEvent::PresenceUpdated(PresenceUpdatedPayload { user_id, status })
    }

    #[tokio::test]
    async fn publish_delivers_recipients_and_event_to_each_subscriber() {
        let bus = InMemoryEventBus::new(16);
        let mut first = bus.subscribe();
        let mut second = bus.subscribe();
        assert_eq!(bus.subscriber_count(), 2);

        let alice = Uuid::now_v7();
        let bob = Uuid::now_v7();
        let event = presence_event(alice, PresenceStatus::Online);
        bus.publish(vec![alice, bob], event.clone());

        for receiver in [&mut first, &mut second] {
            let message = receiver.recv().await.expect("message");
            assert_eq!(message.recipients, vec![alice, bob]);
            assert_eq!(message.event, event);
            assert!(message.is_for(alice));
            assert!(message.is_for(bob));
            assert!(!message.is_for(Uuid::now_v7()));
        }

        // Empty recipient list publishes nothing.
        bus.publish(vec![], presence_event(alice, PresenceStatus::Offline));
        assert!(first.try_recv().is_err());
    }

    #[tokio::test]
    async fn publish_without_subscribers_is_a_noop() {
        let bus = InMemoryEventBus::with_default_capacity();
        bus.publish(
            vec![Uuid::now_v7()],
            presence_event(Uuid::now_v7(), PresenceStatus::Online),
        );
        assert_eq!(bus.subscriber_count(), 0);
    }

    #[tokio::test]
    async fn slow_subscriber_observes_lagged_error() {
        let bus = InMemoryEventBus::new(2);
        let mut receiver = bus.subscribe();
        let target = Uuid::now_v7();
        for _ in 0..3 {
            bus.publish(vec![target], presence_event(target, PresenceStatus::Online));
        }
        match receiver.recv().await {
            Err(RecvError::Lagged(skipped)) => assert!(skipped >= 1),
            other => panic!("expected Lagged error, got {other:?}"),
        }
    }
}
