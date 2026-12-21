//! Single-use, short-lived WebSocket tickets stored in memory.
//!
//! Only SHA-256 hashes of tickets are kept as map keys; the plaintext ticket
//! is returned to the caller once and never stored or logged. The store is
//! single-instance and can be swapped for a Redis-backed adapter later.

use std::collections::HashMap;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use rand::{RngCore, rngs::OsRng};
use sha2::{Digest, Sha256};
use uuid::Uuid;

/// Boxed `Send` future used by object-safe async traits.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Number of random bytes in a WebSocket ticket.
pub const TICKET_BYTES: usize = 32;
/// Default cap on outstanding (unconsumed, unexpired) tickets per user.
pub const DEFAULT_MAX_TICKETS_PER_USER: usize = 20;

/// Single-use WebSocket ticket store.
pub trait TicketStore: fmt::Debug + Send + Sync {
    /// Issue a new opaque ticket for `user_id`.
    ///
    /// Returns `(ticket, expires_in_secs)`. Issuing beyond the per-user cap
    /// evicts the user's oldest outstanding ticket(s).
    fn issue<'a>(&'a self, user_id: Uuid) -> BoxFuture<'a, (String, u64)>;

    /// Atomically consume a ticket. Returns the owning user id once, or `None`
    /// if the ticket is unknown, expired, or already used.
    fn consume<'a>(&'a self, ticket: &'a str) -> BoxFuture<'a, Option<Uuid>>;
}

/// Generate a fresh opaque ticket: 32 random bytes, base64url without padding
/// (43 characters).
pub fn generate_ticket() -> String {
    let mut bytes = [0u8; TICKET_BYTES];
    OsRng.fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

/// SHA-256 hash of a ticket, used as the in-memory map key.
pub fn hash_ticket(ticket: &str) -> [u8; 32] {
    Sha256::digest(ticket.as_bytes()).into()
}

#[derive(Debug, Clone)]
struct TicketEntry {
    user_id: Uuid,
    expires_at: Instant,
    sequence: u64,
}

#[derive(Debug)]
struct TicketState {
    tickets: HashMap<[u8; 32], TicketEntry>,
    next_sequence: u64,
}

impl TicketState {
    fn prune_expired(&mut self, now: Instant) {
        self.tickets.retain(|_, entry| entry.expires_at > now);
    }

    fn count_for_user(&self, user_id: Uuid) -> usize {
        self.tickets
            .values()
            .filter(|entry| entry.user_id == user_id)
            .count()
    }

    fn oldest_key_for_user(&self, user_id: Uuid) -> Option<[u8; 32]> {
        self.tickets
            .iter()
            .filter(|(_, entry)| entry.user_id == user_id)
            .min_by_key(|(_, entry)| entry.sequence)
            .map(|(key, _)| *key)
    }
}

#[derive(Debug)]
struct TicketInner {
    state: Mutex<TicketState>,
    ttl: Duration,
    max_per_user: usize,
}

impl TicketInner {
    fn lock(&self) -> std::sync::MutexGuard<'_, TicketState> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// In-process ticket store.
#[derive(Debug, Clone)]
pub struct InMemoryTicketStore {
    inner: Arc<TicketInner>,
}

impl InMemoryTicketStore {
    /// Create a store with the given ticket TTL and the default per-user cap
    /// ([`DEFAULT_MAX_TICKETS_PER_USER`]).
    pub fn new(ttl: Duration) -> Self {
        Self::with_max_per_user(ttl, DEFAULT_MAX_TICKETS_PER_USER)
    }

    /// Create a store with an explicit per-user cap (minimum 1).
    pub fn with_max_per_user(ttl: Duration, max_per_user: usize) -> Self {
        Self {
            inner: Arc::new(TicketInner {
                state: Mutex::new(TicketState {
                    tickets: HashMap::new(),
                    next_sequence: 0,
                }),
                ttl,
                max_per_user: max_per_user.max(1),
            }),
        }
    }

    /// Configured ticket lifetime.
    pub fn ttl(&self) -> Duration {
        self.inner.ttl
    }

    /// Number of outstanding (unexpired, unconsumed) tickets, after pruning.
    pub fn outstanding_count(&self) -> usize {
        let now = Instant::now();
        let mut state = self.inner.lock();
        state.prune_expired(now);
        state.tickets.len()
    }
}

impl TicketStore for InMemoryTicketStore {
    fn issue<'a>(&'a self, user_id: Uuid) -> BoxFuture<'a, (String, u64)> {
        Box::pin(async move {
            let now = Instant::now();
            let expires_at = now + self.inner.ttl;
            let mut state = self.inner.lock();
            state.prune_expired(now);

            // Evict this user's oldest outstanding tickets to stay under cap.
            while state.count_for_user(user_id) >= self.inner.max_per_user {
                let Some(oldest_key) = state.oldest_key_for_user(user_id) else {
                    break;
                };
                state.tickets.remove(&oldest_key);
            }

            loop {
                let ticket = generate_ticket();
                let key = hash_ticket(&ticket);
                if state.tickets.contains_key(&key) {
                    continue; // astronomically unlikely hash collision
                }
                let sequence = state.next_sequence;
                state.next_sequence = state.next_sequence.wrapping_add(1);
                state.tickets.insert(
                    key,
                    TicketEntry {
                        user_id,
                        expires_at,
                        sequence,
                    },
                );
                return (ticket, self.inner.ttl.as_secs());
            }
        })
    }

    fn consume<'a>(&'a self, ticket: &'a str) -> BoxFuture<'a, Option<Uuid>> {
        Box::pin(async move {
            let key = hash_ticket(ticket);
            let now = Instant::now();
            let mut state = self.inner.lock();
            state.prune_expired(now);
            state.tickets.remove(&key).map(|entry| entry.user_id)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn issued_tickets_have_expected_shape_length_and_entropy() {
        let store = InMemoryTicketStore::new(Duration::from_secs(60));
        let user = Uuid::now_v7();
        let (first, expires_in) = store.issue(user).await;
        let (second, _) = store.issue(user).await;

        assert_eq!(expires_in, 60);
        assert_ne!(first, second);
        for ticket in [&first, &second] {
            assert_eq!(ticket.len(), 43);
            assert!(
                ticket
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
            );
            assert!(!ticket.contains('='));
            let decoded = URL_SAFE_NO_PAD
                .decode(ticket.as_bytes())
                .expect("base64url decodes");
            assert_eq!(decoded.len(), TICKET_BYTES);
        }
        assert_eq!(store.outstanding_count(), 2);
    }

    #[tokio::test]
    async fn consume_is_atomic_single_use_and_returns_owner() {
        let store = InMemoryTicketStore::new(Duration::from_secs(60));
        let alice = Uuid::now_v7();
        let bob = Uuid::now_v7();
        let (alice_ticket, _) = store.issue(alice).await;
        let (bob_ticket, _) = store.issue(bob).await;

        assert_eq!(store.consume(&alice_ticket).await, Some(alice));
        assert_eq!(store.consume(&alice_ticket).await, None);
        assert_eq!(store.consume(&bob_ticket).await, Some(bob));
        assert_eq!(store.consume("not-a-real-ticket").await, None);
        assert_eq!(store.consume("").await, None);

        // Concurrent consume of the same ticket: exactly one winner.
        let (ticket, _) = store.issue(alice).await;
        let (first, second) = tokio::join!(store.consume(&ticket), store.consume(&ticket));
        assert_eq!(
            [first, second]
                .iter()
                .filter(|result| result.is_some())
                .count(),
            1
        );
    }

    #[tokio::test]
    async fn expired_tickets_are_rejected() {
        let store = InMemoryTicketStore::new(Duration::from_millis(40));
        let user = Uuid::now_v7();
        let (ticket, _) = store.issue(user).await;
        tokio::time::sleep(Duration::from_millis(120)).await;
        assert_eq!(store.consume(&ticket).await, None);
        assert_eq!(store.outstanding_count(), 0);

        // A zero TTL ticket is unusable immediately.
        let zero = InMemoryTicketStore::new(Duration::ZERO);
        let (ticket, expires_in) = zero.issue(user).await;
        assert_eq!(expires_in, 0);
        assert_eq!(zero.consume(&ticket).await, None);
    }

    #[tokio::test]
    async fn per_user_cap_evicts_oldest_and_does_not_affect_other_users() {
        let store = InMemoryTicketStore::with_max_per_user(Duration::from_secs(60), 3);
        let alice = Uuid::now_v7();
        let bob = Uuid::now_v7();

        let (bob_ticket, _) = store.issue(bob).await;
        let (t1, _) = store.issue(alice).await;
        let (t2, _) = store.issue(alice).await;
        let (t3, _) = store.issue(alice).await;
        assert_eq!(store.outstanding_count(), 4);

        // Fourth ticket for Alice evicts the oldest (t1).
        let (t4, _) = store.issue(alice).await;
        assert_eq!(store.outstanding_count(), 4);
        assert_eq!(store.consume(&t1).await, None);
        assert_eq!(store.consume(&t2).await, Some(alice));
        assert_eq!(store.consume(&t3).await, Some(alice));
        assert_eq!(store.consume(&t4).await, Some(alice));
        // Bob's ticket survived Alice's eviction.
        assert_eq!(store.consume(&bob_ticket).await, Some(bob));
    }

    #[tokio::test]
    async fn default_cap_is_twenty_per_user() {
        assert_eq!(DEFAULT_MAX_TICKETS_PER_USER, 20);
        let store = InMemoryTicketStore::new(Duration::from_secs(60));
        let user = Uuid::now_v7();
        let mut tickets = Vec::new();
        for _ in 0..21 {
            let (ticket, _) = store.issue(user).await;
            tickets.push(ticket);
        }
        assert_eq!(store.outstanding_count(), 20);
        assert_eq!(store.consume(&tickets[0]).await, None);
        assert_eq!(store.consume(&tickets[1]).await, Some(user));
        assert_eq!(store.consume(&tickets[20]).await, Some(user));
    }
}
