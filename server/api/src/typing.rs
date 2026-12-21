//! In-memory coalescing for `typing.start` broadcasts.
//!
//! At most one `typing.started` event is published per `(user_id, channel_id)`
//! within the configured window (default 3 s). The map lives in-process
//! (single-instance) and is pruned as entries expire.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use uuid::Uuid;

/// Coalesces typing broadcasts per `(user_id, channel_id)`.
#[derive(Debug)]
pub struct TypingCoalescer {
    window: Duration,
    last_sent: Mutex<HashMap<(Uuid, Uuid), Instant>>,
}

impl TypingCoalescer {
    /// Create a coalescer with the given window. A zero window allows every
    /// event (effectively disabling coalescing).
    pub fn new(window: Duration) -> Self {
        Self {
            window,
            last_sent: Mutex::new(HashMap::new()),
        }
    }

    /// Configured coalescing window.
    pub fn window(&self) -> Duration {
        self.window
    }

    /// Whether a broadcast for `(user_id, channel_id)` is allowed now.
    ///
    /// When allowed, the current instant is recorded so further attempts
    /// within the window are dropped.
    pub fn allow(&self, user_id: Uuid, channel_id: Uuid) -> bool {
        self.allow_at(user_id, channel_id, Instant::now())
    }

    /// Deterministic variant of [`Self::allow`] with an explicit instant.
    pub fn allow_at(&self, user_id: Uuid, channel_id: Uuid, now: Instant) -> bool {
        let mut map = self
            .last_sent
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        // Opportunistically prune entries whose window has elapsed so the map
        // stays bounded by recently-active (user, channel) pairs.
        if map.len() > 64 {
            map.retain(|_, last| now.saturating_duration_since(*last) < self.window);
        }

        let key = (user_id, channel_id);
        if let Some(last) = map.get(&key)
            && now.saturating_duration_since(*last) < self.window
        {
            return false;
        }
        map.insert(key, now);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coalesces_per_user_and_channel_within_window() {
        let coalescer = TypingCoalescer::new(Duration::from_secs(3));
        let user_a = Uuid::now_v7();
        let user_b = Uuid::now_v7();
        let channel_1 = Uuid::now_v7();
        let channel_2 = Uuid::now_v7();
        let t0 = Instant::now();

        assert!(coalescer.allow_at(user_a, channel_1, t0));
        // Same pair inside the window is dropped.
        assert!(!coalescer.allow_at(user_a, channel_1, t0 + Duration::from_millis(1)));
        assert!(!coalescer.allow_at(user_a, channel_1, t0 + Duration::from_millis(2999)));

        // Independent keys are unaffected.
        assert!(coalescer.allow_at(user_b, channel_1, t0 + Duration::from_millis(10)));
        assert!(coalescer.allow_at(user_a, channel_2, t0 + Duration::from_millis(10)));

        // Once the window has elapsed the pair is allowed again.
        assert!(coalescer.allow_at(user_a, channel_1, t0 + Duration::from_secs(3)));
        assert!(!coalescer.allow_at(user_a, channel_1, t0 + Duration::from_millis(3500)));
        assert!(coalescer.allow_at(user_a, channel_1, t0 + Duration::from_secs(6)));
    }

    #[test]
    fn zero_window_allows_every_event_and_default_is_three_seconds() {
        let coalescer = TypingCoalescer::new(Duration::ZERO);
        let user = Uuid::now_v7();
        let channel = Uuid::now_v7();
        let t0 = Instant::now();
        for _ in 0..5 {
            assert!(coalescer.allow_at(user, channel, t0));
        }
        assert_eq!(
            crate::config::DEFAULT_TYPING_COALESCE_WINDOW,
            Duration::from_secs(3)
        );
    }
}
