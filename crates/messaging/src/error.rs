//! Typed domain errors for the messaging crate.
//!
//! Domain errors carry no HTTP status codes; `server/api` maps each variant
//! onto the JSON error envelope.

use thiserror::Error;

/// Errors produced by message and read-state operations.
#[derive(Debug, Error)]
pub enum MessagingError {
    /// Input failed validation. The message is safe to show to clients.
    #[error("{0}")]
    InvalidInput(String),
    /// The caller is a member but lacks the required role/ownership.
    #[error("{0}")]
    Forbidden(String),
    /// The resource does not exist or is hidden from the caller.
    #[error("{0}")]
    NotFound(String),
    /// The request conflicts with the current state (e.g. editing a
    /// tombstoned message).
    #[error("{0}")]
    Conflict(String),
    /// A database operation failed. Details are for server logs only.
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
    /// An internal failure whose details must not be returned to clients.
    #[error("internal error: {0}")]
    Internal(String),
}
