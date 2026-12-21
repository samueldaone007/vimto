//! Voice and LiveKit token wire types.

use std::fmt;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A participant currently in a voice channel, derived from LiveKit webhooks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceParticipant {
    /// LiveKit participant identity. For Vimto-minted tokens this is the
    /// user's UUID string.
    pub identity: String,
    /// User id parsed from `identity` when it is a valid UUID.
    pub user_id: Option<Uuid>,
    /// Display name reported by LiveKit (if any).
    pub name: Option<String>,
    /// When the participant joined, as reported by LiveKit or server time
    /// when absent.
    pub joined_at: DateTime<Utc>,
}

/// Voice room state for one channel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceState {
    pub channel_id: Uuid,
    /// Ordered `joined_at ASC, identity ASC`.
    pub participants: Vec<VoiceParticipant>,
}

/// Request body for `POST /v1/channels/{id}/voice/join` (empty; no body).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceJoinRequest {}

/// Response body for `POST /v1/channels/{id}/voice/join`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceJoinResponse {
    /// Public LiveKit URL the client should connect to.
    pub url: String,
    /// Short-lived LiveKit access token. Never log or persist in plaintext.
    pub token: String,
    /// LiveKit room name (`ch:<channel_id>`).
    pub room_name: String,
    /// Token expiry timestamp (UTC).
    pub expires_at: DateTime<Utc>,
    /// Token lifetime in seconds.
    pub expires_in: u64,
}

impl fmt::Debug for VoiceJoinResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VoiceJoinResponse")
            .field("url", &self.url)
            .field("token", &"[redacted]")
            .field("room_name", &self.room_name)
            .field("expires_at", &self.expires_at)
            .field("expires_in", &self.expires_in)
            .finish()
    }
}

/// Response body for `GET /v1/channels/{id}/voice/participants`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceParticipantsResponse {
    pub participants: Vec<VoiceParticipant>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voice_join_response_debug_redacts_token() {
        let response = VoiceJoinResponse {
            url: "ws://127.0.0.1:7880".to_owned(),
            token: "secret-livekit-token".to_owned(),
            room_name: "ch:test".to_owned(),
            expires_at: DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp"),
            expires_in: 600,
        };
        let debug = format!("{response:?}");
        assert!(!debug.contains("secret-livekit-token"));
        assert!(debug.contains("[redacted]"));
        assert!(debug.contains("ws://127.0.0.1:7880"));
        assert!(debug.contains("ch:test"));
    }
}
