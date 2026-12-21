//! Axum extractors owned by the composition root: authenticated caller, JSON
//! body with envelope errors, and client IP from the peer address.

use std::convert::Infallible;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use axum::{
    Json,
    extract::{
        ConnectInfo, FromRequest, FromRequestParts, Request, State, rejection::JsonRejection,
    },
    http::{HeaderMap, header, request::Parts},
};
use serde::de::DeserializeOwned;
use uuid::Uuid;

use vimto_auth::AuthError;

use crate::AppState;
use crate::error::AppError;

/// Authenticated caller extracted from `Authorization: Bearer <access_token>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuthUser {
    pub id: Uuid,
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = bearer_token(&parts.headers).ok_or_else(missing_auth)?;
        let id = state
            .auth
            .verify_access_token(token)
            .map_err(map_auth_error)?;
        Ok(Self { id })
    }
}

fn missing_auth() -> AppError {
    AppError::Unauthorized("Authentication is required".to_owned())
}

/// Extract the bearer token from the `Authorization` header (scheme matching
/// is case-insensitive).
pub fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    let value = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    let (scheme, token) = value.split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    let token = token.trim();
    if token.is_empty() {
        return None;
    }
    Some(token)
}

/// Map domain auth errors onto HTTP application errors.
pub fn map_auth_error(error: AuthError) -> AppError {
    match error {
        AuthError::InvalidInput(message) => AppError::BadRequest(message),
        AuthError::InvalidCredentials => {
            AppError::Unauthorized("Invalid username or password".to_owned())
        }
        AuthError::InvalidRegistrationCode => {
            AppError::Forbidden("Invalid registration code".to_owned())
        }
        AuthError::UsernameTaken => AppError::Conflict("Username is already taken".to_owned()),
        AuthError::Unauthorized => AppError::Unauthorized("Authentication is required".to_owned()),
        AuthError::NotFound => AppError::NotFound("User not found".to_owned()),
        AuthError::Database(error) => AppError::Internal(error),
        AuthError::Internal(message) => AppError::InternalMessage(message),
    }
}

/// JSON body extractor that maps parse/rejection errors onto the standard
/// `400 BAD_REQUEST` error envelope instead of Axum's plain-text rejection.
#[derive(Debug, Clone, Copy, Default)]
pub struct ApiJson<T>(pub T);

impl<T, S> FromRequest<S> for ApiJson<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        match Json::<T>::from_request(request, state).await {
            Ok(Json(value)) => Ok(Self(value)),
            Err(rejection) => Err(json_rejection_to_error(rejection)),
        }
    }
}

fn json_rejection_to_error(rejection: JsonRejection) -> AppError {
    match rejection {
        JsonRejection::MissingJsonContentType(_) => AppError::BadRequest(
            "Expected a JSON request body with Content-Type: application/json".to_owned(),
        ),
        other => AppError::BadRequest(format!("Invalid JSON body: {}", other.body_text())),
    }
}

/// Client peer address extracted from `ConnectInfo<SocketAddr>`.
///
/// Phase 1 deliberately never trusts `X-Forwarded-For` or other forwarding
/// headers. When the service is exercised in-process without `ConnectInfo`
/// (e.g. router `oneshot` tests), it falls back to IPv4 loopback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientIp(pub IpAddr);

impl<S> FromRequestParts<S> for ClientIp
where
    S: Send + Sync,
{
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let ip = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|ConnectInfo(addr)| addr.ip())
            .unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST));
        Ok(Self(ip))
    }
}

/// Router state extractor alias to keep handler signatures concise.
pub type AppStateExtractor = State<AppState>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bearer_token_parsing_is_strict_but_scheme_case_insensitive() {
        let mut headers = HeaderMap::new();
        assert_eq!(bearer_token(&headers), None);
        headers.insert(header::AUTHORIZATION, "Bearer abc.def.ghi".parse().unwrap());
        assert_eq!(bearer_token(&headers), Some("abc.def.ghi"));
        headers.insert(header::AUTHORIZATION, "bearer   abc  ".parse().unwrap());
        assert_eq!(bearer_token(&headers), Some("abc"));
        headers.insert(header::AUTHORIZATION, "Basic abc".parse().unwrap());
        assert_eq!(bearer_token(&headers), None);
        headers.insert(header::AUTHORIZATION, "Bearer ".parse().unwrap());
        assert_eq!(bearer_token(&headers), None);
        headers.insert(header::AUTHORIZATION, "Bearer".parse().unwrap());
        assert_eq!(bearer_token(&headers), None);
    }
}
