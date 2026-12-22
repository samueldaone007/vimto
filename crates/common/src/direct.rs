//! 1:1 direct message wire types.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::user::PublicUser;

/// A direct message (live or tombstoned; tombstone = `content: null` +
/// `deleted_at` set).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectMessage {
    pub id: Uuid,
    pub conversation_id: Uuid,
    pub author_id: Uuid,
    pub author: PublicUser,
    pub content: Option<String>,
    pub created_at: DateTime<Utc>,
    pub edited_at: Option<DateTime<Utc>>,
    pub deleted_at: Option<DateTime<Utc>>,
}

/// A 1:1 conversation as seen by the caller.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectConversation {
    pub id: Uuid,
    pub peer: PublicUser,
    pub created_at: DateTime<Utc>,
    pub last_message_at: Option<DateTime<Utc>>,
    pub last_message: Option<DirectMessage>,
    pub last_read_message_id: Option<Uuid>,
    pub unread_count: u32,
}

/// Per-user direct conversation read marker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectRead {
    pub conversation_id: Uuid,
    pub last_read_message_id: Uuid,
    pub updated_at: DateTime<Utc>,
}

/// Request body for `POST /v1/dms`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenDirectConversationRequest {
    pub user_id: Uuid,
}

/// Request body for `POST /v1/dms/{id}/messages`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SendDirectMessageRequest {
    pub content: String,
}

/// Request body for `PATCH /v1/dms/messages/{id}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditDirectMessageRequest {
    pub content: String,
}

/// Request body for `POST /v1/dms/{id}/read`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkDirectReadRequest {
    pub last_read_message_id: Uuid,
}

/// Response wrapper for a conversation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectConversationResponse {
    pub conversation: DirectConversation,
}

/// Response wrapper for the caller's conversations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectConversationListResponse {
    pub conversations: Vec<DirectConversation>,
}

/// Response wrapper for a direct message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectMessageResponse {
    pub message: DirectMessage,
}

/// Response wrapper for DM history newest-first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectMessageListResponse {
    pub messages: Vec<DirectMessage>,
    pub next_before: Option<Uuid>,
}

/// Response wrapper for a direct read marker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectReadResponse {
    pub read: DirectRead,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn sample_user() -> PublicUser {
        PublicUser {
            id: Uuid::from_u128(1),
            username: "ada".to_owned(),
            display_name: "Ada".to_owned(),
            avatar_url: None,
            bio: None,
            created_at: DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp"),
        }
    }

    fn sorted_keys(value: &serde_json::Value) -> Vec<String> {
        let mut keys: Vec<String> = value.as_object().expect("object").keys().cloned().collect();
        keys.sort();
        keys
    }

    #[test]
    fn direct_dto_wire_shapes_are_snake_case_and_exact() {
        let now = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        let message = DirectMessage {
            id: Uuid::from_u128(2),
            conversation_id: Uuid::from_u128(3),
            author_id: sample_user().id,
            author: sample_user(),
            content: Some("hello".to_owned()),
            created_at: now,
            edited_at: None,
            deleted_at: None,
        };
        let message_value = serde_json::to_value(&message).expect("serialize message");
        assert_eq!(
            sorted_keys(&message_value),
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
        let conversation = DirectConversation {
            id: Uuid::from_u128(3),
            peer: sample_user(),
            created_at: now,
            last_message_at: Some(now),
            last_message: Some(message),
            last_read_message_id: Some(Uuid::from_u128(2)),
            unread_count: 1,
        };
        let value = serde_json::to_value(DirectConversationResponse { conversation })
            .expect("serialize conversation response");
        assert_eq!(sorted_keys(&value), vec!["conversation"]);
        assert_eq!(
            sorted_keys(&value["conversation"]),
            vec![
                "created_at",
                "id",
                "last_message",
                "last_message_at",
                "last_read_message_id",
                "peer",
                "unread_count"
            ]
        );
        assert_eq!(
            value["conversation"]["last_message"]["content"],
            json!("hello")
        );
        let read = DirectRead {
            conversation_id: Uuid::from_u128(3),
            last_read_message_id: Uuid::from_u128(2),
            updated_at: now,
        };
        let value = serde_json::to_value(DirectReadResponse { read }).expect("serialize read");
        assert_eq!(sorted_keys(&value), vec!["read"]);
        assert_eq!(
            sorted_keys(&value["read"]),
            vec!["conversation_id", "last_read_message_id", "updated_at"]
        );
        let list = DirectMessageListResponse {
            messages: vec![],
            next_before: Some(Uuid::from_u128(2)),
        };
        let value = serde_json::to_value(&list).expect("serialize list");
        assert_eq!(sorted_keys(&value), vec!["messages", "next_before"]);
        let empty = DirectConversationListResponse {
            conversations: vec![],
        };
        assert_eq!(
            serde_json::to_value(&empty).unwrap(),
            json!({ "conversations": [] })
        );
        let request: OpenDirectConversationRequest =
            serde_json::from_value(json!({ "user_id": Uuid::from_u128(1) })).expect("request");
        assert_eq!(request.user_id, Uuid::from_u128(1));
    }
}
