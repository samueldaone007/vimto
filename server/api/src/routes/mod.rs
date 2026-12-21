//! HTTP routes and router construction for the Vimto API.

use std::time::Duration;

use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Request, State},
    http::{HeaderValue, Method, StatusCode, header},
    middleware::{self, Next},
    response::Response,
    routing::{get, patch, post},
};
use serde::Serialize;
use tower_http::{
    cors::{AllowOrigin, CorsLayer},
    trace::TraceLayer,
};

use crate::{AppState, config::Config, error::AppError};

pub mod auth;
pub mod communities;
pub mod users;

/// Maximum accepted request body size (1 MiB).
pub const MAX_BODY_BYTES: usize = 1024 * 1024;

/// How long the readiness probe waits for `SELECT 1` before reporting
/// unavailable.
pub const READINESS_DB_TIMEOUT: Duration = Duration::from_secs(2);

/// Build the API router for the given state and configuration.
///
/// Intentionally no whole-request timeout layer is installed: it would abort
/// long-lived WebSocket and streaming connections added in later phases.
pub fn router(state: AppState, config: &Config) -> Router {
    let v1 = Router::new()
        .route("/auth/register", post(auth::register))
        .route("/auth/login", post(auth::login))
        .route("/auth/refresh", post(auth::refresh))
        .route("/auth/logout", post(auth::logout))
        .route("/users/me", get(users::get_me).patch(users::update_me))
        .route("/users/{id}", get(users::get_user))
        .route(
            "/communities",
            get(communities::list_communities).post(communities::create_community),
        )
        .route("/communities/join", post(communities::join_community))
        .route(
            "/communities/{id}",
            get(communities::get_community)
                .patch(communities::update_community)
                .delete(communities::delete_community),
        )
        .route(
            "/communities/{id}/invite/rotate",
            post(communities::rotate_invite_code),
        )
        .route("/communities/{id}/members", get(communities::list_members))
        .route(
            "/communities/{id}/members/{user_id}",
            patch(communities::update_member_role).delete(communities::remove_member),
        )
        .route(
            "/communities/{id}/channels",
            get(communities::list_channels).post(communities::create_channel),
        )
        .route(
            "/channels/{id}",
            patch(communities::update_channel).delete(communities::delete_channel),
        )
        .fallback(not_found)
        .layer(middleware::from_fn(no_store_cache_control));

    Router::new()
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz))
        .nest("/v1", v1)
        .fallback(not_found)
        .layer(TraceLayer::new_for_http())
        .layer(build_cors_layer(&config.cors_origins))
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .with_state(state)
}

/// Add `Cache-Control: no-store` to every `/v1/*` response, including errors
/// and the nested not-found fallback. Operational probes outside `/v1` are
/// left untouched.
async fn no_store_cache_control(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

fn build_cors_layer(origins: &[HeaderValue]) -> CorsLayer {
    CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins.to_vec()))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PATCH,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE, header::ACCEPT])
        .expose_headers([header::RETRY_AFTER])
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    application: &'static str,
    status: &'static str,
    version: &'static str,
}

/// Liveness probe. Deliberately does not touch the database.
async fn healthz() -> Json<HealthResponse> {
    Json(HealthResponse {
        application: "vimto",
        status: "healthy",
        version: env!("CARGO_PKG_VERSION"),
    })
}

#[derive(Debug, Serialize)]
struct ReadinessResponse {
    status: &'static str,
    database: &'static str,
}

/// Readiness probe. Verifies the database answers `SELECT 1` within
/// [`READINESS_DB_TIMEOUT`].
async fn readyz(State(state): State<AppState>) -> (StatusCode, Json<ReadinessResponse>) {
    let query = sqlx::query_scalar::<_, i32>("SELECT 1").fetch_one(&state.pool);

    match tokio::time::timeout(READINESS_DB_TIMEOUT, query).await {
        Ok(Ok(_)) => (
            StatusCode::OK,
            Json(ReadinessResponse {
                status: "ready",
                database: "ok",
            }),
        ),
        Ok(Err(error)) => {
            tracing::warn!(%error, "readiness check failed: database query error");
            unavailable()
        }
        Err(_) => {
            tracing::warn!(
                timeout_secs = READINESS_DB_TIMEOUT.as_secs(),
                "readiness check failed: database query timed out"
            );
            unavailable()
        }
    }
}

fn unavailable() -> (StatusCode, Json<ReadinessResponse>) {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(ReadinessResponse {
            status: "unavailable",
            database: "unavailable",
        }),
    )
}

/// Catch-all 404 rendered with the standard JSON error envelope.
async fn not_found() -> AppError {
    AppError::NotFound("The requested route does not exist".to_owned())
}
