//! LiveKit room naming and access-token minting.
//!
//! Client join tokens are HS256 JWTs signed with the LiveKit API secret:
//! `iss` = API key, `sub` = user UUID identity, `name` = display name, plus
//! `video` grants scoped to room `ch:<channel_id>` with microphone and
//! screen-share publishing.

use std::collections::HashSet;
use std::time::Duration;

use chrono::{DateTime, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::VoiceError;

/// Prefix for community voice-channel LiveKit room names.
pub const VOICE_ROOM_PREFIX: &str = "ch:";
/// Prefix for 1:1 call LiveKit room names.
pub const CALL_ROOM_PREFIX: &str = "call:";

/// Build the LiveKit room name for a community voice channel: `ch:<channel_id>`.
pub fn room_name(channel_id: Uuid) -> String {
    format!("{VOICE_ROOM_PREFIX}{channel_id}")
}

/// Build the LiveKit room name for a 1:1 call: `call:<call_id>`.
pub fn call_room_name(call_id: Uuid) -> String {
    format!("{CALL_ROOM_PREFIX}{call_id}")
}

/// Parse a LiveKit room name of the form `ch:<uuid>` into a channel id.
/// Returns `None` for any other room (e.g. `call:...`) or malformed names.
pub fn parse_channel_room(room: &str) -> Option<Uuid> {
    let rest = room.strip_prefix(VOICE_ROOM_PREFIX)?;
    if rest.is_empty() {
        return None;
    }
    Uuid::parse_str(rest).ok()
}

/// `video` grants embedded in a LiveKit access token (camelCase per LiveKit).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VoiceVideoGrants {
    pub room_join: bool,
    pub room: String,
    pub can_publish: bool,
    pub can_subscribe: bool,
    pub can_publish_data: bool,
    pub can_publish_sources: Vec<String>,
}

/// Claims of a Vimto-minted LiveKit join token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceTokenClaims {
    pub iss: String,
    pub sub: String,
    pub name: String,
    pub iat: i64,
    pub nbf: i64,
    pub exp: i64,
    pub jti: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<String>,
    pub video: VoiceVideoGrants,
}

/// Result of minting a voice join token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MintedVoiceToken {
    /// Signed HS256 JWT.
    pub token: String,
    /// LiveKit room name (`ch:<channel_id>`).
    pub room_name: String,
    /// Token expiry timestamp (UTC), equal to `exp`.
    pub expires_at: DateTime<Utc>,
    /// Token lifetime in seconds.
    pub expires_in: u64,
}

/// Mint a LiveKit join token for a community voice channel.
///
/// `now` is injectable for deterministic expiry tests. Every call receives a
/// fresh `jti`, so repeated joins always yield distinct token strings.
#[allow(clippy::too_many_arguments)]
fn mint_token_for_room(
    api_key: &str,
    api_secret: &str,
    user_id: Uuid,
    display_name: &str,
    room: String,
    metadata: String,
    publish_sources: Vec<String>,
    ttl: Duration,
    now: DateTime<Utc>,
) -> Result<MintedVoiceToken, VoiceError> {
    if api_key.trim().is_empty() || api_secret.is_empty() {
        return Err(VoiceError::Internal(
            "LiveKit API credentials are not configured".to_owned(),
        ));
    }
    let identity = user_id.to_string();
    if identity.is_empty() {
        return Err(VoiceError::InvalidInput(
            "Voice identity must not be empty".to_owned(),
        ));
    }

    let ttl_secs = i64::try_from(ttl.as_secs())
        .map_err(|_| VoiceError::Internal("voice token TTL is out of range".to_owned()))?;
    let iat = now.timestamp();
    let exp = iat
        .checked_add(ttl_secs)
        .ok_or_else(|| VoiceError::Internal("voice token expiry overflow".to_owned()))?;
    let delta = chrono::Duration::try_seconds(ttl_secs)
        .ok_or_else(|| VoiceError::Internal("voice token TTL is out of range".to_owned()))?;
    let expires_at = now
        .checked_add_signed(delta)
        .ok_or_else(|| VoiceError::Internal("voice token expiry overflow".to_owned()))?;

    let claims = VoiceTokenClaims {
        iss: api_key.to_owned(),
        sub: identity,
        name: display_name.to_owned(),
        iat,
        nbf: iat,
        exp,
        jti: Uuid::new_v4().to_string(),
        metadata: Some(metadata),
        video: VoiceVideoGrants {
            room_join: true,
            room: room.clone(),
            can_publish: true,
            can_subscribe: true,
            can_publish_data: true,
            can_publish_sources: publish_sources,
        },
    };

    let token = encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(api_secret.as_bytes()),
    )
    .map_err(|error| VoiceError::Internal(format!("voice token signing failed: {error}")))?;

    Ok(MintedVoiceToken {
        token,
        room_name: room,
        expires_at,
        expires_in: ttl.as_secs(),
    })
}

#[allow(clippy::too_many_arguments)]
pub fn mint_voice_token(
    api_key: &str,
    api_secret: &str,
    user_id: Uuid,
    display_name: &str,
    channel_id: Uuid,
    ttl: Duration,
    now: DateTime<Utc>,
) -> Result<MintedVoiceToken, VoiceError> {
    mint_token_for_room(
        api_key,
        api_secret,
        user_id,
        display_name,
        room_name(channel_id),
        format!(r#"{{"user_id":"{user_id}"}}"#),
        vec!["microphone".to_owned(), "screen_share".to_owned()],
        ttl,
        now,
    )
}

/// Mint a LiveKit join token for a 1:1 call room `call:<call_id>`.
///
/// Audio-only calls grant `microphone` and `screen_share` publishing; video
/// calls grant `microphone`, `camera`, and `screen_share`. The grant list is
/// fixed by the call's `video` flag at mint time.
#[allow(clippy::too_many_arguments)]
pub fn mint_call_token(
    api_key: &str,
    api_secret: &str,
    user_id: Uuid,
    display_name: &str,
    call_id: Uuid,
    video: bool,
    ttl: Duration,
    now: DateTime<Utc>,
) -> Result<MintedVoiceToken, VoiceError> {
    let publish_sources = if video {
        vec![
            "microphone".to_owned(),
            "camera".to_owned(),
            "screen_share".to_owned(),
        ]
    } else {
        vec!["microphone".to_owned(), "screen_share".to_owned()]
    };
    mint_token_for_room(
        api_key,
        api_secret,
        user_id,
        display_name,
        call_room_name(call_id),
        format!(r#"{{"call_id":"{call_id}"}}"#),
        publish_sources,
        ttl,
        now,
    )
}

/// Decode and signature-check a Vimto-minted voice token (helper for tests
/// and tooling; LiveKit validates the token at connect time).
pub fn decode_voice_token(token: &str, api_secret: &str) -> Result<VoiceTokenClaims, VoiceError> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = false;
    validation.validate_nbf = false;
    validation.required_spec_claims = HashSet::new();
    validation.leeway = 0;
    let data = decode::<VoiceTokenClaims>(
        token,
        &DecodingKey::from_secret(api_secret.as_bytes()),
        &validation,
    )
    .map_err(|_| VoiceError::Internal("invalid voice token".to_owned()))?;
    Ok(data.claims)
}

#[cfg(test)]
mod tests {
    use jsonwebtoken::{Algorithm, DecodingKey, Header, Validation, decode, encode};

    use super::*;

    const API_KEY: &str = "devkey";
    const API_SECRET: &str = "vimto_dev_livekit_secret_0123456789abcdef";

    #[test]
    fn room_names_roundtrip_and_reject_other_rooms() {
        let channel_id = Uuid::parse_str("0190f0f0-0000-7000-8000-0000000000aa").unwrap();
        let room = room_name(channel_id);
        assert_eq!(room, format!("ch:{channel_id}"));
        assert_eq!(parse_channel_room(&room), Some(channel_id));

        for bad in [
            "",
            "ch:",
            "ch:not-a-uuid",
            "call:0190f0f0-0000-7000-8000-0000000000aa",
            "0190f0f0-0000-7000-8000-0000000000aa",
            "ch:0190f0f0-0000-7000-8000-0000000000aa-extra",
        ] {
            assert_eq!(
                parse_channel_room(bad),
                None,
                "room {bad:?} must be rejected"
            );
        }
    }

    #[test]
    fn minted_token_has_expected_claims_grants_and_expiry() {
        let user_id = Uuid::now_v7();
        let channel_id = Uuid::now_v7();
        let now = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        let minted = mint_voice_token(
            API_KEY,
            API_SECRET,
            user_id,
            "Ada Lovelace",
            channel_id,
            Duration::from_secs(600),
            now,
        )
        .expect("mint");

        assert_eq!(minted.room_name, format!("ch:{channel_id}"));
        assert_eq!(minted.expires_in, 600);
        assert_eq!(minted.expires_at, now + chrono::Duration::seconds(600));

        // Verify with raw jsonwebtoken: HS256, correct secret, expected claims.
        let header = jsonwebtoken::decode_header(&minted.token).expect("header");
        assert_eq!(header.alg, Algorithm::HS256);
        let mut validation = Validation::new(Algorithm::HS256);
        validation.validate_exp = false;
        let decoded = decode::<VoiceTokenClaims>(
            &minted.token,
            &DecodingKey::from_secret(API_SECRET.as_bytes()),
            &validation,
        )
        .expect("token verifies with API secret and contains all required claims");
        let claims = decoded.claims;
        assert_eq!(claims.iss, API_KEY);
        assert_eq!(claims.sub, user_id.to_string());
        assert_eq!(claims.name, "Ada Lovelace");
        assert_eq!(claims.iat, now.timestamp());
        assert_eq!(claims.nbf, now.timestamp());
        assert_eq!(claims.exp, now.timestamp() + 600);
        assert_eq!(claims.exp - claims.iat, 600);
        assert!(!claims.jti.is_empty());
        let metadata: serde_json::Value =
            serde_json::from_str(claims.metadata.as_deref().expect("metadata")).expect("json");
        assert_eq!(metadata["user_id"], user_id.to_string());

        let video = &claims.video;
        assert!(video.room_join);
        assert_eq!(video.room, format!("ch:{channel_id}"));
        assert!(video.can_publish);
        assert!(video.can_subscribe);
        assert!(video.can_publish_data);
        assert_eq!(
            video.can_publish_sources,
            vec!["microphone".to_owned(), "screen_share".to_owned()]
        );
        assert!(
            video
                .can_publish_sources
                .iter()
                .any(|s| s == "screen_share")
        );
        assert!(!video.can_publish_sources.iter().any(|s| s == "camera"));

        // Wire-level JSON uses LiveKit's camelCase grant names.
        let value = serde_json::to_value(&claims).expect("serialize claims");
        assert_eq!(value["video"]["roomJoin"], true);
        assert_eq!(value["video"]["canPublish"], true);
        assert_eq!(value["video"]["canSubscribe"], true);
        assert_eq!(value["video"]["canPublishData"], true);
        assert_eq!(
            value["video"]["canPublishSources"],
            serde_json::json!(["microphone", "screen_share"])
        );
        assert!(value["video"].get("canPublishCamera").is_none());
        assert!(value["video"].get("roomAdmin").is_none());
        assert!(value["video"].get("roomRecord").is_none());
        assert!(value["video"].get("roomCreate").is_none());
    }

    #[test]
    fn wrong_secret_and_tampering_are_rejected() {
        let user_id = Uuid::now_v7();
        let channel_id = Uuid::now_v7();
        let now = Utc::now();
        let minted = mint_voice_token(
            API_KEY,
            API_SECRET,
            user_id,
            "Ada",
            channel_id,
            Duration::from_secs(600),
            now,
        )
        .expect("mint");

        assert!(decode_voice_token(&minted.token, API_SECRET).is_ok());
        assert!(matches!(
            decode_voice_token(&minted.token, "another-secret-that-is-at-least-32-bytes"),
            Err(VoiceError::Internal(_))
        ));
        // Raw jsonwebtoken decoding with the wrong key fails.
        let decoded = decode::<VoiceTokenClaims>(
            &minted.token,
            &DecodingKey::from_secret(b"wrong-secret-wrong-secret-wrong"),
            &Validation::new(Algorithm::HS256),
        );
        assert!(decoded.is_err());

        // A token signed with a different algorithm is not accepted as HS256.
        let claims = decode_voice_token(&minted.token, API_SECRET).expect("claims");
        let hs384 = encode(
            &Header::new(Algorithm::HS384),
            &claims,
            &EncodingKey::from_secret(API_SECRET.as_bytes()),
        )
        .expect("encode");
        assert!(decode_voice_token(&hs384, API_SECRET).is_err());
    }

    #[test]
    fn repeated_mints_produce_fresh_tokens() {
        let user_id = Uuid::now_v7();
        let channel_id = Uuid::now_v7();
        let now = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        let first = mint_voice_token(
            API_KEY,
            API_SECRET,
            user_id,
            "Ada",
            channel_id,
            Duration::from_secs(600),
            now,
        )
        .expect("mint");
        let second = mint_voice_token(
            API_KEY,
            API_SECRET,
            user_id,
            "Ada",
            channel_id,
            Duration::from_secs(600),
            now,
        )
        .expect("mint");
        assert_ne!(
            first.token, second.token,
            "each join must mint a fresh token"
        );
        let first_claims = decode_voice_token(&first.token, API_SECRET).expect("decode");
        let second_claims = decode_voice_token(&second.token, API_SECRET).expect("decode");
        assert_ne!(first_claims.jti, second_claims.jti);
    }

    #[test]
    fn call_tokens_scope_room_metadata_and_publish_sources() {
        let user_id = Uuid::now_v7();
        let call_id = Uuid::now_v7();
        let now = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        assert_eq!(call_room_name(call_id), format!("call:{call_id}"));

        let audio = mint_call_token(
            API_KEY,
            API_SECRET,
            user_id,
            "Ada",
            call_id,
            false,
            Duration::from_secs(600),
            now,
        )
        .expect("mint audio call token");
        assert_eq!(audio.room_name, format!("call:{call_id}"));
        assert_eq!(audio.expires_in, 600);
        assert_eq!(audio.expires_at, now + chrono::Duration::seconds(600));
        let claims = decode_voice_token(&audio.token, API_SECRET).expect("decode audio");
        assert_eq!(claims.iss, API_KEY);
        assert_eq!(claims.sub, user_id.to_string());
        assert_eq!(claims.name, "Ada");
        assert_eq!(claims.exp - claims.iat, 600);
        assert_eq!(claims.video.room, format!("call:{call_id}"));
        assert!(claims.video.room_join);
        assert!(claims.video.can_publish);
        assert!(claims.video.can_subscribe);
        assert!(claims.video.can_publish_data);
        assert_eq!(
            claims.video.can_publish_sources,
            vec!["microphone", "screen_share"]
        );
        assert!(
            claims
                .video
                .can_publish_sources
                .iter()
                .any(|s| s == "screen_share")
        );
        assert!(
            !claims
                .video
                .can_publish_sources
                .iter()
                .any(|s| s == "camera")
        );
        let audio_wire = serde_json::to_value(&claims).expect("serialize audio call claims");
        assert!(audio_wire["video"].get("roomAdmin").is_none());
        assert!(audio_wire["video"].get("roomRecord").is_none());
        let metadata: serde_json::Value =
            serde_json::from_str(claims.metadata.as_deref().expect("metadata")).expect("json");
        assert_eq!(
            metadata,
            serde_json::json!({ "call_id": call_id.to_string() })
        );

        let video = mint_call_token(
            API_KEY,
            API_SECRET,
            user_id,
            "Ada",
            call_id,
            true,
            Duration::from_secs(30),
            now,
        )
        .expect("mint video call token");
        assert_eq!(video.expires_in, 30);
        let claims = decode_voice_token(&video.token, API_SECRET).expect("decode video");
        assert_eq!(claims.video.room, format!("call:{call_id}"));
        assert_eq!(
            claims.video.can_publish_sources,
            vec!["microphone", "camera", "screen_share"]
        );
        assert!(
            claims
                .video
                .can_publish_sources
                .iter()
                .any(|s| s == "screen_share")
        );
        assert!(claims.video.can_publish_data);
        assert_eq!(claims.exp - claims.iat, 30);
        let wire = serde_json::to_value(&claims).expect("serialize call claims");
        assert!(wire["video"].get("roomAdmin").is_none());
        assert!(wire["video"].get("roomRecord").is_none());
    }

    #[test]
    fn empty_credentials_are_rejected() {
        let user_id = Uuid::now_v7();
        let channel_id = Uuid::now_v7();
        let now = Utc::now();
        for (key, secret) in [("", API_SECRET), (API_KEY, ""), ("   ", API_SECRET)] {
            assert!(matches!(
                mint_voice_token(
                    key,
                    secret,
                    user_id,
                    "Ada",
                    channel_id,
                    Duration::from_secs(600),
                    now
                ),
                Err(VoiceError::Internal(_))
            ));
        }
    }
}
