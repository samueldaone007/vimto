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
