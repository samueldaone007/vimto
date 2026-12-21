//! Message and channel read-state wire types.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::user::PublicUser;

/// A channel message. `content` is `Some` for live messages and `None`
/// (serialized as `null`) for tombstoned/deleted messages. Tombstoned rows
/// keep their position in history so clients render "message deleted".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    pub id: Uuid,
    pub channel_id: Uuid,
    pub author_id: Uuid,
    /// Author snapshot embedded for ledger rendering.
    pub author: PublicUser,
    /// Message text (`null` when tombstoned).
    pub content: Option<String>,
    pub created_at: DateTime<Utc>,
    pub edited_at: Option<DateTime<Utc>>,
    pub deleted_at: Option<DateTime<Utc>>,
}

/// Request body for `POST /v1/channels/{id}/messages`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SendMessageRequest {
    pub content: String,
}

/// Request body for `PATCH /v1/messages/{id}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditMessageRequest {
    pub content: String,
}

/// Request body for `POST /v1/channels/{id}/read`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkReadRequest {
    pub last_read_message_id: Uuid,
}

/// Per-user read marker for a channel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelRead {
    pub channel_id: Uuid,
    pub last_read_message_id: Uuid,
    pub updated_at: DateTime<Utc>,
}

/// Response wrapper for a single message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageResponse {
    pub message: Message,
}

/// Response wrapper for a message history page (`id DESC`, newest first).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageListResponse {
    pub messages: Vec<Message>,
    /// Cursor for the next (older) page, or `null` when no older messages exist.
    pub next_before: Option<Uuid>,
}

/// Response wrapper for a read-state update.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelReadResponse {
    pub read: ChannelRead,
}
