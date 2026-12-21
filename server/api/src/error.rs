//! Application error type and its JSON HTTP representation.
//!
//! Every error is rendered as a consistent envelope:
//!
//! ```json
//! { "error": { "code": "UPPER_SNAKE_CASE", "message": "Human readable text" } }
//! ```
//!
//! Internal failures (database errors and [`AppError::InternalMessage`]) are
//! logged server-side and always surface to clients as a generic message so
//! implementation details never leak. Rate-limit errors also carry a
//! `Retry-After` header in whole seconds.

use axum::{
    Json,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use thiserror::Error;

/// Convenience alias for fallible handlers: `AppResult<Json<T>>`.
pub type AppResult<T> = Result<T, AppError>;

/// Convenience alias for handlers that respond with JSON:
/// `async fn handler() -> JsonResult<T>`.
pub type JsonResult<T> = AppResult<Json<T>>;

/// Generic message returned for every internal error.
const INTERNAL_ERROR_MESSAGE: &str = "Internal server error";

/// Errors that can be returned from request handlers.
#[derive(Debug, Error)]
pub enum AppError {
    /// The request was malformed or failed validation.
    #[error("bad request: {0}")]
    BadRequest(String),
    /// Authentication is missing or invalid. The message is safe for clients.
    #[error("unauthorized: {0}")]
    Unauthorized(String),
    /// The authenticated caller lacks permission for this action.
    #[error("forbidden: {0}")]
    Forbidden(String),
    /// The requested resource does not exist.
    #[error("not found: {0}")]
    NotFound(String),
    /// The request conflicts with the current state of the resource.
    #[error("conflict: {0}")]
    Conflict(String),
    /// The caller exceeded a rate limit.
    #[error("too many requests")]
    TooManyRequests {
        /// Whole seconds until the caller may retry (`Retry-After` header).
        retry_after_secs: u64,
    },
    /// The requested optional service is not enabled/available.
    #[error("service unavailable: {0}")]
    ServiceUnavailable(String),
    /// A database operation failed. Details are logged, never returned.
    #[error("database error: {0}")]
    Internal(#[from] sqlx::Error),
    /// An internal failure described by a server-side-only message.
    /// Details are logged, never returned.
    #[error("internal error: {0}")]
    InternalMessage(String),
}

impl AppError {
    /// HTTP status code associated with this error.
    pub fn status(&self) -> StatusCode {
        match self {
            Self::BadRequest(_) => StatusCode::BAD_REQUEST,
            Self::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            Self::Forbidden(_) => StatusCode::FORBIDDEN,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::TooManyRequests { .. } => StatusCode::TOO_MANY_REQUESTS,
            Self::ServiceUnavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
            Self::Internal(_) | Self::InternalMessage(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// Stable machine-readable error code for the response envelope.
    pub fn code(&self) -> &'static str {
        match self {
            Self::BadRequest(_) => "BAD_REQUEST",
            Self::Unauthorized(_) => "UNAUTHORIZED",
            Self::Forbidden(_) => "FORBIDDEN",
            Self::NotFound(_) => "NOT_FOUND",
            Self::Conflict(_) => "CONFLICT",
            Self::TooManyRequests { .. } => "TOO_MANY_REQUESTS",
            Self::ServiceUnavailable(_) => "SERVICE_UNAVAILABLE",
            Self::Internal(_) | Self::InternalMessage(_) => "INTERNAL_SERVER_ERROR",
        }
    }

    /// Message safe to show to clients.
    pub fn client_message(&self) -> String {
        match self {
            Self::BadRequest(message)
            | Self::Unauthorized(message)
            | Self::Forbidden(message)
            | Self::NotFound(message)
            | Self::Conflict(message)
            | Self::ServiceUnavailable(message) => message.clone(),
            Self::TooManyRequests { .. } => "Too many requests".to_owned(),
            Self::Internal(_) | Self::InternalMessage(_) => INTERNAL_ERROR_MESSAGE.to_owned(),
        }
    }

    /// `Retry-After` seconds for rate-limit errors.
    pub fn retry_after_secs(&self) -> Option<u64> {
        match self {
            Self::TooManyRequests { retry_after_secs } => Some(*retry_after_secs),
            _ => None,
        }
    }

    fn is_internal(&self) -> bool {
        matches!(self, Self::Internal(_) | Self::InternalMessage(_))
    }
}

#[derive(Debug, Serialize)]
struct ErrorEnvelope {
    error: ErrorBody,
}

#[derive(Debug, Serialize)]
struct ErrorBody {
    code: &'static str,
    message: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = self.status();
        let code = self.code();
        let message = self.client_message();
        let retry_after_secs = self.retry_after_secs();

        if self.is_internal() {
            tracing::error!(status = status.as_u16(), code, error = %self, "request failed with internal error");
        }

        let body = ErrorEnvelope {
            error: ErrorBody { code, message },
        };

        let mut response = (status, Json(body)).into_response();
        if let Some(secs) = retry_after_secs
            && let Ok(value) = HeaderValue::from_str(&secs.to_string())
        {
            response.headers_mut().insert(header::RETRY_AFTER, value);
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use http_body_util::BodyExt;
    use serde_json::Value;

    fn sample_error() -> AppError {
        AppError::Unauthorized("Authentication is required".to_owned())
    }

    #[test]
    fn status_codes_and_codes_match_variants() {
        let cases: Vec<(AppError, StatusCode, &str)> = vec![
            (
                AppError::BadRequest("missing field".into()),
                StatusCode::BAD_REQUEST,
                "BAD_REQUEST",
            ),
            (sample_error(), StatusCode::UNAUTHORIZED, "UNAUTHORIZED"),
            (
                AppError::Forbidden("Invalid registration code".into()),
                StatusCode::FORBIDDEN,
                "FORBIDDEN",
            ),
            (
                AppError::NotFound("no such channel".into()),
                StatusCode::NOT_FOUND,
                "NOT_FOUND",
            ),
            (
                AppError::Conflict("already exists".into()),
                StatusCode::CONFLICT,
                "CONFLICT",
            ),
            (
                AppError::TooManyRequests {
                    retry_after_secs: 42,
                },
                StatusCode::TOO_MANY_REQUESTS,
                "TOO_MANY_REQUESTS",
            ),
            (
                AppError::ServiceUnavailable("Web push is not enabled".into()),
                StatusCode::SERVICE_UNAVAILABLE,
                "SERVICE_UNAVAILABLE",
            ),
            (
                AppError::InternalMessage("secret detail".into()),
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL_SERVER_ERROR",
            ),
        ];

        for (error, status, code) in cases {
            assert_eq!(error.status(), status);
            assert_eq!(error.code(), code);
        }
    }

    #[test]
    fn internal_errors_hide_details_from_clients() {
        let error = AppError::InternalMessage("connection string leaked".into());
        assert_eq!(error.client_message(), "Internal server error");
        assert!(!error.client_message().contains("leaked"));
    }

    #[test]
    fn validation_messages_are_passed_through() {
        assert_eq!(
            AppError::BadRequest("name is required".into()).client_message(),
            "name is required"
        );
        assert_eq!(
            AppError::NotFound("channel not found".into()).client_message(),
            "channel not found"
        );
        assert_eq!(
            AppError::Conflict("username taken".into()).client_message(),
            "username taken"
        );
        assert_eq!(
            AppError::Forbidden("Invalid registration code".into()).client_message(),
            "Invalid registration code"
        );
        assert_eq!(
            sample_error().client_message(),
            "Authentication is required"
        );
    }

    #[tokio::test]
    async fn too_many_requests_response_sets_retry_after_header_and_envelope() {
        let response = AppError::TooManyRequests {
            retry_after_secs: 17,
        }
        .into_response();
        assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(response.headers().get(header::RETRY_AFTER).unwrap(), "17");

        let bytes = response
            .into_body()
            .collect()
            .await
            .expect("body readable")
            .to_bytes();
        let body: Value = serde_json::from_slice(&bytes).expect("json envelope");
        assert_eq!(body["error"]["code"], "TOO_MANY_REQUESTS");
        assert_eq!(body["error"]["message"], "Too many requests");
    }
}
