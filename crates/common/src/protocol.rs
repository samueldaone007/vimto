//! Authoritative WebSocket protocol wire types (Phase 3+).
//!
//! Every frame in both directions is an envelope:
//!
//! ```json
//! { "v": 1, "type": "<event-or-command>", "payload": { ... } }
//! ```
//!
//! `ServerEvent` serializes directly into this envelope with `"v": 1`.
//! Payload structs use `snake_case` field names and are safe to mirror in
//! TypeScript clients; unknown fields and unknown event/command types must be
//! ignored by clients and the server alike.

use std::fmt;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize, Serializer};
use uuid::Uuid;

use crate::PROTOCOL_VERSION;
use crate::call::CallEndReason;
use crate::community::{Channel, Community, Role};
use crate::direct::DirectMessage;
use crate::friends::Friendship;
use crate::message::{ChannelRead, Message};
use crate::user::PublicUser;
use crate::voice::{VoiceParticipant, VoiceState};

/// Generic WebSocket envelope used in both directions.
///
/// - Server → client: `type` is a server event name such as `"ready"` or
///   `"channel.created"`.
/// - Client → server: `type` is a client command name. Unknown types and
///   unsupported `v` values are ignored by the server.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WsEnvelope {
    /// Envelope/protocol version. Always `1` for this server; clients must
    /// ignore frames with an unsupported value.
    pub v: u16,
    /// Event or command name.
    #[serde(rename = "type")]
    pub kind: String,
    /// Event- or command-specific payload object.
    pub payload: serde_json::Value,
}

/// Payload of the first message sent after a WebSocket upgrade.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadyPayload {
    /// The authenticated user.
    pub user: PublicUser,
    /// Communities the user belongs to, in the same order as
    /// `GET /v1/communities` (joined_at ASC), each with its channels in the
    /// same order as `GET /v1/communities/{id}/channels`.
    pub communities: Vec<ReadyCommunity>,
    /// Users currently online that share at least one community with the
    /// caller, plus the caller themself.
    pub online_user_ids: Vec<Uuid>,
    /// The caller's channel read markers (`channel_reads` rows); may be empty.
    pub read_state: Vec<ChannelRead>,
    /// In-memory voice state for voice channels in the caller's communities
    /// that currently have participants (empty channels omitted; ordered
    /// channel_id ASC).
    pub voice_states: Vec<VoiceState>,
}

/// One community entry in the `ready` snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadyCommunity {
    /// Community as seen by the caller (role included; invite_code only for
    /// owner/admin, exactly like REST).
    pub community: Community,
    /// Channels in text-then-voice, position, created_at, id order.
    pub channels: Vec<Channel>,
}

/// Presence status values used by `presence.updated`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PresenceStatus {
    /// The user has at least one live WebSocket connection.
    Online,
    /// The user has no connections and the presence grace window elapsed.
    Offline,
}

/// Payload of `presence.updated`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresenceUpdatedPayload {
    /// User whose presence changed.
    pub user_id: Uuid,
    /// New presence status.
    pub status: PresenceStatus,
}

/// Payload of `channel.created`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelCreatedPayload {
    /// The newly created channel.
    pub channel: Channel,
}

/// Payload of `channel.updated`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelUpdatedPayload {
    /// The updated channel.
    pub channel: Channel,
}

/// Payload of `channel.deleted`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelDeletedPayload {
    /// Id of the deleted channel.
    pub id: Uuid,
    /// Community the channel belonged to.
    pub community_id: Uuid,
}

/// Payload of `community.member.joined`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommunityMemberJoinedPayload {
    /// Community that was joined.
    pub community_id: Uuid,
    /// User who became a member.
    pub user_id: Uuid,
    /// Role assigned to the new member.
    pub role: Role,
    /// When the membership row was created.
    pub joined_at: DateTime<Utc>,
}

/// Payload of `community.member.updated`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommunityMemberUpdatedPayload {
    /// Community where the role changed.
    pub community_id: Uuid,
    /// Member whose role changed.
    pub user_id: Uuid,
    /// The member's new role.
    pub role: Role,
}

/// Payload of `community.member.removed`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommunityMemberRemovedPayload {
    /// Community the user left or was removed from.
    pub community_id: Uuid,
    /// User who is no longer a member.
    pub user_id: Uuid,
}

/// Payload of `community.updated`. Clients refetch the community via REST
/// (the event intentionally carries no per-recipient fields such as
/// `invite_code`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommunityUpdatedPayload {
    /// Community whose details changed.
    pub community_id: Uuid,
}

/// Payload of `community.deleted`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommunityDeletedPayload {
    /// Community that was deleted.
    pub community_id: Uuid,
}

/// Payload of `message.created`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageCreatedPayload {
    /// The newly created message (content present, author embedded).
    pub message: Message,
}

/// Payload of `message.updated`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageUpdatedPayload {
    /// The edited message (`edited_at` set, content present).
    pub message: Message,
}

/// Payload of `message.deleted` (tombstone).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageDeletedPayload {
    /// Id of the tombstoned message.
    pub id: Uuid,
    /// Channel the message belongs to.
    pub channel_id: Uuid,
    /// When the message was tombstoned.
    pub deleted_at: DateTime<Utc>,
}

/// Payload of `typing.started`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypingStartedPayload {
    /// Channel where the user is typing.
    pub channel_id: Uuid,
    /// User who is typing.
    pub user_id: Uuid,
}

/// Payload of the client command `typing.start`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypingStartPayload {
    /// Text channel the user is typing in.
    pub channel_id: Uuid,
}

/// Payload of `friend.request.created` (delivered to the recipient only).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FriendRequestCreatedPayload {
    /// `friendships.id`.
    pub id: Uuid,
    /// User who sent the request (`requested_by`).
    pub from_user_id: Uuid,
    /// User who received the request.
    pub to_user_id: Uuid,
    /// When the request row was first created.
    pub created_at: DateTime<Utc>,
}

/// Payload of `friendship.created` (sent to both users when a request is
/// accepted).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FriendshipCreatedPayload {
    /// Accepted friendship row (`status: "accepted"`).
    pub friendship: Friendship,
}

/// Payload of `friendship.removed` (declined, unfriended, or removed by a
/// block).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FriendshipRemovedPayload {
    /// Canonical pair min id.
    pub user_a: Uuid,
    /// Canonical pair max id.
    pub user_b: Uuid,
}

/// Payload of `voice.state.updated` (sent to all community members after a
/// verified LiveKit webhook changes a voice channel's participant list).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceStateUpdatedPayload {
    /// Voice channel whose participants changed.
    pub channel_id: Uuid,
    /// Current participants ordered `joined_at ASC, identity ASC` (empty when
    /// the room finished).
    pub participants: Vec<VoiceParticipant>,
}

/// Payload of `dm.message.created` (both participants' connections).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DmMessageCreatedPayload {
    pub message: DirectMessage,
}

/// Payload of `dm.message.updated` (both participants' connections).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DmMessageUpdatedPayload {
    pub message: DirectMessage,
}

/// Payload of `dm.message.deleted` (tombstone; both participants).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DmMessageDeletedPayload {
    pub id: Uuid,
    pub conversation_id: Uuid,
    pub deleted_at: DateTime<Utc>,
}

/// Payload of `dm.typing.started` (other participant's connections only).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DmTypingStartedPayload {
    pub conversation_id: Uuid,
    pub user_id: Uuid,
}

/// Payload of the client command `dm.typing.start`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DmTypingStartPayload {
    pub conversation_id: Uuid,
}

/// Payload of `call.ring` (delivered to all of the callee's connections).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallRingPayload {
    pub call_id: Uuid,
    pub caller_id: Uuid,
    pub callee_id: Uuid,
    pub video: bool,
}

/// Payload of `call.accepted` (sent to both participants' connections).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallAcceptedPayload {
    pub call_id: Uuid,
}

/// Payload of `call.declined` (sent to both participants' connections).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallDeclinedPayload {
    pub call_id: Uuid,
}

/// Payload of `call.ended` (sent to both participants' connections).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallEndedPayload {
    pub call_id: Uuid,
    pub reason: CallEndReason,
}

/// Typed server → client events. Serializes directly to a [`WsEnvelope`]
/// with `"v": 1`, `"type"`, and `"payload"`.
#[derive(Debug, Clone, PartialEq)]
pub enum ServerEvent {
    /// First message after upgrade.
    Ready(ReadyPayload),
    /// A user's presence changed.
    PresenceUpdated(PresenceUpdatedPayload),
    /// A channel was created.
    ChannelCreated(ChannelCreatedPayload),
    /// A channel was updated.
    ChannelUpdated(ChannelUpdatedPayload),
    /// A channel was deleted.
    ChannelDeleted(ChannelDeletedPayload),
    /// A user joined a community.
    CommunityMemberJoined(CommunityMemberJoinedPayload),
    /// A member's role changed.
    CommunityMemberUpdated(CommunityMemberUpdatedPayload),
    /// A user left or was removed from a community.
    CommunityMemberRemoved(CommunityMemberRemovedPayload),
    /// A community's details changed; refetch via REST.
    CommunityUpdated(CommunityUpdatedPayload),
    /// A community was deleted.
    CommunityDeleted(CommunityDeletedPayload),
    /// A message was sent.
    MessageCreated(MessageCreatedPayload),
    /// A message was edited.
    MessageUpdated(MessageUpdatedPayload),
    /// A message was tombstoned.
    MessageDeleted(MessageDeletedPayload),
    /// A user started typing in a channel.
    TypingStarted(TypingStartedPayload),
    /// A friend request was sent (recipient only).
    FriendRequestCreated(FriendRequestCreatedPayload),
    /// A friend request was accepted.
    FriendshipCreated(FriendshipCreatedPayload),
    /// A friendship/request row was removed, declined, or cleared by a block.
    FriendshipRemoved(FriendshipRemovedPayload),
    /// A voice channel's participant list changed.
    VoiceStateUpdated(VoiceStateUpdatedPayload),
    /// A direct message was sent (both participants).
    DmMessageCreated(DmMessageCreatedPayload),
    /// A direct message was edited (both participants).
    DmMessageUpdated(DmMessageUpdatedPayload),
    /// A direct message was tombstoned (both participants).
    DmMessageDeleted(DmMessageDeletedPayload),
    /// A direct conversation peer started typing (peer only).
    DmTypingStarted(DmTypingStartedPayload),
    /// Incoming 1:1 call for the callee.
    CallRing(CallRingPayload),
    /// Callee accepted the call.
    CallAccepted(CallAcceptedPayload),
    /// Callee declined the call.
    CallDeclined(CallDeclinedPayload),
    /// Call finished or was aborted (declined, cancelled, timeout, ended).
    CallEnded(CallEndedPayload),
}

impl ServerEvent {
    /// Wire event name (`envelope.type`).
    pub const fn event_type(&self) -> &'static str {
        match self {
            Self::Ready(_) => "ready",
            Self::PresenceUpdated(_) => "presence.updated",
            Self::ChannelCreated(_) => "channel.created",
            Self::ChannelUpdated(_) => "channel.updated",
            Self::ChannelDeleted(_) => "channel.deleted",
            Self::CommunityMemberJoined(_) => "community.member.joined",
            Self::CommunityMemberUpdated(_) => "community.member.updated",
            Self::CommunityMemberRemoved(_) => "community.member.removed",
            Self::CommunityUpdated(_) => "community.updated",
            Self::CommunityDeleted(_) => "community.deleted",
            Self::MessageCreated(_) => "message.created",
            Self::MessageUpdated(_) => "message.updated",
            Self::MessageDeleted(_) => "message.deleted",
            Self::TypingStarted(_) => "typing.started",
            Self::FriendRequestCreated(_) => "friend.request.created",
            Self::FriendshipCreated(_) => "friendship.created",
            Self::FriendshipRemoved(_) => "friendship.removed",
            Self::VoiceStateUpdated(_) => "voice.state.updated",
            Self::DmMessageCreated(_) => "dm.message.created",
            Self::DmMessageUpdated(_) => "dm.message.updated",
            Self::DmMessageDeleted(_) => "dm.message.deleted",
            Self::DmTypingStarted(_) => "dm.typing.started",
            Self::CallRing(_) => "call.ring",
            Self::CallAccepted(_) => "call.accepted",
            Self::CallDeclined(_) => "call.declined",
            Self::CallEnded(_) => "call.ended",
        }
    }

    /// Convert into the generic JSON envelope form.
    pub fn to_envelope(&self) -> WsEnvelope {
        let payload = match self {
            Self::Ready(payload) => serde_json::to_value(payload),
            Self::PresenceUpdated(payload) => serde_json::to_value(payload),
            Self::ChannelCreated(payload) => serde_json::to_value(payload),
            Self::ChannelUpdated(payload) => serde_json::to_value(payload),
            Self::ChannelDeleted(payload) => serde_json::to_value(payload),
            Self::CommunityMemberJoined(payload) => serde_json::to_value(payload),
            Self::CommunityMemberUpdated(payload) => serde_json::to_value(payload),
            Self::CommunityMemberRemoved(payload) => serde_json::to_value(payload),
            Self::CommunityUpdated(payload) => serde_json::to_value(payload),
            Self::CommunityDeleted(payload) => serde_json::to_value(payload),
            Self::MessageCreated(payload) => serde_json::to_value(payload),
            Self::MessageUpdated(payload) => serde_json::to_value(payload),
            Self::MessageDeleted(payload) => serde_json::to_value(payload),
            Self::TypingStarted(payload) => serde_json::to_value(payload),
            Self::FriendRequestCreated(payload) => serde_json::to_value(payload),
            Self::FriendshipCreated(payload) => serde_json::to_value(payload),
            Self::FriendshipRemoved(payload) => serde_json::to_value(payload),
            Self::VoiceStateUpdated(payload) => serde_json::to_value(payload),
            Self::DmMessageCreated(payload) => serde_json::to_value(payload),
            Self::DmMessageUpdated(payload) => serde_json::to_value(payload),
            Self::DmMessageDeleted(payload) => serde_json::to_value(payload),
            Self::DmTypingStarted(payload) => serde_json::to_value(payload),
            Self::CallRing(payload) => serde_json::to_value(payload),
            Self::CallAccepted(payload) => serde_json::to_value(payload),
            Self::CallDeclined(payload) => serde_json::to_value(payload),
            Self::CallEnded(payload) => serde_json::to_value(payload),
        }
        .unwrap_or(serde_json::Value::Null);
        WsEnvelope {
            v: PROTOCOL_VERSION,
            kind: self.event_type().to_owned(),
            payload,
        }
    }
}

impl fmt::Display for ServerEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.event_type())
    }
}

/// Serialize any event payload as the standard `{ v, type, payload }`
/// envelope without intermediate `Value` allocation.
fn serialize_envelope<S, P>(serializer: S, kind: &str, payload: &P) -> Result<S::Ok, S::Error>
where
    S: Serializer,
    P: Serialize,
{
    #[derive(Serialize)]
    struct Envelope<'a, P: Serialize> {
        v: u16,
        #[serde(rename = "type")]
        kind: &'a str,
        payload: &'a P,
    }
    Envelope {
        v: PROTOCOL_VERSION,
        kind,
        payload,
    }
    .serialize(serializer)
}

impl Serialize for ServerEvent {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let kind = self.event_type();
        match self {
            Self::Ready(payload) => serialize_envelope(serializer, kind, payload),
            Self::PresenceUpdated(payload) => serialize_envelope(serializer, kind, payload),
            Self::ChannelCreated(payload) => serialize_envelope(serializer, kind, payload),
            Self::ChannelUpdated(payload) => serialize_envelope(serializer, kind, payload),
            Self::ChannelDeleted(payload) => serialize_envelope(serializer, kind, payload),
            Self::CommunityMemberJoined(payload) => serialize_envelope(serializer, kind, payload),
            Self::CommunityMemberUpdated(payload) => serialize_envelope(serializer, kind, payload),
            Self::CommunityMemberRemoved(payload) => serialize_envelope(serializer, kind, payload),
            Self::CommunityUpdated(payload) => serialize_envelope(serializer, kind, payload),
            Self::CommunityDeleted(payload) => serialize_envelope(serializer, kind, payload),
            Self::MessageCreated(payload) => serialize_envelope(serializer, kind, payload),
            Self::MessageUpdated(payload) => serialize_envelope(serializer, kind, payload),
            Self::MessageDeleted(payload) => serialize_envelope(serializer, kind, payload),
            Self::TypingStarted(payload) => serialize_envelope(serializer, kind, payload),
            Self::FriendRequestCreated(payload) => serialize_envelope(serializer, kind, payload),
            Self::FriendshipCreated(payload) => serialize_envelope(serializer, kind, payload),
            Self::FriendshipRemoved(payload) => serialize_envelope(serializer, kind, payload),
            Self::VoiceStateUpdated(payload) => serialize_envelope(serializer, kind, payload),
            Self::DmMessageCreated(payload) => serialize_envelope(serializer, kind, payload),
            Self::DmMessageUpdated(payload) => serialize_envelope(serializer, kind, payload),
            Self::DmMessageDeleted(payload) => serialize_envelope(serializer, kind, payload),
            Self::DmTypingStarted(payload) => serialize_envelope(serializer, kind, payload),
            Self::CallRing(payload) => serialize_envelope(serializer, kind, payload),
            Self::CallAccepted(payload) => serialize_envelope(serializer, kind, payload),
            Self::CallDeclined(payload) => serialize_envelope(serializer, kind, payload),
            Self::CallEnded(payload) => serialize_envelope(serializer, kind, payload),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::community::ChannelKind;

    fn sample_user() -> PublicUser {
        let created_at = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        PublicUser {
            id: Uuid::nil(),
            username: "ada".to_owned(),
            display_name: "Ada".to_owned(),
            avatar_url: None,
            bio: Some("bio".to_owned()),
            created_at,
        }
    }

    fn sample_community() -> Community {
        Community {
            id: Uuid::from_u128(1),
            name: "Club".to_owned(),
            description: None,
            icon_url: None,
            owner_id: sample_user().id,
            invite_code: Some("ABCD2345".to_owned()),
            role: Role::Owner,
            created_at: DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp"),
        }
    }

    fn sample_channel() -> Channel {
        Channel {
            id: Uuid::from_u128(2),
            community_id: Uuid::from_u128(1),
            name: "general".to_owned(),
            topic: Some("hello".to_owned()),
            kind: ChannelKind::Text,
            position: 0,
            created_at: DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp"),
        }
    }

    fn sample_message() -> Message {
        Message {
            id: Uuid::from_u128(3),
            channel_id: Uuid::from_u128(2),
            author_id: sample_user().id,
            author: sample_user(),
            content: Some("hello".to_owned()),
            created_at: DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp"),
            edited_at: None,
            deleted_at: None,
        }
    }

    fn sample_read() -> ChannelRead {
        ChannelRead {
            channel_id: Uuid::from_u128(2),
            last_read_message_id: Uuid::from_u128(3),
            updated_at: DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp"),
        }
    }

    fn sample_friendship() -> Friendship {
        Friendship {
            id: Uuid::from_u128(4),
            user_a: Uuid::from_u128(1),
            user_b: Uuid::from_u128(2),
            requested_by: Uuid::from_u128(1),
            status: "accepted".to_owned(),
            created_at: DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp"),
            updated_at: DateTime::from_timestamp(1_800_000_100, 0).expect("timestamp"),
        }
    }

    fn sample_voice_state() -> VoiceState {
        VoiceState {
            channel_id: Uuid::from_u128(2),
            participants: vec![VoiceParticipant {
                identity: "0190f0f0-0000-7000-8000-000000000001".to_owned(),
                user_id: Some(Uuid::from_u128(1)),
                name: Some("Ada".to_owned()),
                joined_at: DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp"),
            }],
        }
    }

    fn sample_dm_message() -> DirectMessage {
        DirectMessage {
            id: Uuid::from_u128(6),
            conversation_id: Uuid::from_u128(7),
            author_id: sample_user().id,
            author: sample_user(),
            content: Some("hello dm".to_owned()),
            created_at: DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp"),
            edited_at: None,
            deleted_at: None,
        }
    }

    fn sorted_keys(value: &serde_json::Value) -> Vec<String> {
        let mut keys: Vec<String> = value.as_object().expect("object").keys().cloned().collect();
        keys.sort();
        keys
    }

    #[test]
    fn ws_envelope_roundtrips_and_ignores_unknown_fields() {
        let envelope = WsEnvelope {
            v: PROTOCOL_VERSION,
            kind: "typing.start".to_owned(),
            payload: json!({ "channel_id": "abc" }),
        };
        let value = serde_json::to_value(&envelope).expect("serialize");
        assert_eq!(sorted_keys(&value), vec!["payload", "type", "v"]);
        assert_eq!(value["v"], 1);
        assert_eq!(value["type"], "typing.start");
        let parsed: WsEnvelope = serde_json::from_value(value).expect("deserialize");
        assert_eq!(parsed, envelope);

        // Unknown extra fields are ignored.
        let parsed: WsEnvelope = serde_json::from_value(json!({
            "v": 1,
            "type": "unknown.command",
            "payload": {},
            "future_field": true
        }))
        .expect("deserialize with unknown field");
        assert_eq!(parsed.kind, "unknown.command");
    }

    #[test]
    fn every_server_event_serializes_to_envelope_with_v1() {
        let joined_at = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        let events = vec![
            (
                ServerEvent::Ready(ReadyPayload {
                    user: sample_user(),
                    communities: vec![ReadyCommunity {
                        community: sample_community(),
                        channels: vec![sample_channel()],
                    }],
                    online_user_ids: vec![Uuid::nil()],
                    read_state: vec![sample_read()],
                    voice_states: vec![sample_voice_state()],
                }),
                "ready",
                vec![
                    "communities",
                    "online_user_ids",
                    "read_state",
                    "user",
                    "voice_states",
                ],
            ),
            (
                ServerEvent::PresenceUpdated(PresenceUpdatedPayload {
                    user_id: Uuid::nil(),
                    status: PresenceStatus::Online,
                }),
                "presence.updated",
                vec!["status", "user_id"],
            ),
            (
                ServerEvent::ChannelCreated(ChannelCreatedPayload {
                    channel: sample_channel(),
                }),
                "channel.created",
                vec!["channel"],
            ),
            (
                ServerEvent::ChannelUpdated(ChannelUpdatedPayload {
                    channel: sample_channel(),
                }),
                "channel.updated",
                vec!["channel"],
            ),
            (
                ServerEvent::ChannelDeleted(ChannelDeletedPayload {
                    id: Uuid::from_u128(2),
                    community_id: Uuid::from_u128(1),
                }),
                "channel.deleted",
                vec!["community_id", "id"],
            ),
            (
                ServerEvent::CommunityMemberJoined(CommunityMemberJoinedPayload {
                    community_id: Uuid::from_u128(1),
                    user_id: Uuid::nil(),
                    role: Role::Member,
                    joined_at,
                }),
                "community.member.joined",
                vec!["community_id", "joined_at", "role", "user_id"],
            ),
            (
                ServerEvent::CommunityMemberUpdated(CommunityMemberUpdatedPayload {
                    community_id: Uuid::from_u128(1),
                    user_id: Uuid::nil(),
                    role: Role::Admin,
                }),
                "community.member.updated",
                vec!["community_id", "role", "user_id"],
            ),
            (
                ServerEvent::CommunityMemberRemoved(CommunityMemberRemovedPayload {
                    community_id: Uuid::from_u128(1),
                    user_id: Uuid::nil(),
                }),
                "community.member.removed",
                vec!["community_id", "user_id"],
            ),
            (
                ServerEvent::CommunityUpdated(CommunityUpdatedPayload {
                    community_id: Uuid::from_u128(1),
                }),
                "community.updated",
                vec!["community_id"],
            ),
            (
                ServerEvent::CommunityDeleted(CommunityDeletedPayload {
                    community_id: Uuid::from_u128(1),
                }),
                "community.deleted",
                vec!["community_id"],
            ),
            (
                ServerEvent::MessageCreated(MessageCreatedPayload {
                    message: sample_message(),
                }),
                "message.created",
                vec!["message"],
            ),
            (
                ServerEvent::MessageUpdated(MessageUpdatedPayload {
                    message: sample_message(),
                }),
                "message.updated",
                vec!["message"],
            ),
            (
                ServerEvent::MessageDeleted(MessageDeletedPayload {
                    id: Uuid::from_u128(3),
                    channel_id: Uuid::from_u128(2),
                    deleted_at: DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp"),
                }),
                "message.deleted",
                vec!["channel_id", "deleted_at", "id"],
            ),
            (
                ServerEvent::TypingStarted(TypingStartedPayload {
                    channel_id: Uuid::from_u128(2),
                    user_id: Uuid::nil(),
                }),
                "typing.started",
                vec!["channel_id", "user_id"],
            ),
            (
                ServerEvent::FriendRequestCreated(FriendRequestCreatedPayload {
                    id: Uuid::from_u128(4),
                    from_user_id: Uuid::from_u128(1),
                    to_user_id: Uuid::from_u128(2),
                    created_at: DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp"),
                }),
                "friend.request.created",
                vec!["created_at", "from_user_id", "id", "to_user_id"],
            ),
            (
                ServerEvent::FriendshipCreated(FriendshipCreatedPayload {
                    friendship: sample_friendship(),
                }),
                "friendship.created",
                vec!["friendship"],
            ),
            (
                ServerEvent::FriendshipRemoved(FriendshipRemovedPayload {
                    user_a: Uuid::from_u128(1),
                    user_b: Uuid::from_u128(2),
                }),
                "friendship.removed",
                vec!["user_a", "user_b"],
            ),
            (
                ServerEvent::VoiceStateUpdated(VoiceStateUpdatedPayload {
                    channel_id: Uuid::from_u128(2),
                    participants: sample_voice_state().participants,
                }),
                "voice.state.updated",
                vec!["channel_id", "participants"],
            ),
            (
                ServerEvent::DmMessageCreated(DmMessageCreatedPayload {
                    message: sample_dm_message(),
                }),
                "dm.message.created",
                vec!["message"],
            ),
            (
                ServerEvent::DmMessageUpdated(DmMessageUpdatedPayload {
                    message: sample_dm_message(),
                }),
                "dm.message.updated",
                vec!["message"],
            ),
            (
                ServerEvent::DmMessageDeleted(DmMessageDeletedPayload {
                    id: Uuid::from_u128(6),
                    conversation_id: Uuid::from_u128(7),
                    deleted_at: DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp"),
                }),
                "dm.message.deleted",
                vec!["conversation_id", "deleted_at", "id"],
            ),
            (
                ServerEvent::DmTypingStarted(DmTypingStartedPayload {
                    conversation_id: Uuid::from_u128(7),
                    user_id: Uuid::from_u128(1),
                }),
                "dm.typing.started",
                vec!["conversation_id", "user_id"],
            ),
            (
                ServerEvent::CallRing(CallRingPayload {
                    call_id: Uuid::from_u128(5),
                    caller_id: Uuid::from_u128(1),
                    callee_id: Uuid::from_u128(2),
                    video: true,
                }),
                "call.ring",
                vec!["call_id", "callee_id", "caller_id", "video"],
            ),
            (
                ServerEvent::CallAccepted(CallAcceptedPayload {
                    call_id: Uuid::from_u128(5),
                }),
                "call.accepted",
                vec!["call_id"],
            ),
            (
                ServerEvent::CallDeclined(CallDeclinedPayload {
                    call_id: Uuid::from_u128(5),
                }),
                "call.declined",
                vec!["call_id"],
            ),
            (
                ServerEvent::CallEnded(CallEndedPayload {
                    call_id: Uuid::from_u128(5),
                    reason: CallEndReason::Timeout,
                }),
                "call.ended",
                vec!["call_id", "reason"],
            ),
        ];

        for (event, expected_type, expected_payload_keys) in events {
            let value = serde_json::to_value(&event).expect("serialize event");
            assert_eq!(sorted_keys(&value), vec!["payload", "type", "v"]);
            assert_eq!(value["v"], PROTOCOL_VERSION);
            assert_eq!(value["type"], expected_type);
            assert_eq!(sorted_keys(&value["payload"]), expected_payload_keys);

            // `to_envelope` agrees with direct serialization.
            let envelope = event.to_envelope();
            assert_eq!(envelope.v, PROTOCOL_VERSION);
            assert_eq!(envelope.kind, expected_type);
            assert_eq!(envelope.payload, value["payload"]);
        }
    }

    #[test]
    fn payload_field_values_match_contract() {
        let value = serde_json::to_value(ServerEvent::PresenceUpdated(PresenceUpdatedPayload {
            user_id: Uuid::nil(),
            status: PresenceStatus::Offline,
        }))
        .expect("serialize");
        assert_eq!(
            value["payload"],
            json!({ "user_id": Uuid::nil(), "status": "offline" })
        );

        let value = serde_json::to_value(ServerEvent::CommunityMemberJoined(
            CommunityMemberJoinedPayload {
                community_id: Uuid::from_u128(1),
                user_id: Uuid::from_u128(2),
                role: Role::Owner,
                joined_at: DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp"),
            },
        ))
        .expect("serialize");
        assert_eq!(value["payload"]["role"], "owner");
        assert_eq!(value["payload"]["user_id"], Uuid::from_u128(2).to_string());

        let value = serde_json::to_value(ServerEvent::Ready(ReadyPayload {
            user: sample_user(),
            communities: vec![ReadyCommunity {
                community: sample_community(),
                channels: vec![sample_channel()],
            }],
            online_user_ids: vec![Uuid::nil()],
            read_state: vec![sample_read()],
            voice_states: vec![sample_voice_state()],
        }))
        .expect("serialize");
        let community = &value["payload"]["communities"][0]["community"];
        assert_eq!(community["invite_code"], "ABCD2345");
        assert_eq!(community["role"], "owner");
        let channel = &value["payload"]["communities"][0]["channels"][0];
        assert_eq!(channel["kind"], "text");
        assert_eq!(value["payload"]["user"]["username"], "ada");
        let read = &value["payload"]["read_state"][0];
        assert_eq!(
            sorted_keys(read),
            vec!["channel_id", "last_read_message_id", "updated_at"]
        );
        let voice_state = &value["payload"]["voice_states"][0];
        assert_eq!(sorted_keys(voice_state), vec!["channel_id", "participants"]);
        let participant = &voice_state["participants"][0];
        assert_eq!(
            sorted_keys(participant),
            vec!["identity", "joined_at", "name", "user_id"]
        );

        // Tombstoned messages carry `content: null`.
        let mut deleted = sample_message();
        deleted.content = None;
        let value = serde_json::to_value(ServerEvent::MessageDeleted(MessageDeletedPayload {
            id: deleted.id,
            channel_id: deleted.channel_id,
            deleted_at: DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp"),
        }))
        .expect("serialize");
        assert_eq!(
            sorted_keys(&value["payload"]),
            vec!["channel_id", "deleted_at", "id"]
        );

        let message_value =
            serde_json::to_value(SampleDeleted { message: deleted }).expect("serialize");
        assert!(message_value["message"]["content"].is_null());
        assert_eq!(
            sorted_keys(&message_value["message"]),
            vec![
                "author",
                "author_id",
                "channel_id",
                "content",
                "created_at",
                "deleted_at",
                "edited_at",
                "id"
            ]
        );

        // Client typing.start payload.
        let payload: TypingStartPayload =
            serde_json::from_value(json!({ "channel_id": Uuid::from_u128(2) })).expect("valid");
        assert_eq!(payload.channel_id, Uuid::from_u128(2));

        // DM event payload shapes and command parsing.
        let value = serde_json::to_value(ServerEvent::DmMessageCreated(DmMessageCreatedPayload {
            message: sample_dm_message(),
        }))
        .expect("serialize");
        assert_eq!(sorted_keys(&value["payload"]), vec!["message"]);
        let message = &value["payload"]["message"];
        assert_eq!(
            sorted_keys(message),
            vec![
                "author",
                "author_id",
                "content",
                "conversation_id",
                "created_at",
                "deleted_at",
                "edited_at",
                "id"
            ]
        );
        assert_eq!(message["author_id"], sample_user().id.to_string());
        let value = serde_json::to_value(ServerEvent::DmMessageDeleted(DmMessageDeletedPayload {
            id: Uuid::from_u128(6),
            conversation_id: Uuid::from_u128(7),
            deleted_at: DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp"),
        }))
        .expect("serialize");
        assert_eq!(
            value["payload"],
            json!({
                "id": Uuid::from_u128(6),
                "conversation_id": Uuid::from_u128(7),
                "deleted_at": DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp")
            })
        );
        let value = serde_json::to_value(ServerEvent::DmTypingStarted(DmTypingStartedPayload {
            conversation_id: Uuid::from_u128(7),
            user_id: Uuid::from_u128(1),
        }))
        .expect("serialize");
        assert_eq!(
            value["payload"],
            json!({
                "conversation_id": Uuid::from_u128(7),
                "user_id": Uuid::from_u128(1)
            })
        );
        let payload: DmTypingStartPayload =
            serde_json::from_value(json!({ "conversation_id": Uuid::from_u128(7) }))
                .expect("valid dm typing command");
        assert_eq!(payload.conversation_id, Uuid::from_u128(7));

        // Call event payload shapes and lowercase ended reasons.
        let value = serde_json::to_value(ServerEvent::CallRing(CallRingPayload {
            call_id: Uuid::from_u128(5),
            caller_id: Uuid::from_u128(1),
            callee_id: Uuid::from_u128(2),
            video: false,
        }))
        .expect("serialize");
        assert_eq!(
            value["payload"],
            json!({
                "call_id": Uuid::from_u128(5),
                "caller_id": Uuid::from_u128(1),
                "callee_id": Uuid::from_u128(2),
                "video": false
            })
        );
        for (reason, expected) in [
            (CallEndReason::Declined, "declined"),
            (CallEndReason::Cancelled, "cancelled"),
            (CallEndReason::Timeout, "timeout"),
            (CallEndReason::Ended, "ended"),
        ] {
            let value = serde_json::to_value(ServerEvent::CallEnded(CallEndedPayload {
                call_id: Uuid::from_u128(5),
                reason,
            }))
            .expect("serialize");
            assert_eq!(value["payload"]["reason"], expected);
        }

        // Friendship event payload shape.
        let value =
            serde_json::to_value(ServerEvent::FriendshipCreated(FriendshipCreatedPayload {
                friendship: sample_friendship(),
            }))
            .expect("serialize");
        let friendship = &value["payload"]["friendship"];
        assert_eq!(friendship["status"], "accepted");
        assert_eq!(
            sorted_keys(friendship),
            vec![
                "created_at",
                "id",
                "requested_by",
                "status",
                "updated_at",
                "user_a",
                "user_b"
            ]
        );
    }

    #[derive(Serialize)]
    struct SampleDeleted {
        message: Message,
    }
}
