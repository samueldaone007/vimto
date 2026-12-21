//! Authentication routes: register, login, refresh, logout.

use std::time::Duration;

use axum::{
    Json,
    extract::State,
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use vimto_common::{LoginRequest, LogoutRequest, RefreshRequest, RegisterRequest, TokenResponse};

use vimto_auth::{AuthError, RegisterInput, TokenBundle};

use crate::AppState;
use crate::cookies;
use crate::error::{AppError, AppResult};
use crate::extract::{ApiJson, AuthUser, ClientIp, map_auth_error};
use crate::rate_limit::RateLimitConfig;
use crate::routes::users::to_public_user;
use crate::routes::ws::origin_allowed;

/// Resolved refresh token source for refresh/logout routes.
enum ResolvedToken {
    /// Non-empty `refresh_token` from the JSON body (native/body path wins).
    Body(String),
    /// `vimto_refresh` cookie (web session cookie path).
    Cookie(String),
    /// Neither body token nor (when enabled) cookie was present.
    Missing,
}

fn resolve_token(state: &AppState, headers: &HeaderMap, body: Option<String>) -> ResolvedToken {
    if let Some(token) = body.filter(|token| !token.is_empty()) {
        return ResolvedToken::Body(token);
    }
    if state.web_session_cookies
        && let Some(token) = cookies::refresh_token_from_headers(headers)
    {
        return ResolvedToken::Cookie(token);
    }
    ResolvedToken::Missing
}

/// Cookie-token path requires an explicit `Origin` header matching the CORS
/// allowlist (absent Origin is rejected; same ASCII case-insensitive match as
/// the WebSocket upgrade check).
fn cookie_origin_allowed(state: &AppState, headers: &HeaderMap) -> bool {
    headers
        .get(header::ORIGIN)
        .is_some_and(|origin| origin_allowed(&state.allowed_origins, Some(origin)))
}

fn append_refresh_cookie(response: &mut Response, token: &str, max_age_secs: u64) -> AppResult<()> {
    let value = HeaderValue::from_str(&cookies::refresh_cookie_header(token, max_age_secs))
        .map_err(|_| {
            AppError::InternalMessage("failed to build refresh cookie header".to_owned())
        })?;
    response.headers_mut().append(header::SET_COOKIE, value);
    Ok(())
}

fn append_clear_refresh_cookie(response: &mut Response) {
    response.headers_mut().append(
        header::SET_COOKIE,
        HeaderValue::from_static(cookies::CLEAR_REFRESH_COOKIE_HEADER),
    );
}

/// Convert a limiter wait duration into whole seconds for `Retry-After`
/// (rounded up, never zero).
fn retry_after_error(wait: Duration) -> AppError {
    let secs = wait.as_secs();
    let retry_after_secs = if wait.subsec_nanos() > 0 {
        secs.saturating_add(1)
    } else {
        secs
    }
    .max(1);
    AppError::TooManyRequests { retry_after_secs }
}

/// Atomically check and record a request against a rate-limit rule
/// (consume-on-request routes: register, refresh).
pub(crate) fn consume_rate_limit(
    state: &AppState,
    key: &str,
    limit: RateLimitConfig,
) -> AppResult<()> {
    state
        .rate_limiter
        .consume(key, limit)
        .map_err(retry_after_error)
}

/// Check a rate-limit rule without recording a hit (login pre-check).
pub(crate) fn check_rate_limit(
    state: &AppState,
    key: &str,
    limit: RateLimitConfig,
) -> AppResult<()> {
    match state.rate_limiter.check(key, limit) {
        Some(wait) => Err(retry_after_error(wait)),
        None => Ok(()),
    }
}

fn token_response(bundle: TokenBundle) -> TokenResponse {
    TokenResponse {
        access_token: bundle.access_token,
        refresh_token: bundle.refresh_token,
        token_type: "Bearer".to_owned(),
        expires_in: bundle.expires_in,
        user: to_public_user(bundle.user),
    }
}

pub(crate) fn ip_key(class: &str, ip: std::net::IpAddr) -> String {
    format!("{class}:ip:{ip}")
}

fn username_key(normalized_username: &str) -> String {
    format!(
        "login:username:{}",
        vimto_auth::tokens::sha256_key(normalized_username)
    )
}

/// `POST /v1/auth/register` — public, invite-code gated, rate-limited.
pub async fn register(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    ApiJson(request): ApiJson<RegisterRequest>,
) -> AppResult<(StatusCode, Json<vimto_common::UserResponse>)> {
    consume_rate_limit(
        &state,
        &ip_key("register", ip),
        state.rate_limits.register_per_ip,
    )?;

    let input = RegisterInput {
        username: request.username,
        display_name: request.display_name,
        password: request.password,
        registration_code: request.registration_code,
    };
    let user = state.auth.register(input).await.map_err(map_auth_error)?;
    Ok((
        StatusCode::CREATED,
        Json(vimto_common::UserResponse {
            user: to_public_user(user),
        }),
    ))
}

/// `POST /v1/auth/login` — public. Both buckets are checked before
/// authentication; only failed authentications record hits, so successful
/// logins never consume slots or lock out an account.
pub async fn login(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    ApiJson(request): ApiJson<LoginRequest>,
) -> AppResult<Response> {
    let ip_bucket = ip_key("login", ip);
    let ip_limit = state.rate_limits.login_per_ip;
    let normalized_username =
        vimto_auth::validation::normalize_username_for_login(&request.username);
    let username_bucket = username_key(&normalized_username);
    let username_limit = state.rate_limits.login_per_username;

    // While either bucket is exhausted, even correct credentials are blocked.
    check_rate_limit(&state, &ip_bucket, ip_limit)?;
    check_rate_limit(&state, &username_bucket, username_limit)?;

    let user_agent = headers
        .get(header::USER_AGENT)
        .and_then(|value| value.to_str().ok());
    match state
        .auth
        .login(&request.username, &request.password, user_agent)
        .await
    {
        Ok(bundle) => {
            let refresh_token = bundle.refresh_token.clone();
            let mut response = Json(token_response(bundle)).into_response();
            if state.web_session_cookies {
                append_refresh_cookie(&mut response, &refresh_token, state.refresh_token_ttl_secs)?;
            }
            Ok(response)
        }
        Err(AuthError::InvalidCredentials) => {
            state.rate_limiter.record(&ip_bucket, ip_limit);
            state.rate_limiter.record(&username_bucket, username_limit);
            Err(map_auth_error(AuthError::InvalidCredentials))
        }
        Err(error) => Err(map_auth_error(error)),
    }
}

/// `POST /v1/auth/refresh` — public, rate-limited, rotates the refresh token.
pub async fn refresh(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    ApiJson(request): ApiJson<RefreshRequest>,
) -> AppResult<Response> {
    consume_rate_limit(
        &state,
        &ip_key("refresh", ip),
        state.rate_limits.refresh_per_ip,
    )?;

    let (token, used_cookie) = match resolve_token(&state, &headers, request.refresh_token) {
        ResolvedToken::Body(token) => (token, false),
        ResolvedToken::Cookie(token) => (token, true),
        ResolvedToken::Missing => {
            if state.web_session_cookies {
                return Err(AppError::Unauthorized(
                    "Authentication is required".to_owned(),
                ));
            }
            return Err(AppError::BadRequest("refresh_token is required".to_owned()));
        }
    };
    if used_cookie && !cookie_origin_allowed(&state, &headers) {
        return Err(AppError::Unauthorized("Origin is not allowed".to_owned()));
    }

    let bundle = match state.auth.refresh(&token).await {
        Ok(bundle) => bundle,
        Err(error) => {
            let app_error = map_auth_error(error);
            if state.web_session_cookies && app_error.status() == StatusCode::UNAUTHORIZED {
                let mut response = app_error.into_response();
                append_clear_refresh_cookie(&mut response);
                return Ok(response);
            }
            return Err(app_error);
        }
    };
    let new_refresh_token = bundle.refresh_token.clone();
    let mut response = Json(token_response(bundle)).into_response();
    if state.web_session_cookies {
        append_refresh_cookie(
            &mut response,
            &new_refresh_token,
            state.refresh_token_ttl_secs,
        )?;
    }
    Ok(response)
}

/// `POST /v1/auth/logout` — authenticated; revokes only the caller's own
/// refresh token and is idempotent.
pub async fn logout(
    State(state): State<AppState>,
    auth: AuthUser,
    headers: HeaderMap,
    ApiJson(request): ApiJson<LogoutRequest>,
) -> AppResult<Response> {
    let (token, used_cookie) = match resolve_token(&state, &headers, request.refresh_token) {
        ResolvedToken::Body(token) => (Some(token), false),
        ResolvedToken::Cookie(token) => (Some(token), true),
        ResolvedToken::Missing => {
            if state.web_session_cookies {
                (None, false)
            } else {
                return Err(AppError::BadRequest("refresh_token is required".to_owned()));
            }
        }
    };
    if used_cookie && !cookie_origin_allowed(&state, &headers) {
        return Err(AppError::Unauthorized("Origin is not allowed".to_owned()));
    }
    if let Some(token) = token {
        state
            .auth
            .logout(auth.id, &token)
            .await
            .map_err(map_auth_error)?;
    }
    let mut response = StatusCode::NO_CONTENT.into_response();
    if state.web_session_cookies {
        append_clear_refresh_cookie(&mut response);
    }
    Ok(response)
}
