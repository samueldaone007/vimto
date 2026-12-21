//! Friends, friend requests, and block wire types.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::user::PublicUser;

/// A pending friend request as seen by either party. `from` is always the
/// requester (`requested_by`) and `to` is the recipient.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FriendRequest {
    /// `friendships.id` (used for accept/decline routes).
    pub id: Uuid,
    /// User who sent the request.
    pub from: PublicUser,
    /// User who received the request.
    pub to: PublicUser,
    /// When the request row was first created (preserved if re-opened).
    pub created_at: DateTime<Utc>,
}

/// A friendship row as carried by `friendship.created` events.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Friendship {
    pub id: Uuid,
    /// Canonical pair min id.
    pub user_a: Uuid,
    /// Canonical pair max id.
    pub user_b: Uuid,
    /// Which participant sent the original request.
    pub requested_by: Uuid,
    /// `"accepted"` in `friendship.created` events.
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Request body for `POST /v1/friends/requests`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SendFriendRequest {
    /// Target user id.
    pub user_id: Uuid,
}

/// Response body for `GET /v1/friends`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FriendsResponse {
    pub friends: Vec<PublicUser>,
}

/// Response body for `GET /v1/blocks` (users the caller has blocked,
/// ordered `username ASC`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockListResponse {
    pub blocks: Vec<PublicUser>,
}

/// Response body for `GET /v1/friends/requests`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FriendRequestsResponse {
    /// Pending requests sent to the caller.
    pub incoming: Vec<FriendRequest>,
    /// Pending requests sent by the caller.
    pub outgoing: Vec<FriendRequest>,
}

/// Response body for `POST /v1/friends/requests`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FriendRequestResponse {
    pub request: FriendRequest,
}

/// Response body for accepting a friend request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FriendResponse {
    /// The other user, now a friend.
    pub friend: PublicUser,
}

/// Response body for `GET /v1/users?query=`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserSearchResponse {
    pub users: Vec<PublicUser>,
}
