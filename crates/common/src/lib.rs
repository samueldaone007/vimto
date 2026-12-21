//! Shared primitives, wire types, and protocol constants for Vimto.
//!
//! This crate has no dependencies on other workspace crates and defines the
//! `snake_case` JSON DTOs shared by `server/api` and domain crates.

pub mod auth;
pub mod community;
pub mod user;

/// Version of the Vimto client/server protocol.
pub const PROTOCOL_VERSION: u16 = 1;

pub use auth::{
    LoginRequest, LogoutRequest, RefreshRequest, RegisterRequest, TokenResponse, UserResponse,
};
pub use community::{
    Channel, ChannelKind, ChannelListResponse, ChannelResponse, Community, CommunityListResponse,
    CommunityMember, CommunityMemberListResponse, CommunityMemberResponse, CommunityResponse,
    CreateChannelRequest, CreateCommunityRequest, JoinCommunityRequest, Role, UpdateChannelRequest,
    UpdateCommunityRequest, UpdateMemberRoleRequest,
};
pub use user::{PublicUser, UpdateMeRequest};
