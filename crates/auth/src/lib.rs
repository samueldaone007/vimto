//! Authentication and session domain for Vimto.
//!
//! Owns users, Argon2id password hashing/verification, access JWTs,
//! refresh-token rotation families, public profile operations, friendships,
//! friend requests, blocks, and user search. This crate contains no
//! HTTP/Axum code; `server/api` maps errors onto the JSON error envelope.

pub mod error;
pub mod password;
pub mod service;
pub mod social;
pub mod tokens;
pub mod validation;

pub use error::AuthError;
pub use service::{
    AuthConfig, AuthService, ProfileUpdate, RegisterInput, TokenBundle, UserProfile,
};
pub use social::{
    AcceptOutcome, BlockOutcome, FriendRequestAction, FriendRequestRecord, SocialError,
    SocialFriendshipRecord, SocialService,
};
