//! Authentication and session domain for Vimto.
//!
//! Owns users, Argon2id password hashing/verification, access JWTs,
//! refresh-token rotation families, and public profile operations. This crate
//! contains no HTTP/Axum code; `server/api` maps [`AuthError`] onto the JSON
//! error envelope.

pub mod error;
pub mod password;
pub mod service;
pub mod tokens;
pub mod validation;

pub use error::AuthError;
pub use service::{
    AuthConfig, AuthService, ProfileUpdate, RegisterInput, TokenBundle, UserProfile,
};
