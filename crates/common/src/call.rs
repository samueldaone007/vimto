//! 1:1 call wire types.

use std::fmt;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Lifecycle state of an active 1:1 call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CallState {
    /// Ringing; the callee has not answered yet.
    Ringing,
    /// Callee accepted; media may flow until either participant ends it.
    Accepted,
}

/// Reason carried by `call.ended`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CallEndReason {
    /// Callee declined the ringing call.
    Declined,
    /// Caller cancelled the ringing call.
    Cancelled,
    /// Ring timeout elapsed before the callee answered.
    Timeout,
    /// An accepted call was ended by either participant.
    Ended,
}

/// A 1:1 call as returned by call endpoints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Call {
    pub id: Uuid,
    pub caller_id: Uuid,
    pub callee_id: Uuid,
    pub video: bool,
    pub state: CallState,
    pub created_at: DateTime<Utc>,
    pub accepted_at: Option<DateTime<Utc>>,
}

/// LiveKit media connection details for one call participant.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallMedia {
    /// Public LiveKit URL.
    pub url: String,
    /// Short-lived LiveKit access token. Never log or persist in plaintext.
    pub token: String,
    /// LiveKit room name (`call:<call_id>`).
    pub room_name: String,
    /// Token expiry timestamp (UTC).
    pub expires_at: DateTime<Utc>,
    /// Token lifetime in seconds.
    pub expires_in: u64,
}

impl fmt::Debug for CallMedia {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CallMedia")
            .field("url", &self.url)
            .field("token", &"[redacted]")
            .field("room_name", &self.room_name)
            .field("expires_at", &self.expires_at)
            .field("expires_in", &self.expires_in)
            .finish()
    }
}

/// Request body for `POST /v1/calls`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartCallRequest {
    /// User to call.
    pub callee_id: Uuid,
    /// Whether the call includes video (`true`) or audio only (`false`).
    pub video: bool,
}

/// Response body for `POST /v1/calls` and `POST /v1/calls/{id}/accept`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallResponse {
    pub call: Call,
    pub media: CallMedia,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn call_media_debug_redacts_token() {
        let media = CallMedia {
            url: "ws://127.0.0.1:7880".to_owned(),
            token: "secret-call-token".to_owned(),
            room_name: "call:abc".to_owned(),
            expires_at: DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp"),
            expires_in: 600,
        };
        let debug = format!("{media:?}");
        assert!(!debug.contains("secret-call-token"));
        assert!(debug.contains("[redacted]"));
        assert!(debug.contains("ws://127.0.0.1:7880"));
        assert!(debug.contains("call:abc"));
    }

    #[test]
    fn call_states_and_reasons_serialize_lowercase() {
        let states = [
            (CallState::Ringing, "\"ringing\""),
            (CallState::Accepted, "\"accepted\""),
        ];
        for (state, expected) in states {
            assert_eq!(serde_json::to_string(&state).expect("serialize"), expected);
        }
        let reasons = [
            (CallEndReason::Declined, "\"declined\""),
            (CallEndReason::Cancelled, "\"cancelled\""),
            (CallEndReason::Timeout, "\"timeout\""),
            (CallEndReason::Ended, "\"ended\""),
        ];
        for (reason, expected) in reasons {
            assert_eq!(serde_json::to_string(&reason).expect("serialize"), expected);
        }
    }
}
