//! In-memory presence registry with connection refcounts and a grace window.
//!
//! A user is considered online while they have at least one live WebSocket
//! connection **or** while the offline grace window after their last
//! disconnect is still pending. Reconnecting during the grace window cancels
//! the pending offline transition (generation counter), so the user never
//! appears to go offline. When the window elapses and the user still has no
//! connections, the store marks them offline and invokes the configured
//! offline callback; the server layer uses that callback to compute
//! recipients and publish `presence.updated`.
//!
//! Single-instance and in-process; swappable for Redis presence with TTLs
//! later.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use tokio::time::sleep;
use uuid::Uuid;

/// Callback invoked when a user actually transitions to offline after the
/// grace window. It must be non-blocking (the server implementation spawns
/// the async publication work).
pub type OfflineCallback = Arc<dyn Fn(Uuid) + Send + Sync>;

/// Result of registering a connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConnectOutcome {
    /// `true` only for the transition from offline to online (first
    /// connection while the user was not already online/within grace).
    pub became_online: bool,
}

/// Result of unregistering a connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DisconnectOutcome {
    /// `true` when this disconnect removed the user's last active connection
    /// and scheduled the offline grace transition. The user is still
    /// considered online until the grace window elapses.
    pub went_offline_now: bool,
}

/// Presence registry for live WebSocket connections.
pub trait PresenceStore: fmt::Debug + Send + Sync {
    /// Register a connection for `user_id`.
    fn connect(&self, user_id: Uuid, connection_id: Uuid) -> ConnectOutcome;

    /// Unregister a connection for `user_id`. If it was the last connection,
    /// schedule the offline transition after the grace window.
    fn disconnect(&self, user_id: Uuid, connection_id: Uuid) -> DisconnectOutcome;

    /// Whether `user_id` is currently online (connected or within grace).
    fn is_online(&self, user_id: Uuid) -> bool;

    /// All currently online user ids (sorted for deterministic output).
    fn online_user_ids(&self) -> Vec<Uuid>;
}

#[derive(Debug)]
struct UserPresence {
    connections: HashSet<Uuid>,
    online: bool,
    generation: u64,
}

#[derive(Debug)]
struct PresenceState {
    users: HashMap<Uuid, UserPresence>,
    next_generation: u64,
}

struct PresenceInner {
    state: Mutex<PresenceState>,
    grace: Duration,
    on_offline: OnceLock<OfflineCallback>,
}

impl PresenceInner {
    fn lock(&self) -> std::sync::MutexGuard<'_, PresenceState> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// In-process presence store with a configurable grace window.
#[derive(Clone)]
pub struct InMemoryPresenceStore {
    inner: Arc<PresenceInner>,
}

impl fmt::Debug for InMemoryPresenceStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("InMemoryPresenceStore")
            .field("grace", &self.inner.grace)
            .field(
                "has_offline_callback",
                &self.inner.on_offline.get().is_some(),
            )
            .finish()
    }
}

impl InMemoryPresenceStore {
    /// Create a store with the given offline grace window.
    pub fn new(grace: Duration) -> Self {
        Self {
            inner: Arc::new(PresenceInner {
                state: Mutex::new(PresenceState {
                    users: HashMap::new(),
                    next_generation: 0,
                }),
                grace,
                on_offline: OnceLock::new(),
            }),
        }
    }

    /// Attach the offline callback (builder style). Only the first callback
    /// set is used.
    pub fn with_offline_callback(self, callback: OfflineCallback) -> Self {
        let _ = self.inner.on_offline.set(callback);
        self
    }

    /// Attach the offline callback in place. Only the first callback set is
    /// used.
    pub fn set_offline_callback(&self, callback: OfflineCallback) {
        let _ = self.inner.on_offline.set(callback);
    }

    /// Configured grace window.
    pub fn grace(&self) -> Duration {
        self.inner.grace
    }

    fn schedule_offline(inner: Arc<PresenceInner>, user_id: Uuid, generation: u64) {
        let grace = inner.grace;
        tokio::spawn(async move {
            sleep(grace).await;
            let went_offline = {
                let mut state = inner.lock();
                match state.users.get_mut(&user_id) {
                    Some(entry)
                        if entry.online
                            && entry.connections.is_empty()
                            && entry.generation == generation =>
                    {
                        entry.online = false;
                        true
                    }
                    _ => false,
                }
            };
            if went_offline {
                tracing::debug!(%user_id, "presence: user went offline after grace window");
                if let Some(callback) = inner.on_offline.get() {
                    callback(user_id);
                }
            }
        });
    }
}

impl PresenceStore for InMemoryPresenceStore {
    fn connect(&self, user_id: Uuid, connection_id: Uuid) -> ConnectOutcome {
        let mut state = self.inner.lock();
        if state
            .users
            .get(&user_id)
            .is_some_and(|entry| entry.connections.contains(&connection_id))
        {
            return ConnectOutcome {
                became_online: false,
            };
        }

        // Any new connection invalidates a pending offline timer.
        state.next_generation = state.next_generation.wrapping_add(1);
        let generation = state.next_generation;

        let entry = state.users.entry(user_id).or_insert_with(|| UserPresence {
            connections: HashSet::new(),
            online: false,
            generation: 0,
        });
        entry.connections.insert(connection_id);
        entry.generation = generation;
        let became_online = !entry.online;
        entry.online = true;
        ConnectOutcome { became_online }
    }

    fn disconnect(&self, user_id: Uuid, connection_id: Uuid) -> DisconnectOutcome {
        let mut state = self.inner.lock();
        let last_connection_dropped = {
            let Some(entry) = state.users.get_mut(&user_id) else {
                return DisconnectOutcome {
                    went_offline_now: false,
                };
            };
            if !entry.connections.remove(&connection_id) {
                return DisconnectOutcome {
                    went_offline_now: false,
                };
            }
            entry.online && entry.connections.is_empty()
        };

        if !last_connection_dropped {
            return DisconnectOutcome {
                went_offline_now: false,
            };
        }

        // Schedule the offline transition; bump the generation so a reconnect
        // during the grace window cancels this timer.
        state.next_generation = state.next_generation.wrapping_add(1);
        let generation = state.next_generation;
        if let Some(entry) = state.users.get_mut(&user_id) {
            entry.generation = generation;
        }
        let inner = Arc::clone(&self.inner);
        Self::schedule_offline(inner, user_id, generation);
        DisconnectOutcome {
            went_offline_now: true,
        }
    }

    fn is_online(&self, user_id: Uuid) -> bool {
        self.inner
            .lock()
            .users
            .get(&user_id)
            .is_some_and(|entry| entry.online)
    }

    fn online_user_ids(&self) -> Vec<Uuid> {
        let mut ids: Vec<Uuid> = self
            .inner
            .lock()
            .users
            .iter()
            .filter(|(_, entry)| entry.online)
            .map(|(user_id, _)| *user_id)
            .collect();
        ids.sort_unstable();
        ids
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex as StdMutex;
    use std::time::Duration;

    use super::*;

    fn callback_log() -> (OfflineCallback, Arc<StdMutex<Vec<Uuid>>>) {
        let log = Arc::new(StdMutex::new(Vec::new()));
        let log_for_callback = Arc::clone(&log);
        let callback: OfflineCallback = Arc::new(move |user_id| {
            log_for_callback
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .push(user_id);
        });
        (callback, log)
    }

    #[tokio::test]
    async fn connect_disconnect_refcounts_and_grace_offline_callback() {
        let (callback, offline_log) = callback_log();
        let store =
            InMemoryPresenceStore::new(Duration::from_millis(80)).with_offline_callback(callback);
        let user = Uuid::now_v7();
        let other = Uuid::now_v7();
        let c1 = Uuid::new_v4();
        let c2 = Uuid::new_v4();

        assert!(!store.is_online(user));
        assert_eq!(
            store.connect(user, c1),
            ConnectOutcome {
                became_online: true
            }
        );
        assert!(store.is_online(user));
        assert_eq!(store.online_user_ids(), vec![user]);

        // Duplicate connection id is a harmless no-op.
        assert_eq!(
            store.connect(user, c1),
            ConnectOutcome {
                became_online: false
            }
        );

        // Second connection: not a new online transition.
        assert_eq!(
            store.connect(user, c2),
            ConnectOutcome {
                became_online: false
            }
        );
        assert_eq!(
            store.connect(other, Uuid::new_v4()),
            ConnectOutcome {
                became_online: true
            }
        );
        let mut expected_online = vec![user, other];
        expected_online.sort_unstable();
        assert_eq!(store.online_user_ids(), expected_online);

        // Dropping one of two connections keeps the user online.
        assert_eq!(
            store.disconnect(user, c1),
            DisconnectOutcome {
                went_offline_now: false
            }
        );
        assert!(store.is_online(user));

        // Dropping the last connection schedules the grace transition; the
        // user is still considered online during the window.
        assert_eq!(
            store.disconnect(user, c2),
            DisconnectOutcome {
                went_offline_now: true
            }
        );
        assert!(store.is_online(user));
        assert!(offline_log.lock().unwrap().is_empty());

        // After the grace window the user is offline and the callback fired
        // exactly once.
        tokio::time::sleep(Duration::from_millis(220)).await;
        assert!(!store.is_online(user));
        assert_eq!(*offline_log.lock().unwrap(), vec![user]);
        assert_eq!(store.online_user_ids(), vec![other]);

        // Unknown / already-removed connection disconnects are no-ops.
        assert_eq!(
            store.disconnect(user, c2),
            DisconnectOutcome {
                went_offline_now: false
            }
        );
        assert_eq!(
            store.disconnect(Uuid::now_v7(), Uuid::new_v4()),
            DisconnectOutcome {
                went_offline_now: false
            }
        );
    }

    #[tokio::test]
    async fn reconnect_within_grace_cancels_offline_transition() {
        let (callback, offline_log) = callback_log();
        let store =
            InMemoryPresenceStore::new(Duration::from_millis(140)).with_offline_callback(callback);
        let user = Uuid::now_v7();
        let c1 = Uuid::new_v4();
        let c2 = Uuid::new_v4();

        assert!(store.connect(user, c1).became_online);
        assert!(store.disconnect(user, c1).went_offline_now);

        // Reconnect inside the grace window: user never went offline, so this
        // is not a new online transition.
        tokio::time::sleep(Duration::from_millis(40)).await;
        assert_eq!(
            store.connect(user, c2),
            ConnectOutcome {
                became_online: false
            }
        );
        assert!(store.is_online(user));

        // Wait past the original grace deadline: the old timer was cancelled.
        tokio::time::sleep(Duration::from_millis(220)).await;
        assert!(store.is_online(user));
        assert!(offline_log.lock().unwrap().is_empty());

        // A later last-disconnect schedules a fresh grace transition.
        assert!(store.disconnect(user, c2).went_offline_now);
        tokio::time::sleep(Duration::from_millis(240)).await;
        assert!(!store.is_online(user));
        assert_eq!(*offline_log.lock().unwrap(), vec![user]);
    }

    #[tokio::test]
    async fn going_offline_then_online_again_is_a_new_transition() {
        let (callback, offline_log) = callback_log();
        let store =
            InMemoryPresenceStore::new(Duration::from_millis(50)).with_offline_callback(callback);
        let user = Uuid::now_v7();
        let c1 = Uuid::new_v4();
        let c2 = Uuid::new_v4();

        assert!(store.connect(user, c1).became_online);
        assert!(store.disconnect(user, c1).went_offline_now);
        tokio::time::sleep(Duration::from_millis(180)).await;
        assert!(!store.is_online(user));
        assert_eq!(offline_log.lock().unwrap().len(), 1);

        assert_eq!(
            store.connect(user, c2),
            ConnectOutcome {
                became_online: true
            }
        );
        assert!(store.is_online(user));
    }
}
