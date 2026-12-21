//! Typed domain errors for the communities crate.
//!
//! Domain errors carry no HTTP status codes; `server/api` maps each variant
//! onto the JSON error envelope.

use thiserror::Error;

/// Errors produced by community, membership, and channel operations.
#[derive(Debug, Error)]
pub enum CommunitiesError {
    /// Input failed validation. The message is safe to show to clients.
    #[error("{0}")]
    InvalidInput(String),
    /// The caller is a member (or authenticated) but lacks the required role.
    #[error("{0}")]
    Forbidden(String),
    /// The resource does not exist or is hidden from the caller.
    #[error("{0}")]
    NotFound(String),
    /// The request conflicts with the current state (duplicate name, already a
    /// member).
    #[error("{0}")]
    Conflict(String),
    /// A database operation failed. Details are for server logs only.
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
    /// An internal failure whose details must not be returned to clients.
    #[error("internal error: {0}")]
    Internal(String),
}
