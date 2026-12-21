//! Community, membership, role, and channel wire types.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::user::{PublicUser, deserialize_double_option};

/// Role of a user within a community. Serialized lowercase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Owner,
    Admin,
    Member,
}

/// Kind of channel. Serialized lowercase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChannelKind {
    Text,
    Voice,
}

/// Community as seen by the calling member. `invite_code` is present only
/// when the caller's `role` is `owner` or `admin`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Community {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub icon_url: Option<String>,
    pub owner_id: Uuid,
    pub invite_code: Option<String>,
    pub role: Role,
    pub created_at: DateTime<Utc>,
}

/// A community member with their public user profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommunityMember {
    pub user: PublicUser,
    pub role: Role,
    pub joined_at: DateTime<Utc>,
}

/// Channel within a community.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Channel {
    pub id: Uuid,
    pub community_id: Uuid,
    pub name: String,
    pub topic: Option<String>,
    pub kind: ChannelKind,
    pub position: i32,
    pub created_at: DateTime<Utc>,
}

/// Request body for `POST /v1/communities`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CreateCommunityRequest {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub icon_url: Option<String>,
}

/// Request body for `PATCH /v1/communities/{id}`. Omitted fields are
/// unchanged; explicit `null` clears `description`/`icon_url`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct UpdateCommunityRequest {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "deserialize_double_option")]
    pub description: Option<Option<String>>,
    #[serde(default, deserialize_with = "deserialize_double_option")]
    pub icon_url: Option<Option<String>>,
}

/// Request body for `POST /v1/communities/join`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct JoinCommunityRequest {
    pub invite_code: String,
}

/// Request body for `PATCH /v1/communities/{id}/members/{user_id}`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct UpdateMemberRoleRequest {
    pub role: Role,
}

/// Request body for `POST /v1/communities/{id}/channels`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CreateChannelRequest {
    pub name: String,
    pub kind: ChannelKind,
    #[serde(default)]
    pub topic: Option<String>,
    #[serde(default)]
    pub position: Option<i32>,
}

/// Request body for `PATCH /v1/channels/{id}`. Omitted fields are unchanged;
/// explicit `null` clears `topic`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct UpdateChannelRequest {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "deserialize_double_option")]
    pub topic: Option<Option<String>>,
    #[serde(default)]
    pub position: Option<i32>,
}

/// Response wrapper for a single community.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommunityResponse {
    pub community: Community,
}

/// Response wrapper for a community list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommunityListResponse {
    pub communities: Vec<Community>,
}

/// Response wrapper for a single member.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommunityMemberResponse {
    pub member: CommunityMember,
}

/// Response wrapper for a member list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommunityMemberListResponse {
    pub members: Vec<CommunityMember>,
}

/// Response wrapper for a single channel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelResponse {
    pub channel: Channel,
}

/// Response wrapper for a channel list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelListResponse {
    pub channels: Vec<Channel>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn roles_and_channel_kinds_serialize_lowercase() {
        assert_eq!(serde_json::to_value(Role::Owner).unwrap(), json!("owner"));
        assert_eq!(serde_json::to_value(Role::Admin).unwrap(), json!("admin"));
        assert_eq!(serde_json::to_value(Role::Member).unwrap(), json!("member"));
        assert_eq!(
            serde_json::to_value(ChannelKind::Text).unwrap(),
            json!("text")
        );
        assert_eq!(
            serde_json::to_value(ChannelKind::Voice).unwrap(),
            json!("voice")
        );
        assert!(serde_json::from_value::<Role>(json!("Owner")).is_err());
        assert!(serde_json::from_value::<Role>(json!("superadmin")).is_err());
        assert!(serde_json::from_value::<ChannelKind>(json!("video")).is_err());
    }

    #[test]
    fn update_community_request_distinguishes_missing_from_null() {
        let request: UpdateCommunityRequest = serde_json::from_value(json!({})).expect("valid");
        assert_eq!(request.name, None);
        assert_eq!(request.description, None);
        assert_eq!(request.icon_url, None);

        let request: UpdateCommunityRequest =
            serde_json::from_value(json!({ "description": null, "icon_url": null }))
                .expect("valid");
        assert_eq!(request.description, Some(None));
        assert_eq!(request.icon_url, Some(None));

        let request: UpdateCommunityRequest = serde_json::from_value(json!({
            "name": "New",
            "description": "hello",
            "icon_url": "https://example.com/i.png"
        }))
        .expect("valid");
        assert_eq!(request.name.as_deref(), Some("New"));
        assert_eq!(request.description, Some(Some("hello".to_owned())));
        assert_eq!(
            request.icon_url,
            Some(Some("https://example.com/i.png".to_owned()))
        );
    }

    #[test]
    fn update_channel_request_distinguishes_missing_from_null() {
        let request: UpdateChannelRequest = serde_json::from_value(json!({})).expect("valid");
        assert_eq!(request.name, None);
        assert_eq!(request.topic, None);
        assert_eq!(request.position, None);

        let request: UpdateChannelRequest =
            serde_json::from_value(json!({ "topic": null })).expect("valid");
        assert_eq!(request.topic, Some(None));

        let request: UpdateChannelRequest =
            serde_json::from_value(json!({ "name": "renamed", "topic": "t", "position": 3 }))
                .expect("valid");
        assert_eq!(request.name.as_deref(), Some("renamed"));
        assert_eq!(request.topic, Some(Some("t".to_owned())));
        assert_eq!(request.position, Some(3));
    }
}
