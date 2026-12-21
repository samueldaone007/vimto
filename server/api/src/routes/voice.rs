//! Voice channel routes and the LiveKit webhook receiver.

use axum::{
    Json,
    body::Bytes,
    extract::{Path, State},
    http::HeaderMap,
};
use chrono::Utc;
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;
use vimto_common::{VoiceJoinResponse, VoiceParticipantsResponse};
use vimto_communities::ChannelKind as DomainChannelKind;
use vimto_voice::{
    VoiceError, VoiceWebhookAction, mint_voice_token, parse_webhook_payload, room_name,
    verify_webhook_token,
};

use crate::AppState;
use crate::error::{AppError, AppResult};
use crate::extract::{AuthUser, bearer_token, map_auth_error};
use crate::realtime;
use crate::routes::auth::consume_rate_limit;
use crate::routes::communities::map_error as map_communities_error;

fn parse_uuid(raw: &str, label: &str) -> AppResult<Uuid> {
    Uuid::parse_str(raw).map_err(|_| AppError::BadRequest(format!("Invalid {label} ID")))
}

fn map_voice_error(error: VoiceError) -> AppError {
    match error {
        VoiceError::InvalidInput(message) => AppError::BadRequest(message),
        VoiceError::Internal(message) => AppError::InternalMessage(message),
    }
}

/// Authorize membership and voice-channel kind. Unknown channels and
/// non-members both get `404` (hiding existence); members of a text channel
/// get `400 BAD_REQUEST`.
async fn authorize_voice_channel(
    state: &AppState,
    user_id: Uuid,
    channel_id: Uuid,
) -> AppResult<Uuid> {
    let Some(channel) = state
        .communities
        .get_channel(channel_id)
        .await
        .map_err(map_communities_error)?
    else {
        return Err(AppError::NotFound("Channel not found".to_owned()));
    };
    let Some(_role) = state
        .communities
        .member_role(channel.community_id, user_id)
        .await
        .map_err(map_communities_error)?
    else {
        return Err(AppError::NotFound("Channel not found".to_owned()));
    };
    if channel.kind != DomainChannelKind::Voice {
        return Err(AppError::BadRequest(
            "Channel is not a voice channel".to_owned(),
        ));
    }
    Ok(channel.community_id)
}

/// Look up a channel for webhook processing. Returns `Ok(None)` for unknown,
/// deleted, or non-voice channels (ignored with a 200 ack). Database errors are
/// logged and treated as ignored.
async fn lookup_voice_channel(state: &AppState, channel_id: Uuid) -> Option<Uuid> {
    match state.communities.get_channel(channel_id).await {
        Ok(Some(channel)) if channel.kind == DomainChannelKind::Voice => Some(channel.community_id),
        Ok(_) => None,
        Err(error) => {
            tracing::warn!(%error, %channel_id, "failed to load channel for voice webhook");
            None
        }
    }
}

/// `POST /v1/channels/{id}/voice/join` — mint a short-lived LiveKit join
/// token (Bearer auth; rate-limited `voice_join:user` = 30 per 5 minutes per
/// user). No LiveKit call is made; every request mints a fresh token.
pub async fn join_voice_channel(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
) -> AppResult<Json<VoiceJoinResponse>> {
    let channel_id = parse_uuid(&raw_id, "channel")?;
    consume_rate_limit(
        &state,
        &format!("voice_join:user:{}", auth.id),
        state.rate_limits.voice_join_per_user,
    )?;
    authorize_voice_channel(&state, auth.id, channel_id).await?;
    let profile = state.auth.get_user(auth.id).await.map_err(map_auth_error)?;
    let minted = mint_voice_token(
        &state.livekit_api_key,
        &state.livekit_api_secret,
        auth.id,
        &profile.display_name,
        channel_id,
        state.voice_token_ttl,
        Utc::now(),
    )
    .map_err(map_voice_error)?;
    Ok(Json(VoiceJoinResponse {
        url: state.livekit_url.clone(),
        token: minted.token,
        room_name: minted.room_name,
        expires_at: minted.expires_at,
        expires_in: minted.expires_in,
    }))
}

/// `GET /v1/channels/{id}/voice/participants` — current in-memory voice
/// participants for a voice channel (Bearer auth; member only).
pub async fn list_voice_participants(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
) -> AppResult<Json<VoiceParticipantsResponse>> {
    let channel_id = parse_uuid(&raw_id, "channel")?;
    authorize_voice_channel(&state, auth.id, channel_id).await?;
    let participants = state.voice_state.participants(channel_id);
    Ok(Json(VoiceParticipantsResponse { participants }))
}

/// Acknowledgement returned for every verified, parseable webhook event.
#[derive(Debug, Serialize)]
pub struct LivekitWebhookAck {
    /// Always `true` for accepted events.
    pub received: bool,
}

fn webhook_unauthorized() -> AppError {
    AppError::Unauthorized("Invalid webhook token".to_owned())
}

/// `POST /internal/livekit/webhook` — receive LiveKit webhook events.
///
/// Not under `/v1`, so no user Bearer auth and no `Cache-Control: no-store`
/// middleware. Requires a valid HS256 webhook JWT (`Authorization: Bearer`)
/// signed with `LIVEKIT_API_SECRET`, `iss == LIVEKIT_API_KEY`, and a non-past
/// `exp` when present. Verified, parseable events always receive
/// `200 { "received": true }`, including ignored rooms/events/channels.
pub async fn livekit_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> AppResult<Json<LivekitWebhookAck>> {
    let token = bearer_token(&headers).ok_or_else(webhook_unauthorized)?;
    let now = Utc::now();
    verify_webhook_token(
        token,
        &state.livekit_api_key,
        &state.livekit_api_secret,
        now,
    )
    .map_err(|error| {
        tracing::warn!(%error, "rejected LiveKit webhook token");
        webhook_unauthorized()
    })?;

    let payload: Value = serde_json::from_slice(&body)
        .map_err(|_| AppError::BadRequest("Invalid webhook payload".to_owned()))?;
    let action = parse_webhook_payload(&payload, now);

    match action {
        VoiceWebhookAction::ParticipantJoined {
            channel_id,
            participant,
        } => {
            if let Some(community_id) = lookup_voice_channel(&state, channel_id).await {
                let before = state.voice_state.participants(channel_id);
                let after = state
                    .voice_state
                    .participant_joined(channel_id, participant);
                if after != before {
                    realtime::publish_voice_state_updated(&state, community_id, channel_id, after)
                        .await;
                }
            }
        }
        VoiceWebhookAction::ParticipantLeft {
            channel_id,
            identity,
        } => {
            if let Some(community_id) = lookup_voice_channel(&state, channel_id).await {
                let before = state.voice_state.participants(channel_id);
                let after = state.voice_state.participant_left(channel_id, &identity);
                if after != before {
                    realtime::publish_voice_state_updated(&state, community_id, channel_id, after)
                        .await;
                }
            }
        }
        VoiceWebhookAction::RoomFinished { channel_id } => {
            if let Some(community_id) = lookup_voice_channel(&state, channel_id).await
                && state.voice_state.room_finished(channel_id)
            {
                realtime::publish_voice_state_updated(&state, community_id, channel_id, Vec::new())
                    .await;
            }
        }
        VoiceWebhookAction::Ignored => {}
    }

    Ok(Json(LivekitWebhookAck { received: true }))
}

/// Clear voice state for a deleted channel and ask LiveKit to close its room
/// (best effort; failures are logged and never fail the REST response).
pub(crate) async fn cleanup_deleted_voice_channel(state: &AppState, channel_id: Uuid) {
    state.voice_state.room_finished(channel_id);
    let room = room_name(channel_id);
    if let Err(error) = state.media_admin.delete_room(&room).await {
        tracing::warn!(
            %error,
            %channel_id,
            %room,
            "failed to delete LiveKit room after voice channel deletion"
        );
    }
}
