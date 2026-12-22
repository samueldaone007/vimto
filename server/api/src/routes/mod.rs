//! HTTP routes and router construction for the Vimto API.

use std::time::Duration;

use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Request, State},
    http::{HeaderValue, Method, StatusCode, header},
    middleware::{self, Next},
    response::Response,
    routing::{delete, get, patch, post, put},
};
use serde::Serialize;
use tower_http::{
    cors::{AllowOrigin, CorsLayer},
    trace::TraceLayer,
};

use crate::{AppState, config::Config, error::AppError};

pub mod auth;
pub mod calls;
pub mod communities;
pub mod dms;
pub mod messages;
pub mod push;
pub mod social;
pub mod users;
pub mod voice;
pub mod ws;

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
        .route("/auth/ws-ticket", post(ws::ws_ticket))
        .route("/ws", get(ws::ws_handler))
        .route("/users/me", get(users::get_me).patch(users::update_me))
        .route("/users", get(social::search_users))
        .route("/users/{id}", get(users::get_user))
        .route("/friends", get(social::list_friends))
        .route(
            "/friends/requests",
            get(social::list_friend_requests).post(social::send_friend_request),
        )
        .route(
            "/friends/requests/{id}/accept",
            post(social::accept_friend_request),
        )
        .route(
            "/friends/requests/{id}/decline",
            post(social::decline_friend_request),
        )
        .route("/friends/{user_id}", delete(social::remove_friend))
        .route("/blocks", get(social::list_blocked_users))
        .route(
            "/blocks/{user_id}",
            put(social::block_user).delete(social::unblock_user),
        )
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
        .route(
            "/channels/{id}/messages",
            get(messages::list_messages).post(messages::send_message),
        )
        .route("/channels/{id}/read", post(messages::mark_read))
        .route("/channels/{id}/voice/join", post(voice::join_voice_channel))
        .route(
            "/channels/{id}/voice/participants",
            get(voice::list_voice_participants),
        )
        .route("/calls", post(calls::start_call))
        .route("/calls/{id}/accept", post(calls::accept_call))
        .route("/calls/{id}/decline", post(calls::decline_call))
        .route("/calls/{id}/cancel", post(calls::cancel_call))
        .route("/calls/{id}/end", post(calls::end_call))
        .route("/push/config", get(push::get_push_config))
        .route(
            "/push/subscriptions",
            post(push::subscribe_push).delete(push::unsubscribe_push),
        )
        .route(
            "/dms",
            get(dms::list_conversations).post(dms::open_conversation),
        )
        .route(
            "/dms/{id}/messages",
            get(dms::list_messages).post(dms::send_message),
        )
        .route(
            "/dms/messages/{id}",
            patch(dms::edit_message).delete(dms::delete_message),
        )
        .route("/dms/{id}/read", post(dms::mark_read))
        .route(
            "/messages/{id}",
            patch(messages::edit_message).delete(messages::delete_message),
        )
        .fallback(not_found)
        .layer(middleware::from_fn(no_store_cache_control));

    Router::new()
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz))
        .route("/internal/livekit/webhook", post(voice::livekit_webhook))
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
        .allow_credentials(true)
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
