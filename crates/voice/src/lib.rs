//! Voice and LiveKit domain for Vimto.
//!
//! Owns LiveKit room naming, access-token minting, webhook verification and
//! payload parsing, the in-memory voice participant state store, and the
//! media-admin abstraction for ending rooms. This crate contains no Axum/HTTP
//! code; `server/api` orchestrates membership checks and realtime events.

pub mod calls;
pub mod error;
pub mod media;
pub mod state;
pub mod token;
pub mod webhook;

pub use calls::CallRegistry;
pub use error::{CallError, VoiceError, WebhookAuthError};
pub use media::{LiveKitMediaAdmin, MediaAdmin, MediaFuture, NoopMediaAdmin, room_service_host};
pub use state::{InMemoryVoiceStateStore, VoiceStateStore};
pub use token::{
    CALL_ROOM_PREFIX, MintedVoiceToken, VOICE_ROOM_PREFIX, VoiceTokenClaims, VoiceVideoGrants,
    call_room_name, decode_voice_token, mint_call_token, mint_voice_token, parse_channel_room,
    room_name,
};
pub use webhook::{
    VoiceWebhookAction, WebhookTokenClaims, parse_webhook_payload, verify_webhook_token,
};
