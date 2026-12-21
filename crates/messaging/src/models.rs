//! Domain models and service inputs for messages and channel read state.

use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Author snapshot embedded in a message record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageAuthor {
    pub id: Uuid,
    pub username: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
    pub bio: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// A channel message row joined with its author.
///
/// `content` is `Some` for live messages and `None` for tombstoned messages
/// (`deleted_at` is set); the stored text is cleared on tombstone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageRecord {
    pub id: Uuid,
    pub channel_id: Uuid,
    pub author_id: Uuid,
    pub author: MessageAuthor,
    pub content: Option<String>,
    pub created_at: DateTime<Utc>,
    pub edited_at: Option<DateTime<Utc>>,
    pub deleted_at: Option<DateTime<Utc>>,
}

/// A page of message history, newest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessagePage {
    pub messages: Vec<MessageRecord>,
    /// Id to pass as `before` for the next (older) page, or `None` if no
    /// older messages exist.
    pub next_before: Option<Uuid>,
}

/// Per-user read marker for a channel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelReadRecord {
    pub channel_id: Uuid,
    pub last_read_message_id: Uuid,
    pub updated_at: DateTime<Utc>,
}

/// Result of a tombstone delete. `newly_deleted` is `true` only for the first
/// delete of a live message (the caller should emit `message.deleted` then).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteOutcome {
    pub message: MessageRecord,
    pub newly_deleted: bool,
}

/// Parsed pagination options for message history.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListOptions {
    /// Return messages strictly older than this id.
    pub before: Option<Uuid>,
    /// Maximum number of messages in the page (`1..=100`).
    pub limit: u32,
}
