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
//! implementation details never leak.

use axum::{
    Json,
    http::StatusCode,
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
    /// Authentication is missing or invalid.
    #[error("unauthorized")]
    Unauthorized,
    /// The authenticated caller lacks permission for this action.
    #[error("forbidden")]
    Forbidden,
    /// The requested resource does not exist.
    #[error("not found: {0}")]
    NotFound(String),
    /// The request conflicts with the current state of the resource.
    #[error("conflict: {0}")]
    Conflict(String),
    /// The caller exceeded a rate limit.
    #[error("too many requests")]
    TooManyRequests,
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
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::Forbidden => StatusCode::FORBIDDEN,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::TooManyRequests => StatusCode::TOO_MANY_REQUESTS,
            Self::Internal(_) | Self::InternalMessage(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// Stable machine-readable error code for the response envelope.
    pub fn code(&self) -> &'static str {
        match self {
            Self::BadRequest(_) => "BAD_REQUEST",
            Self::Unauthorized => "UNAUTHORIZED",
            Self::Forbidden => "FORBIDDEN",
            Self::NotFound(_) => "NOT_FOUND",
            Self::Conflict(_) => "CONFLICT",
            Self::TooManyRequests => "TOO_MANY_REQUESTS",
            Self::Internal(_) | Self::InternalMessage(_) => "INTERNAL_SERVER_ERROR",
        }
    }

    /// Message safe to show to clients.
    pub fn client_message(&self) -> String {
        match self {
            Self::BadRequest(message) | Self::NotFound(message) | Self::Conflict(message) => {
                message.clone()
            }
            Self::Unauthorized => "Authentication is required".to_owned(),
            Self::Forbidden => "You do not have permission to perform this action".to_owned(),
            Self::TooManyRequests => "Too many requests".to_owned(),
            Self::Internal(_) | Self::InternalMessage(_) => INTERNAL_ERROR_MESSAGE.to_owned(),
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

        if self.is_internal() {
            tracing::error!(status = status.as_u16(), code, error = %self, "request failed with internal error");
        }

        let body = ErrorEnvelope {
            error: ErrorBody { code, message },
        };

        (status, Json(body)).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_codes_and_codes_match_variants() {
        let cases: Vec<(AppError, StatusCode, &str)> = vec![
            (
                AppError::BadRequest("missing field".into()),
                StatusCode::BAD_REQUEST,
                "BAD_REQUEST",
            ),
            (
                AppError::Unauthorized,
                StatusCode::UNAUTHORIZED,
                "UNAUTHORIZED",
            ),
            (AppError::Forbidden, StatusCode::FORBIDDEN, "FORBIDDEN"),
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
                AppError::TooManyRequests,
                StatusCode::TOO_MANY_REQUESTS,
                "TOO_MANY_REQUESTS",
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
    }
}
