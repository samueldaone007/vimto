//! Communities, memberships, roles, and channels domain for Vimto.
//!
//! Owns community CRUD, invite codes, membership roles (owner/admin/member),
//! ownership transfer, and channel management. This crate contains no
//! HTTP/Axum code; `server/api` maps [`CommunitiesError`] onto the JSON error
//! envelope.

pub mod error;
pub mod models;
pub mod roles;
pub mod service;
pub mod validation;

pub use error::CommunitiesError;
pub use models::{
    ChannelKind, ChannelRecord, CommunityMemberRecord, CommunityRecord, CreateChannelInput,
    CreateCommunityInput, UpdateChannelInput, UpdateCommunityInput, UserSummary,
};
pub use roles::Role;
pub use service::CommunitiesService;
