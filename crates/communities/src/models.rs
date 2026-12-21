//! Domain models and service inputs for communities, members, and channels.

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::roles::Role;

/// Kind of a channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChannelKind {
    Text,
    Voice,
}

impl ChannelKind {
    /// Database and wire representation.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Voice => "voice",
        }
    }

    /// Parse a database/wire channel-kind string.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "text" => Some(Self::Text),
            "voice" => Some(Self::Voice),
            _ => None,
        }
    }
}

/// Community as seen by a specific member, with `invite_code` filtered by the
/// caller's role (visible only to owners and admins).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommunityRecord {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub icon_url: Option<String>,
    pub owner_id: Uuid,
    pub invite_code: Option<String>,
    pub role: Role,
    pub created_at: DateTime<Utc>,
}

/// Public summary of a user embedded in member listings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserSummary {
    pub id: Uuid,
    pub username: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
    pub bio: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Community membership with the member's public user summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommunityMemberRecord {
    pub user: UserSummary,
    pub role: Role,
    pub joined_at: DateTime<Utc>,
}

/// Channel within a community.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelRecord {
    pub id: Uuid,
    pub community_id: Uuid,
    pub name: String,
    pub topic: Option<String>,
    pub kind: ChannelKind,
    pub position: i32,
    pub created_at: DateTime<Utc>,
}

/// Input for creating a community.
#[derive(Debug, Clone)]
pub struct CreateCommunityInput {
    pub name: String,
    pub description: Option<String>,
    pub icon_url: Option<String>,
}

/// Input for partially updating a community.
///
/// `None` leaves a field unchanged; for `description` and `icon_url`, outer
/// `Some` with inner `None` clears the stored value.
#[derive(Debug, Clone, Default)]
pub struct UpdateCommunityInput {
    pub name: Option<String>,
    pub description: Option<Option<String>>,
    pub icon_url: Option<Option<String>>,
}

/// Input for creating a channel. `position: None` uses the next position among
/// channels of the same kind.
#[derive(Debug, Clone)]
pub struct CreateChannelInput {
    pub name: String,
    pub kind: ChannelKind,
    pub topic: Option<String>,
    pub position: Option<i32>,
}

/// Input for partially updating a channel.
#[derive(Debug, Clone, Default)]
pub struct UpdateChannelInput {
    pub name: Option<String>,
    pub topic: Option<Option<String>>,
    pub position: Option<i32>,
}
