//! Domain errors for the voice crate.

use thiserror::Error;

/// Errors produced by voice token minting and webhook verification helpers.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum VoiceError {
    /// Invalid input or configuration for a voice operation.
    #[error("{0}")]
    InvalidInput(String),
    /// Internal failure (token signing, bad credentials, etc.).
    #[error("{0}")]
    Internal(String),
}

/// Errors from verifying a LiveKit webhook JWT.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum WebhookAuthError {
    /// Missing, malformed, wrongly signed, or wrong-algorithm token.
    #[error("invalid webhook token")]
    InvalidToken,
    /// Token `iss` does not match the configured LiveKit API key.
    #[error("invalid webhook issuer")]
    InvalidIssuer,
    /// Token `exp` is present and in the past.
    #[error("expired webhook token")]
    Expired,
}

/// Errors from 1:1 call registry transitions.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum CallError {
    /// Unknown call id, or the actor is neither caller nor callee.
    #[error("Call not found")]
    NotFound,
    /// The actor is a participant but has the wrong role for the operation.
    #[error("{0}")]
    Forbidden(String),
    /// The call exists but its state does not allow the operation.
    #[error("{0}")]
    Conflict(String),
    /// The caller is already in an active (ringing or accepted) call.
    #[error("You are already in a call")]
    CallerBusy,
    /// The callee is already in an active (ringing or accepted) call.
    #[error("User is busy")]
    CalleeBusy,
}
