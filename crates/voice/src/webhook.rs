//! LiveKit webhook JWT verification and tolerant event payload parsing.
//!
//! LiveKit sends `POST` requests with `Content-Type: application/webhook+json`
//! and an `Authorization: Bearer <jwt>` header whose JWT is HS256-signed with
//! the configured API secret and carries `iss` = API key (plus optional `exp`
//! and a `sha256` body hash). We validate the token signature, issuer, and
//! expiry (when present) and parse the JSON body tolerantly, accepting both
//! camelCase and snake_case timestamp/participant fields.

use std::collections::HashSet;

use chrono::{DateTime, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;
use vimto_common::VoiceParticipant;

use crate::error::WebhookAuthError;
use crate::token::parse_channel_room;

/// Claims carried by a LiveKit webhook JWT.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebhookTokenClaims {
    /// LiveKit API key (`iss`).
    pub iss: String,
    /// Optional expiry (Unix seconds).
    #[serde(default)]
    pub exp: Option<i64>,
    /// Optional not-before (Unix seconds).
    #[serde(default)]
    pub nbf: Option<i64>,
    /// Optional SHA-256 body hash claim sent by LiveKit.
    #[serde(default)]
    pub sha256: Option<String>,
}

/// Verify a LiveKit webhook `Authorization` bearer token.
///
/// Checks the HS256 signature with `api_secret`, `iss == api_key`, and `exp`
/// when present (expired when `exp <= now`). A missing `exp` is accepted.
pub fn verify_webhook_token(
    token: &str,
    api_key: &str,
    api_secret: &str,
    now: DateTime<Utc>,
) -> Result<WebhookTokenClaims, WebhookAuthError> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = false;
    validation.validate_nbf = false;
    validation.required_spec_claims = HashSet::new();
    validation.leeway = 0;

    let data = decode::<WebhookTokenClaims>(
        token,
        &DecodingKey::from_secret(api_secret.as_bytes()),
        &validation,
    )
    .map_err(|_| WebhookAuthError::InvalidToken)?;
    let claims = data.claims;
    if claims.iss != api_key {
        return Err(WebhookAuthError::InvalidIssuer);
    }
    if let Some(exp) = claims.exp
        && exp <= now.timestamp()
    {
        return Err(WebhookAuthError::Expired);
    }
    Ok(claims)
}

/// Action derived from a verified LiveKit webhook payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VoiceWebhookAction {
    /// `participant_joined` for a `ch:<uuid>` voice room.
    ParticipantJoined {
        channel_id: Uuid,
        participant: VoiceParticipant,
    },
    /// `participant_left` for a `ch:<uuid>` voice room.
    ParticipantLeft { channel_id: Uuid, identity: String },
    /// `room_finished` for a `ch:<uuid>` voice room (clear channel state).
    RoomFinished { channel_id: Uuid },
    /// Unknown event type, unrelated/malformed room name, or missing required
    /// fields — acknowledged with 200 and ignored.
    Ignored,
}

/// Parse a LiveKit webhook payload (already verified) into an action.
///
/// Relies on `event`, `room.name`, `participant.identity`,
/// `participant.name`, and `participant.joinedAt` (or `joined_at`) fields.
/// Missing `joinedAt` falls back to `now`. Unknown fields and event types are
/// ignored.
pub fn parse_webhook_payload(payload: &Value, now: DateTime<Utc>) -> VoiceWebhookAction {
    let Some(event) = payload.get("event").and_then(Value::as_str) else {
        return VoiceWebhookAction::Ignored;
    };
    let Some(room_name) = payload
        .get("room")
        .and_then(|room| room.get("name"))
        .and_then(Value::as_str)
    else {
        return VoiceWebhookAction::Ignored;
    };
    let Some(channel_id) = parse_channel_room(room_name) else {
        return VoiceWebhookAction::Ignored;
    };

    match event {
        "participant_joined" => {
            let Some(participant) = payload.get("participant") else {
                return VoiceWebhookAction::Ignored;
            };
            let Some(identity) = participant
                .get("identity")
                .and_then(Value::as_str)
                .filter(|identity| !identity.is_empty())
            else {
                return VoiceWebhookAction::Ignored;
            };
            let name = participant
                .get("name")
                .and_then(Value::as_str)
                .filter(|name| !name.is_empty())
                .map(str::to_owned);
            let joined_at = parse_joined_at(participant, now);
            let user_id = Uuid::parse_str(identity).ok();
            VoiceWebhookAction::ParticipantJoined {
                channel_id,
                participant: VoiceParticipant {
                    identity: identity.to_owned(),
                    user_id,
                    name,
                    joined_at,
                },
            }
        }
        "participant_left" => {
            let Some(identity) = payload
                .get("participant")
                .and_then(|participant| participant.get("identity"))
                .and_then(Value::as_str)
                .filter(|identity| !identity.is_empty())
            else {
                return VoiceWebhookAction::Ignored;
            };
            VoiceWebhookAction::ParticipantLeft {
                channel_id,
                identity: identity.to_owned(),
            }
        }
        "room_finished" => VoiceWebhookAction::RoomFinished { channel_id },
        _ => VoiceWebhookAction::Ignored,
    }
}

fn parse_joined_at(participant: &Value, now: DateTime<Utc>) -> DateTime<Utc> {
    let value = participant
        .get("joinedAt")
        .or_else(|| participant.get("joined_at"));
    match value {
        Some(Value::String(raw)) => parse_timestamp_string(raw).unwrap_or(now),
        Some(Value::Number(number)) => {
            parse_timestamp_number(number.as_i64(), number.as_f64()).unwrap_or(now)
        }
        Some(Value::Object(map)) => {
            // Protobuf Timestamp JSON object shape: { "seconds": .., "nanos": .. }
            let seconds = map.get("seconds").and_then(Value::as_i64);
            let nanos = map
                .get("nanos")
                .and_then(Value::as_i64)
                .and_then(|nanos| u32::try_from(nanos).ok())
                .unwrap_or(0);
            seconds
                .and_then(|seconds| DateTime::from_timestamp(seconds, nanos))
                .unwrap_or(now)
        }
        _ => now,
    }
}

fn parse_timestamp_string(raw: &str) -> Option<DateTime<Utc>> {
    if let Ok(parsed) = DateTime::parse_from_rfc3339(raw) {
        return Some(parsed.with_timezone(&Utc));
    }
    raw.trim()
        .parse::<i64>()
        .ok()
        .and_then(parse_timestamp_integer)
}

fn parse_timestamp_integer(value: i64) -> Option<DateTime<Utc>> {
    let magnitude = value.unsigned_abs();
    if magnitude >= 1_000_000_000_000_000_000 {
        // Nanoseconds since the Unix epoch.
        let seconds = value.div_euclid(1_000_000_000);
        let nanos = value.rem_euclid(1_000_000_000) as u32;
        DateTime::from_timestamp(seconds, nanos)
    } else if magnitude >= 1_000_000_000_000 {
        // Milliseconds since the Unix epoch.
        DateTime::from_timestamp_millis(value)
    } else {
        // Seconds since the Unix epoch.
        DateTime::from_timestamp(value, 0)
    }
}

fn parse_timestamp_number(integer: Option<i64>, float: Option<f64>) -> Option<DateTime<Utc>> {
    if let Some(integer) = integer {
        return parse_timestamp_integer(integer);
    }
    let value = float?;
    if value.abs() >= 1_000_000_000_000.0 {
        return DateTime::from_timestamp_millis(value as i64);
    }
    let seconds = value.trunc() as i64;
    let nanos = (value.fract().abs() * 1_000_000_000.0).round() as u32;
    DateTime::from_timestamp(seconds, nanos.min(999_999_999))
}

#[cfg(test)]
mod tests {
    use jsonwebtoken::{EncodingKey, Header, encode};
    use serde_json::json;

    use super::*;

    const API_KEY: &str = "devkey";
    const API_SECRET: &str = "vimto_dev_livekit_secret_0123456789abcdef";

    fn now() -> DateTime<Utc> {
        DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp")
    }

    fn sign(alg: Algorithm, secret: &str, claims: &Value) -> String {
        encode(
            &Header::new(alg),
            claims,
            &EncodingKey::from_secret(secret.as_bytes()),
        )
        .expect("sign test token")
    }

    #[test]
    fn webhook_token_verification_accepts_valid_tokens() {
        let claims = json!({ "iss": API_KEY, "exp": now().timestamp() + 60 });
        let token = sign(Algorithm::HS256, API_SECRET, &claims);
        let verified = verify_webhook_token(&token, API_KEY, API_SECRET, now()).expect("valid");
        assert_eq!(verified.iss, API_KEY);
        assert_eq!(verified.exp, Some(now().timestamp() + 60));

        // `exp` is optional when absent; extra claims (e.g. sha256) are ignored.
        let claims = json!({ "iss": API_KEY, "sha256": "abc", "extra": true });
        let token = sign(Algorithm::HS256, API_SECRET, &claims);
        let verified = verify_webhook_token(&token, API_KEY, API_SECRET, now()).expect("no exp");
        assert_eq!(verified.exp, None);
        assert_eq!(verified.sha256.as_deref(), Some("abc"));
    }

    #[test]
    fn webhook_token_verification_rejects_bad_tokens() {
        let valid = sign(
            Algorithm::HS256,
            API_SECRET,
            &json!({ "iss": API_KEY, "exp": now().timestamp() + 60 }),
        );

        // Bad signature / wrong secret.
        let wrong_secret = sign(
            Algorithm::HS256,
            "some-other-secret-that-is-at-least-32-bytes",
            &json!({ "iss": API_KEY, "exp": now().timestamp() + 60 }),
        );
        assert_eq!(
            verify_webhook_token(&wrong_secret, API_KEY, API_SECRET, now()),
            Err(WebhookAuthError::InvalidToken)
        );
        let mut tampered = valid.clone();
        tampered.push('x');
        assert_eq!(
            verify_webhook_token(&tampered, API_KEY, API_SECRET, now()),
            Err(WebhookAuthError::InvalidToken)
        );

        // Wrong issuer.
        let wrong_issuer = sign(
            Algorithm::HS256,
            API_SECRET,
            &json!({ "iss": "otherkey", "exp": now().timestamp() + 60 }),
        );
        assert_eq!(
            verify_webhook_token(&wrong_issuer, API_KEY, API_SECRET, now()),
            Err(WebhookAuthError::InvalidIssuer)
        );

        // Expired (exp <= now).
        let expired = sign(
            Algorithm::HS256,
            API_SECRET,
            &json!({ "iss": API_KEY, "exp": now().timestamp() - 1 }),
        );
        assert_eq!(
            verify_webhook_token(&expired, API_KEY, API_SECRET, now()),
            Err(WebhookAuthError::Expired)
        );
        let at_expiry = sign(
            Algorithm::HS256,
            API_SECRET,
            &json!({ "iss": API_KEY, "exp": now().timestamp() }),
        );
        assert_eq!(
            verify_webhook_token(&at_expiry, API_KEY, API_SECRET, now()),
            Err(WebhookAuthError::Expired)
        );

        // Wrong algorithm (HS384 signed with the correct secret).
        let hs384 = sign(
            Algorithm::HS384,
            API_SECRET,
            &json!({ "iss": API_KEY, "exp": now().timestamp() + 60 }),
        );
        assert_eq!(
            verify_webhook_token(&hs384, API_KEY, API_SECRET, now()),
            Err(WebhookAuthError::InvalidToken)
        );

        // Malformed / missing / structurally invalid tokens.
        for bad in ["", "not-a-jwt", "a.b.c"] {
            assert_eq!(
                verify_webhook_token(bad, API_KEY, API_SECRET, now()),
                Err(WebhookAuthError::InvalidToken)
            );
        }
        let missing_iss = sign(
            Algorithm::HS256,
            API_SECRET,
            &json!({ "exp": now().timestamp() + 60 }),
        );
        assert_eq!(
            verify_webhook_token(&missing_iss, API_KEY, API_SECRET, now()),
            Err(WebhookAuthError::InvalidToken)
        );
    }

    #[test]
    fn webhook_payload_parses_participant_events_tolerantly() {
        let identity = Uuid::parse_str("0190f0f0-0000-7000-8000-000000000001").unwrap();
        let channel_id = Uuid::parse_str("0190f0f0-0000-7000-8000-0000000000aa").unwrap();
        let room = format!("ch:{channel_id}");

        // camelCase joinedAt as RFC3339 string (protojson shape).
        let payload = json!({
            "event": "participant_joined",
            "room": { "sid": "RM_1", "name": room },
            "participant": {
                "sid": "PA_1",
                "identity": identity.to_string(),
                "name": "Ada",
                "joinedAt": "2027-01-15T08:00:00Z"
            },
            "id": "EV_1",
            "createdAt": 1_800_000_000i64,
            "unknown_field": { "nested": true }
        });
        let expected_joined = DateTime::parse_from_rfc3339("2027-01-15T08:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        assert_eq!(
            parse_webhook_payload(&payload, now()),
            VoiceWebhookAction::ParticipantJoined {
                channel_id,
                participant: VoiceParticipant {
                    identity: identity.to_string(),
                    user_id: Some(identity),
                    name: Some("Ada".to_owned()),
                    joined_at: expected_joined,
                }
            }
        );

        // snake_case joined_at as Unix seconds and as milliseconds.
        let numeric = json!({
            "event": "participant_joined",
            "room": { "name": room },
            "participant": { "identity": "non-uuid-identity", "joined_at": 1_800_000_123i64 }
        });
        assert_eq!(
            parse_webhook_payload(&numeric, now()),
            VoiceWebhookAction::ParticipantJoined {
                channel_id,
                participant: VoiceParticipant {
                    identity: "non-uuid-identity".to_owned(),
                    user_id: None,
                    name: None,
                    joined_at: DateTime::from_timestamp(1_800_000_123, 0).unwrap(),
                }
            }
        );
        let millis = json!({
            "event": "participant_joined",
            "room": { "name": room },
            "participant": { "identity": "x", "joinedAt": 1_800_000_123_000i64 }
        });
        let VoiceWebhookAction::ParticipantJoined { participant, .. } =
            parse_webhook_payload(&millis, now())
        else {
            panic!("expected participant joined");
        };
        assert_eq!(
            participant.joined_at,
            DateTime::from_timestamp(1_800_000_123, 0).unwrap()
        );

        // Protobuf Timestamp object shape and missing joinedAt fallback.
        let object_time = json!({
            "event": "participant_joined",
            "room": { "name": room },
            "participant": { "identity": "x", "name": "", "joinedAt": { "seconds": 1_800_000_050i64, "nanos": 0 } }
        });
        let VoiceWebhookAction::ParticipantJoined { participant, .. } =
            parse_webhook_payload(&object_time, now())
        else {
            panic!("expected participant joined");
        };
        assert_eq!(
            participant.joined_at,
            DateTime::from_timestamp(1_800_000_050, 0).unwrap()
        );
        assert_eq!(participant.name, None, "empty names become None");

        let missing_time = json!({
            "event": "participant_joined",
            "room": { "name": room },
            "participant": { "identity": "x" }
        });
        let VoiceWebhookAction::ParticipantJoined { participant, .. } =
            parse_webhook_payload(&missing_time, now())
        else {
            panic!("expected participant joined");
        };
        assert_eq!(
            participant.joined_at,
            now(),
            "missing joinedAt falls back to now"
        );

        // participant_left and room_finished.
        let left = json!({
            "event": "participant_left",
            "room": { "name": room },
            "participant": { "identity": identity.to_string() }
        });
        assert_eq!(
            parse_webhook_payload(&left, now()),
            VoiceWebhookAction::ParticipantLeft {
                channel_id,
                identity: identity.to_string(),
            }
        );
        let finished = json!({ "event": "room_finished", "room": { "name": room } });
        assert_eq!(
            parse_webhook_payload(&finished, now()),
            VoiceWebhookAction::RoomFinished { channel_id }
        );
    }

    #[test]
    fn webhook_payload_ignores_unknown_events_bad_rooms_and_missing_fields() {
        let channel_id = Uuid::now_v7();
        let room = format!("ch:{channel_id}");

        for payload in [
            // Unknown event type.
            json!({ "event": "track_published", "room": { "name": room }, "participant": { "identity": "u" } }),
            json!({ "event": "room_started", "room": { "name": room } }),
            // Unrelated room / malformed room names.
            json!({ "event": "participant_joined", "room": { "name": format!("call:{channel_id}") }, "participant": { "identity": "u" } }),
            json!({ "event": "participant_joined", "room": { "name": "lobby" }, "participant": { "identity": "u" } }),
            json!({ "event": "participant_joined", "room": { "name": "ch:not-a-uuid" }, "participant": { "identity": "u" } }),
            json!({ "event": "room_finished", "room": { "name": "" } }),
            // Missing required fields.
            json!({ "event": "participant_joined", "room": { "name": room } }),
            json!({ "event": "participant_joined", "room": { "name": room }, "participant": {} }),
            json!({ "event": "participant_joined", "room": { "name": room }, "participant": { "identity": "" } }),
            json!({ "event": "participant_left", "room": { "name": room } }),
            json!({ "event": "participant_left", "room": { "name": room }, "participant": { "identity": "" } }),
            json!({ "event": "room_finished" }),
            json!({ "room": { "name": room }, "participant": { "identity": "u" } }),
            json!({}),
            json!([]),
        ] {
            assert_eq!(
                parse_webhook_payload(&payload, now()),
                VoiceWebhookAction::Ignored,
                "payload should be ignored: {payload}"
            );
        }
    }
}
