//! Typed domain errors for the authentication crate.
//!
//! Domain errors intentionally carry no HTTP status codes; `server/api` maps
//! each variant onto its HTTP status, error code, and wire message.

use thiserror::Error;

/// Errors produced by authentication and user-profile operations.
#[derive(Debug, Error)]
pub enum AuthError {
    /// Input failed validation. The message is safe to show to clients.
    #[error("{0}")]
    InvalidInput(String),
    /// Login failed for an unknown username or a wrong password.
    #[error("invalid credentials")]
    InvalidCredentials,
    /// The platform registration code was missing or did not match.
    #[error("invalid registration code")]
    InvalidRegistrationCode,
    /// A user with the same username (case-insensitive) already exists.
    #[error("username is already taken")]
    UsernameTaken,
    /// An access or refresh token was missing, malformed, expired, or revoked.
    #[error("unauthorized")]
    Unauthorized,
    /// The requested user does not exist.
    #[error("not found")]
    NotFound,
    /// A database operation failed. Details are for server logs only.
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
    /// An internal failure whose details must not be returned to clients.
    #[error("internal error: {0}")]
    Internal(String),
}
