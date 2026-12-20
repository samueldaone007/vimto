//! Vimto HTTP API server library.
//!
//! The binary in `main.rs` is a thin wrapper around [`build_app`]: it loads
//! configuration, connects to PostgreSQL, and serves the router. Integration
//! tests call [`build_app`] directly so they never need to bind a port.

pub mod config;
pub mod error;
pub mod routes;

use axum::Router;
use sqlx::PgPool;

use crate::config::Config;

/// Shared state handed to every request handler.
#[derive(Debug, Clone)]
pub struct AppState {
    /// PostgreSQL connection pool.
    pub pool: PgPool,
}

/// Build the complete API router with middleware layers applied.
///
/// No listener is bound here; callers decide how to serve the returned router.
pub fn build_app(state: AppState, config: &Config) -> Router {
    routes::router(state, config)
}
