//! In-process rate limiting behind a trait.
//!
//! The limiter is a sliding-window log: each key keeps the timestamps of
//! recorded hits inside the current window. Every auth route class gets its
//! own key namespace so limits never bleed across endpoints. The trait allows
//! swapping in a shared (Redis-backed) limiter later without touching
//! handlers.
//!
//! Two modes are supported:
//! - consume-on-request ([`RateLimiter::consume`]) for register and refresh;
//! - failure accounting ([`RateLimiter::check`] before authentication, then
//!   [`RateLimiter::record`] only when authentication fails) for login, so
//!   successful logins never consume slots and cannot lock out an account.

use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// One rate-limit rule: at most `max_requests` recorded hits per
/// `window_secs` seconds. A `max_requests` of `0` disables the rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateLimitConfig {
    pub max_requests: u32,
    pub window_secs: u64,
}

impl RateLimitConfig {
    /// Construct a rule.
    pub const fn new(max_requests: u32, window_secs: u64) -> Self {
        Self {
            max_requests,
            window_secs,
        }
    }

    /// Window length as a [`Duration`].
    pub const fn window(&self) -> Duration {
        Duration::from_secs(self.window_secs)
    }
}

/// Default auth rate limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateLimits {
    /// `POST /v1/auth/register`: 5 per hour per client IP.
    pub register_per_ip: RateLimitConfig,
    /// `POST /v1/auth/login`: 10 failed logins per 5 minutes per client IP.
    pub login_per_ip: RateLimitConfig,
    /// `POST /v1/auth/login`: 5 failed logins per 5 minutes per lowercased
    /// username.
    pub login_per_username: RateLimitConfig,
    /// `POST /v1/auth/refresh`: 60 per 5 minutes per client IP.
    pub refresh_per_ip: RateLimitConfig,
    /// `POST /v1/communities/join`: 10 per 5 minutes per client IP.
    pub join_per_ip: RateLimitConfig,
    /// `POST /v1/auth/ws-ticket`: 30 per 5 minutes per user.
    pub ws_ticket_per_user: RateLimitConfig,
    /// `POST /v1/channels/{id}/messages`: 60 per 1 minute per user.
    pub message_send_per_user: RateLimitConfig,
    /// `POST /v1/friends/requests`: 20 per 1 hour per user.
    pub friend_request_per_user: RateLimitConfig,
    /// `GET /v1/users?query=`: 60 per 1 minute per user.
    pub user_search_per_user: RateLimitConfig,
    /// `POST /v1/channels/{id}/voice/join`: 30 per 5 minutes per user.
    pub voice_join_per_user: RateLimitConfig,
    /// `POST /v1/calls`: 30 per 5 minutes per user.
    pub call_create_per_user: RateLimitConfig,
    /// `POST /v1/push/subscriptions`: 20 per 1 hour per user.
    pub push_subscribe_per_user: RateLimitConfig,
    /// `POST /v1/dms`: 60 per 1 hour per user.
    pub dm_open_per_user: RateLimitConfig,
    /// `POST /v1/dms/{id}/messages`: 60 per 1 minute per user.
    pub dm_send_per_user: RateLimitConfig,
}

impl Default for RateLimits {
    fn default() -> Self {
        Self {
            register_per_ip: RateLimitConfig::new(5, 60 * 60),
            login_per_ip: RateLimitConfig::new(10, 5 * 60),
            login_per_username: RateLimitConfig::new(5, 5 * 60),
            refresh_per_ip: RateLimitConfig::new(60, 5 * 60),
            join_per_ip: RateLimitConfig::new(10, 5 * 60),
            ws_ticket_per_user: RateLimitConfig::new(30, 5 * 60),
            message_send_per_user: RateLimitConfig::new(60, 60),
            friend_request_per_user: RateLimitConfig::new(20, 60 * 60),
            user_search_per_user: RateLimitConfig::new(60, 60),
            voice_join_per_user: RateLimitConfig::new(30, 5 * 60),
            call_create_per_user: RateLimitConfig::new(30, 5 * 60),
            push_subscribe_per_user: RateLimitConfig::new(20, 60 * 60),
            dm_open_per_user: RateLimitConfig::new(60, 60 * 60),
            dm_send_per_user: RateLimitConfig::new(60, 60),
        }
    }
}

/// Result of a rate-limit check.
pub trait RateLimiter: fmt::Debug + Send + Sync {
    /// Check whether `key` is currently exhausted without recording anything.
    ///
    /// Returns `None` when a request may proceed, or `Some(wait)` with the
    /// time until the oldest recorded hit leaves the window.
    fn check(&self, key: &str, limit: RateLimitConfig) -> Option<Duration>;

    /// Atomically check and record one hit (consume-on-request routes).
    ///
    /// Returns `Ok(())` when allowed, or `Err(wait)` with the time until the
    /// window frees a slot.
    fn consume(&self, key: &str, limit: RateLimitConfig) -> Result<(), Duration>;

    /// Record one failed attempt for an already-checked key.
    ///
    /// No-op when the rule is disabled or the window already holds the
    /// maximum number of hits (so the oldest timestamp, and therefore
    /// `Retry-After`, is preserved).
    fn record(&self, key: &str, limit: RateLimitConfig);
}

#[derive(Debug)]
struct Window {
    window: Duration,
    hits: VecDeque<Instant>,
}

impl Window {
    fn new(window: Duration) -> Self {
        Self {
            window,
            hits: VecDeque::new(),
        }
    }

    fn prune(&mut self, now: Instant) {
        while let Some(front) = self.hits.front() {
            if now.saturating_duration_since(*front) >= self.window {
                self.hits.pop_front();
            } else {
                break;
            }
        }
    }

    fn is_stale(&self, now: Instant) -> bool {
        match self.hits.back() {
            Some(back) => now.saturating_duration_since(*back) >= self.window,
            None => true,
        }
    }

    fn retry_after(&self, now: Instant) -> Option<Duration> {
        let oldest = self.hits.front().copied()?;
        Some((oldest + self.window).saturating_duration_since(now))
    }
}

#[derive(Debug)]
struct LimiterState {
    windows: HashMap<String, Window>,
    last_prune: Instant,
}

/// In-process sliding-window-log rate limiter.
#[derive(Debug)]
pub struct InMemoryRateLimiter {
    state: Mutex<LimiterState>,
}

/// How often expired keys are swept out of the map.
const PRUNE_INTERVAL: Duration = Duration::from_secs(60);

impl Default for InMemoryRateLimiter {
    fn default() -> Self {
        Self::new()
    }
}

impl InMemoryRateLimiter {
    /// Create an empty limiter.
    pub fn new() -> Self {
        Self {
            state: Mutex::new(LimiterState {
                windows: HashMap::new(),
                last_prune: Instant::now(),
            }),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, LimiterState> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn prune_expired(state: &mut LimiterState, now: Instant) {
        if now.saturating_duration_since(state.last_prune) >= PRUNE_INTERVAL {
            state.windows.retain(|_, entry| !entry.is_stale(now));
            state.last_prune = now;
        }
    }

    /// Check a limit at an explicit instant without recording a hit.
    ///
    /// `None` means allowed; `Some(wait)` means the key is exhausted.
    pub fn check_at(&self, key: &str, limit: RateLimitConfig, now: Instant) -> Option<Duration> {
        if limit.max_requests == 0 || limit.window_secs == 0 {
            return None;
        }
        let window = limit.window();
        let mut state = self.lock();
        Self::prune_expired(&mut state, now);
        let entry = state.windows.get_mut(key)?;
        entry.window = window;
        entry.prune(now);
        if entry.hits.len() >= limit.max_requests as usize {
            entry.retry_after(now)
        } else {
            None
        }
    }

    /// Check and record one hit at an explicit instant.
    pub fn consume_at(
        &self,
        key: &str,
        limit: RateLimitConfig,
        now: Instant,
    ) -> Result<(), Duration> {
        if limit.max_requests == 0 || limit.window_secs == 0 {
            return Ok(());
        }
        let window = limit.window();
        let mut state = self.lock();
        Self::prune_expired(&mut state, now);
        let entry = state
            .windows
            .entry(key.to_owned())
            .or_insert_with(|| Window::new(window));
        entry.window = window;
        entry.prune(now);
        if entry.hits.len() >= limit.max_requests as usize {
            return Err(entry.retry_after(now).unwrap_or_default());
        }
        entry.hits.push_back(now);
        Ok(())
    }

    /// Record one failed attempt at an explicit instant.
    pub fn record_at(&self, key: &str, limit: RateLimitConfig, now: Instant) {
        if limit.max_requests == 0 || limit.window_secs == 0 {
            return;
        }
        let window = limit.window();
        let mut state = self.lock();
        Self::prune_expired(&mut state, now);
        let entry = state
            .windows
            .entry(key.to_owned())
            .or_insert_with(|| Window::new(window));
        entry.window = window;
        entry.prune(now);
        // Keep the oldest `max_requests` hits so Retry-After stays anchored
        // to the hit that will actually free a slot.
        if entry.hits.len() < limit.max_requests as usize {
            entry.hits.push_back(now);
        }
    }
}

impl RateLimiter for InMemoryRateLimiter {
    fn check(&self, key: &str, limit: RateLimitConfig) -> Option<Duration> {
        self.check_at(key, limit, Instant::now())
    }

    fn consume(&self, key: &str, limit: RateLimitConfig) -> Result<(), Duration> {
        self.consume_at(key, limit, Instant::now())
    }

    fn record(&self, key: &str, limit: RateLimitConfig) {
        self.record_at(key, limit, Instant::now());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_up_to_limit_then_rejects_with_retry_after() {
        let limiter = InMemoryRateLimiter::new();
        let t0 = Instant::now();
        let limit = RateLimitConfig::new(2, 10);

        assert!(limiter.consume_at("k", limit, t0).is_ok());
        assert!(
            limiter
                .consume_at("k", limit, t0 + Duration::from_secs(3))
                .is_ok()
        );

        // Third hit at t0 + 4s: the first slot frees at t0 + 10s (6s wait).
        let wait = limiter
            .consume_at("k", limit, t0 + Duration::from_secs(4))
            .expect_err("third request should be limited");
        assert_eq!(wait, Duration::from_secs(6));

        // At t0 + 10s the first hit expires, so one request is allowed.
        assert!(
            limiter
                .consume_at("k", limit, t0 + Duration::from_secs(10))
                .is_ok()
        );
    }

    #[test]
    fn failure_accounting_only_counts_recorded_hits_and_recovers_after_window() {
        let limiter = InMemoryRateLimiter::new();
        let t0 = Instant::now();
        let limit = RateLimitConfig::new(3, 60);

        // Checking alone never records anything, no matter how often.
        for _ in 0..10 {
            assert!(limiter.check_at("user", limit, t0).is_none());
        }
        assert!(limiter.state.lock().unwrap().windows.is_empty());

        // Two failures stay under the limit.
        limiter.record_at("user", limit, t0);
        limiter.record_at("user", limit, t0 + Duration::from_secs(1));
        assert!(
            limiter
                .check_at("user", limit, t0 + Duration::from_secs(2))
                .is_none()
        );

        // A third failure exhausts the bucket; Retry-After counts to the
        // oldest recorded failure leaving the 60s window.
        limiter.record_at("user", limit, t0 + Duration::from_secs(2));
        let wait = limiter
            .check_at("user", limit, t0 + Duration::from_secs(3))
            .expect("bucket should be exhausted");
        assert_eq!(wait, Duration::from_secs(57));
        assert!(
            limiter
                .consume_at("user", limit, t0 + Duration::from_secs(3))
                .is_err()
        );

        // Further record attempts do not move the oldest timestamp.
        limiter.record_at("user", limit, t0 + Duration::from_secs(4));
        assert_eq!(
            limiter
                .check_at("user", limit, t0 + Duration::from_secs(5))
                .expect("still exhausted"),
            Duration::from_secs(55)
        );

        // Once the oldest failure leaves the window a slot is free again.
        assert!(
            limiter
                .check_at("user", limit, t0 + Duration::from_secs(60))
                .is_none()
        );
        assert!(
            limiter
                .consume_at("user", limit, t0 + Duration::from_secs(60))
                .is_ok()
        );
    }

    #[test]
    fn keys_are_independent_and_zero_limit_disables() {
        let limiter = InMemoryRateLimiter::new();
        let t0 = Instant::now();
        let limit = RateLimitConfig::new(1, 60);

        assert!(limiter.consume_at("a", limit, t0).is_ok());
        assert!(limiter.consume_at("a", limit, t0).is_err());
        assert!(limiter.consume_at("b", limit, t0).is_ok());

        let disabled = RateLimitConfig::new(0, 60);
        for _ in 0..100 {
            assert!(limiter.check_at("c", disabled, t0).is_none());
            assert!(limiter.consume_at("c", disabled, t0).is_ok());
            limiter.record_at("c", disabled, t0);
        }
        assert!(!limiter.state.lock().unwrap().windows.contains_key("c"));
    }

    #[test]
    fn stale_keys_are_pruned_periodically() {
        let limiter = InMemoryRateLimiter::new();
        let t0 = Instant::now();
        let limit = RateLimitConfig::new(1, 5);
        assert!(limiter.consume_at("old", limit, t0).is_ok());
        assert_eq!(limiter.state.lock().unwrap().windows.len(), 1);

        // Past PRUNE_INTERVAL and past the 5s window: the key is swept.
        assert!(
            limiter
                .consume_at("new", limit, t0 + PRUNE_INTERVAL + Duration::from_secs(1))
                .is_ok()
        );
        let state = limiter.state.lock().unwrap();
        assert!(!state.windows.contains_key("old"));
        assert!(state.windows.contains_key("new"));
    }

    #[test]
    fn default_limits_match_contract() {
        let limits = RateLimits::default();
        assert_eq!(limits.register_per_ip, RateLimitConfig::new(5, 3600));
        assert_eq!(limits.login_per_ip, RateLimitConfig::new(10, 300));
        assert_eq!(limits.login_per_username, RateLimitConfig::new(5, 300));
        assert_eq!(limits.refresh_per_ip, RateLimitConfig::new(60, 300));
        assert_eq!(limits.join_per_ip, RateLimitConfig::new(10, 300));
        assert_eq!(limits.ws_ticket_per_user, RateLimitConfig::new(30, 300));
        assert_eq!(limits.message_send_per_user, RateLimitConfig::new(60, 60));
        assert_eq!(
            limits.friend_request_per_user,
            RateLimitConfig::new(20, 3600)
        );
        assert_eq!(limits.user_search_per_user, RateLimitConfig::new(60, 60));
        assert_eq!(limits.voice_join_per_user, RateLimitConfig::new(30, 300));
        assert_eq!(limits.call_create_per_user, RateLimitConfig::new(30, 300));
        assert_eq!(
            limits.push_subscribe_per_user,
            RateLimitConfig::new(20, 3600)
        );
        assert_eq!(limits.dm_open_per_user, RateLimitConfig::new(60, 3600));
        assert_eq!(limits.dm_send_per_user, RateLimitConfig::new(60, 60));
    }
}
