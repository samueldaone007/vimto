//! Web Push configuration, subscription, and unsubscription routes.

use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode, header},
};
use chrono::{DateTime, Utc};
use uuid::Uuid;
use vimto_common::{
    PushConfigResponse, PushSubscriptionEnvelope, PushSubscriptionRequest,
    PushSubscriptionResponse, PushUnsubscribeRequest,
};

use crate::AppState;
use crate::error::{AppError, AppResult};
use crate::extract::{ApiJson, AuthUser};
use crate::push::{
    MAX_PUSH_SUBSCRIPTIONS_PER_USER, endpoint_hash, evict_oldest_subscription_ids,
    validate_auth_secret, validate_endpoint, validate_p256dh,
};
use crate::routes::auth::consume_rate_limit;

/// `GET /v1/push/config` — always 200 for authenticated callers; reports
/// whether Web Push is enabled and the VAPID public key (87-char base64url).
pub async fn get_push_config(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> AppResult<Json<PushConfigResponse>> {
    let response = match &state.web_push {
        Some(config) => PushConfigResponse {
            enabled: true,
            public_key: Some(config.public_key.clone()),
        },
        None => PushConfigResponse {
            enabled: false,
            public_key: None,
        },
    };
    Ok(Json(response))
}

fn web_push_disabled() -> AppError {
    AppError::ServiceUnavailable("Web push is not enabled".to_owned())
}

/// `POST /v1/push/subscriptions` — upsert a browser PushSubscription keyed by
/// endpoint hash (rate-limited `push_subscribe:user` = 20/hour/user). Keeps
/// at most 10 subscriptions per user, evicting the oldest by
/// `updated_at ASC, id ASC` in the same transaction.
pub async fn subscribe_push(
    State(state): State<AppState>,
    auth: AuthUser,
    headers: HeaderMap,
    ApiJson(request): ApiJson<PushSubscriptionRequest>,
) -> AppResult<(StatusCode, Json<PushSubscriptionEnvelope>)> {
    consume_rate_limit(
        &state,
        &format!("push_subscribe:user:{}", auth.id),
        state.rate_limits.push_subscribe_per_user,
    )?;
    if state.web_push.is_none() {
        return Err(web_push_disabled());
    }
    validate_endpoint(&request.endpoint).map_err(AppError::BadRequest)?;
    validate_p256dh(&request.keys.p256dh).map_err(AppError::BadRequest)?;
    validate_auth_secret(&request.keys.auth).map_err(AppError::BadRequest)?;

    let user_agent = headers
        .get(header::USER_AGENT)
        .and_then(|value| value.to_str().ok());
    let hash = endpoint_hash(&request.endpoint);

    let mut tx = state.pool.begin().await?;
    let (id, created_at): (Uuid, DateTime<Utc>) = sqlx::query_as(
        "INSERT INTO web_push_subscriptions \
             (id, user_id, endpoint, endpoint_hash, p256dh, auth, user_agent) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) \
         ON CONFLICT (endpoint_hash) DO UPDATE \
         SET user_id = EXCLUDED.user_id, \
             p256dh = EXCLUDED.p256dh, \
             auth = EXCLUDED.auth, \
             user_agent = EXCLUDED.user_agent, \
             updated_at = now() \
         RETURNING id, created_at",
    )
    .bind(Uuid::now_v7())
    .bind(auth.id)
    .bind(&request.endpoint)
    .bind(&hash)
    .bind(&request.keys.p256dh)
    .bind(&request.keys.auth)
    .bind(user_agent)
    .fetch_one(&mut *tx)
    .await?;

    let rows: Vec<(Uuid, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, updated_at FROM web_push_subscriptions \
         WHERE user_id = $1 \
         ORDER BY updated_at ASC, id ASC",
    )
    .bind(auth.id)
    .fetch_all(&mut *tx)
    .await?;
    let to_evict = evict_oldest_subscription_ids(&rows, MAX_PUSH_SUBSCRIPTIONS_PER_USER);
    for evicted_id in to_evict {
        sqlx::query("DELETE FROM web_push_subscriptions WHERE id = $1")
            .bind(evicted_id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;

    Ok((
        StatusCode::CREATED,
        Json(PushSubscriptionEnvelope {
            subscription: PushSubscriptionResponse { id, created_at },
        }),
    ))
}

/// `DELETE /v1/push/subscriptions` — idempotent delete of the caller's own
/// subscription for an endpoint (204 for own, unknown, or another user's
/// endpoint; row is only removed when hash and user match).
pub async fn unsubscribe_push(
    State(state): State<AppState>,
    auth: AuthUser,
    ApiJson(request): ApiJson<PushUnsubscribeRequest>,
) -> AppResult<StatusCode> {
    if state.web_push.is_none() {
        return Err(web_push_disabled());
    }
    validate_endpoint(&request.endpoint).map_err(AppError::BadRequest)?;
    let hash = endpoint_hash(&request.endpoint);
    sqlx::query("DELETE FROM web_push_subscriptions WHERE endpoint_hash = $1 AND user_id = $2")
        .bind(&hash)
        .bind(auth.id)
        .execute(&state.pool)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
