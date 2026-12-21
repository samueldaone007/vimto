//! Vimto HTTP API server library.
//!
//! The binary in `main.rs` is a thin wrapper around [`build_app`]: it loads
//! configuration, connects to PostgreSQL, applies embedded migrations, and
//! serves the router. Integration tests call [`build_app`] directly so they
//! never need to bind a port.

pub mod config;
pub mod error;
pub mod extract;
pub mod rate_limit;
pub mod routes;

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use sqlx::PgPool;
use vimto_auth::{AuthConfig, AuthService};
use vimto_communities::CommunitiesService;

use crate::config::Config;
use crate::rate_limit::{InMemoryRateLimiter, RateLimiter, RateLimits};

/// Embedded SQLx migrations from the repository root `migrations/` directory.
pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("../../migrations");

/// Apply all pending embedded migrations to the database.
pub async fn run_migrations(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    MIGRATOR.run(pool).await
}

/// Shared state handed to every request handler.
#[derive(Clone, Debug)]
pub struct AppState {
    /// PostgreSQL connection pool.
    pub pool: PgPool,
    /// Auth and users domain service.
    pub auth: AuthService,
    /// Communities, memberships, and channels domain service.
    pub communities: CommunitiesService,
    /// In-process rate limiter (trait object so Redis can replace it later).
    pub rate_limiter: Arc<dyn RateLimiter>,
    /// Auth route rate-limit rules.
    pub rate_limits: RateLimits,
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
        let communities = CommunitiesService::new(pool.clone());
        Self {
            pool,
            auth,
            communities,
            rate_limiter: Arc::new(InMemoryRateLimiter::new()),
            rate_limits: config.rate_limits,
        }
    }
}

/// Build the complete API router with middleware layers applied.
///
/// No listener is bound here; callers decide how to serve the returned router.
pub fn build_app(state: AppState, config: &Config) -> Router {
    routes::router(state, config)
}
