//! Vimto HTTP API server library.
//!
//! The binary in `main.rs` is a thin wrapper around [`build_app`]: it loads
//! configuration, connects to PostgreSQL, applies embedded migrations, and
//! serves the router. Integration tests call [`build_app`] directly so they
//! never need to bind a port.

pub mod config;
pub mod cookies;
pub mod error;
pub mod extract;
pub mod push;
pub mod rate_limit;
pub mod realtime;
pub mod routes;
pub mod typing;

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::http::HeaderValue;
use sqlx::PgPool;
use vimto_auth::{AuthConfig, AuthService, SocialService};
use vimto_common::PresenceStatus;
use vimto_communities::CommunitiesService;
use vimto_messaging::{DirectService, MessagingService};
use vimto_presence::{
    DEFAULT_EVENT_BUS_CAPACITY, EventBus, InMemoryEventBus, InMemoryPresenceStore,
    InMemoryTicketStore, OfflineCallback, PresenceStore, TicketStore,
};
use vimto_voice::{
    CallRegistry, InMemoryVoiceStateStore, LiveKitMediaAdmin, MediaAdmin, VoiceStateStore,
};

use crate::config::{Config, WebPushConfig};
use crate::push::{HttpPushSender, NoopPushSender, PushSender};
use crate::rate_limit::{InMemoryRateLimiter, RateLimiter, RateLimits};
use crate::typing::TypingCoalescer;

/// Embedded SQLx migrations from the repository root `migrations/` directory.
pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("../../migrations");

/// Apply all pending embedded migrations to the database.
pub async fn run_migrations(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    MIGRATOR.run(pool).await
}

/// Shared state handed to every request handler.
#[derive(Clone)]
pub struct AppState {
    /// PostgreSQL connection pool.
    pub pool: PgPool,
    /// Auth and users domain service.
    pub auth: AuthService,
    /// Friendships, blocks, and user search domain service.
    pub social: SocialService,
    /// Communities, memberships, and channels domain service.
    pub communities: CommunitiesService,
    /// Messages and channel read-state domain service.
    pub messaging: MessagingService,
    /// 1:1 direct conversations, messages, and read markers.
    pub direct: DirectService,
    /// In-process rate limiter (trait object so Redis can replace it later).
    pub rate_limiter: Arc<dyn RateLimiter>,
    /// Route rate-limit rules.
    pub rate_limits: RateLimits,
    /// Single-use WebSocket tickets (in-memory behind a trait).
    pub tickets: Arc<dyn TicketStore>,
    /// Live connection registry + presence grace window (in-memory behind a
    /// trait).
    pub presence: Arc<dyn PresenceStore>,
    /// In-process event fan-out bus (trait object so Redis pub/sub can replace
    /// it later).
    pub event_bus: Arc<dyn EventBus>,
    /// Origin allowlist checked on WebSocket upgrades (from
    /// `VIMTO_CORS_ORIGINS`).
    pub allowed_origins: Vec<HeaderValue>,
    /// Server-to-client WebSocket ping interval.
    pub ws_ping_interval: Duration,
    /// Inbound-frame timeout before a WebSocket is treated as dead.
    pub ws_pong_timeout: Duration,
    /// Per-`(user, channel)` coalescing window for `typing.started`.
    pub typing: Arc<TypingCoalescer>,
    /// Public LiveKit signalling URL returned in voice join responses.
    pub livekit_url: String,
    /// LiveKit API key (voice token issuer and webhook issuer check).
    pub livekit_api_key: String,
    /// LiveKit API secret (voice token signing and webhook verification).
    pub livekit_api_secret: String,
    /// LiveKit join-token lifetime.
    pub voice_token_ttl: Duration,
    /// In-memory voice participant state (fed by verified webhooks).
    pub voice_state: Arc<dyn VoiceStateStore>,
    /// Best-effort media-server admin calls (room deletion on channel delete).
    pub media_admin: Arc<dyn MediaAdmin>,
    /// Ephemeral 1:1 call registry (ringing/accepted calls).
    pub calls: Arc<CallRegistry>,
    /// Ring timeout applied to newly created calls.
    pub call_ring_timeout: Duration,
    /// Whether web sessions use HttpOnly refresh cookies.
    pub web_session_cookies: bool,
    /// Refresh-token lifetime in seconds (cookie `Max-Age`).
    pub refresh_token_ttl_secs: u64,
    /// Web Push VAPID configuration, or `None` when disabled.
    pub web_push: Option<WebPushConfig>,
    /// Web Push delivery sender (real HTTPS impl or test mock).
    pub push_sender: Arc<dyn PushSender>,
}

impl std::fmt::Debug for AppState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppState")
            .field("rate_limits", &self.rate_limits)
            .field("allowed_origins", &self.allowed_origins)
            .field("ws_ping_interval", &self.ws_ping_interval)
            .field("ws_pong_timeout", &self.ws_pong_timeout)
            .field("typing", &self.typing)
            .field("tickets", &self.tickets)
            .field("presence", &self.presence)
            .field("event_bus", &self.event_bus)
            .field("livekit_url", &self.livekit_url)
            .field("voice_state", &self.voice_state)
            .field("media_admin", &self.media_admin)
            .field("calls", &self.calls)
            .field("call_ring_timeout", &self.call_ring_timeout)
            .field("web_session_cookies", &self.web_session_cookies)
            .field("refresh_token_ttl_secs", &self.refresh_token_ttl_secs)
            .field("web_push", &self.web_push)
            .field("push_sender", &self.push_sender)
            .finish_non_exhaustive()
    }
}

impl AppState {
    /// Build request state from a connected pool and validated configuration.
    pub fn new(pool: PgPool, config: &Config) -> Self {
        let auth_config = AuthConfig {
            registration_code: config.registration_code.clone(),
            jwt_secret: config.jwt_secret.clone(),
            access_token_ttl: Duration::from_secs(config.access_token_ttl_secs),
            refresh_token_ttl: Duration::from_secs(
                config.refresh_token_ttl_days.saturating_mul(86_400),
            ),
        };
        let auth = AuthService::new(pool.clone(), auth_config);
        let social = SocialService::new(pool.clone());
        let communities = CommunitiesService::new(pool.clone());
        let messaging = MessagingService::new(pool.clone());
        let direct = DirectService::new(pool.clone());
        let typing = Arc::new(TypingCoalescer::new(config.typing_coalesce_window));

        let event_bus: Arc<dyn EventBus> =
            Arc::new(InMemoryEventBus::new(DEFAULT_EVENT_BUS_CAPACITY));

        // Presence offline transitions publish `presence.updated { offline }`
        // after the grace window; the DB recipient lookup runs in a spawned
        // task so the presence store callback stays non-blocking.
        let offline_bus = Arc::clone(&event_bus);
        let offline_communities = communities.clone();
        let offline_callback: OfflineCallback = Arc::new(move |user_id| {
            let bus = Arc::clone(&offline_bus);
            let communities = offline_communities.clone();
            tokio::spawn(async move {
                realtime::publish_presence_status(
                    &communities,
                    bus.as_ref(),
                    user_id,
                    PresenceStatus::Offline,
                )
                .await;
            });
        });
        let presence: Arc<dyn PresenceStore> = Arc::new(
            InMemoryPresenceStore::new(config.presence_grace)
                .with_offline_callback(offline_callback),
        );
        let tickets: Arc<dyn TicketStore> =
            Arc::new(InMemoryTicketStore::new(config.ws_ticket_ttl));
        let voice_state: Arc<dyn VoiceStateStore> = Arc::new(InMemoryVoiceStateStore::new());
        let media_admin: Arc<dyn MediaAdmin> = Arc::new(LiveKitMediaAdmin::new(
            &config.livekit_url,
            &config.livekit_api_key,
            &config.livekit_api_secret,
        ));
        let calls = Arc::new(CallRegistry::new());
        let push_sender: Arc<dyn PushSender> = match &config.web_push {
            Some(web_push) => Arc::new(
                HttpPushSender::new(web_push.clone())
                    .expect("failed to initialize web push HTTP client"),
            ),
            None => Arc::new(NoopPushSender),
        };

        Self {
            pool,
            auth,
            social,
            communities,
            messaging,
            direct,
            rate_limiter: Arc::new(InMemoryRateLimiter::new()),
            rate_limits: config.rate_limits,
            tickets,
            presence,
            event_bus,
            allowed_origins: config.cors_origins.clone(),
            ws_ping_interval: config.ws_ping_interval.max(Duration::from_millis(1)),
            ws_pong_timeout: config.ws_pong_timeout.max(Duration::from_millis(1)),
            typing,
            livekit_url: config.livekit_url.clone(),
            livekit_api_key: config.livekit_api_key.clone(),
            livekit_api_secret: config.livekit_api_secret.clone(),
            voice_token_ttl: Duration::from_secs(config.voice_token_ttl_secs),
            voice_state,
            media_admin,
            calls,
            call_ring_timeout: config.call_ring_timeout,
            web_session_cookies: config.web_session_cookies,
            refresh_token_ttl_secs: config.refresh_token_ttl_days.saturating_mul(86_400),
            web_push: config.web_push.clone(),
            push_sender,
        }
    }
}

/// Build the complete API router with middleware layers applied.
///
/// No listener is bound here; callers decide how to serve the returned router.
pub fn build_app(state: AppState, config: &Config) -> Router {
    routes::router(state, config)
}
