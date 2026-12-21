//! 1:1 call signaling routes and ring-timeout handling.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use chrono::Utc;
use uuid::Uuid;
use vimto_common::{CallEndReason, CallMedia, CallResponse, StartCallRequest};
use vimto_voice::{CallError, VoiceError, call_room_name, mint_call_token};

use crate::AppState;
use crate::error::{AppError, AppResult};
use crate::extract::{ApiJson, AuthUser, map_auth_error};
use crate::realtime;
use crate::routes::auth::consume_rate_limit;
use crate::routes::social::map_error as map_social_error;

fn parse_uuid(raw: &str, label: &str) -> AppResult<Uuid> {
    Uuid::parse_str(raw).map_err(|_| AppError::BadRequest(format!("Invalid {label} ID")))
}

fn map_voice_error(error: VoiceError) -> AppError {
    match error {
        VoiceError::InvalidInput(message) => AppError::BadRequest(message),
        VoiceError::Internal(message) => AppError::InternalMessage(message),
    }
}

fn map_call_error(error: CallError) -> AppError {
    match error {
        CallError::NotFound => AppError::NotFound("Call not found".to_owned()),
        CallError::Forbidden(message) => AppError::Forbidden(message),
        CallError::Conflict(message) => AppError::Conflict(message),
        CallError::CallerBusy => AppError::Conflict("You are already in a call".to_owned()),
        CallError::CalleeBusy => AppError::Conflict("User is busy".to_owned()),
    }
}

fn call_media(state: &AppState, minted: vimto_voice::MintedVoiceToken) -> CallMedia {
    CallMedia {
        url: state.livekit_url.clone(),
        token: minted.token,
        room_name: minted.room_name,
        expires_at: minted.expires_at,
        expires_in: minted.expires_in,
    }
}

/// Best-effort LiveKit room cleanup for a finished/declined/cancelled/timed
/// out call. Failures are logged and never fail the REST response.
async fn delete_call_room(state: &AppState, call_id: Uuid) {
    let room = call_room_name(call_id);
    if let Err(error) = state.media_admin.delete_room(&room).await {
        tracing::warn!(
            %error,
            %call_id,
            %room,
            "failed to delete LiveKit call room"
        );
    }
}

/// Ring-timer callback: end the call if it is still ringing and notify both
/// participants with reason `timeout`, then close the LiveKit room.
async fn expire_ringing_call(state: &AppState, call_id: Uuid) {
    if let Some(call) = state.calls.expire_if_ringing(call_id) {
        realtime::publish_call_ended(
            state,
            call.caller_id,
            call.callee_id,
            call.id,
            CallEndReason::Timeout,
        );
        delete_call_room(state, call.id).await;
    }
}

/// `POST /v1/calls` — start a 1:1 call (Bearer; rate-limited
/// `call_create:user` = 30 per 5 minutes per user).
///
/// Preconditions: accepted friendship, no block in either direction, and both
/// users free. Emits `call.ring` to the callee's connections only and starts
/// the ring timeout.
pub async fn start_call(
    State(state): State<AppState>,
    auth: AuthUser,
    ApiJson(request): ApiJson<StartCallRequest>,
) -> AppResult<(StatusCode, Json<CallResponse>)> {
    consume_rate_limit(
        &state,
        &format!("call_create:user:{}", auth.id),
        state.rate_limits.call_create_per_user,
    )?;
    if request.callee_id == auth.id {
        return Err(AppError::BadRequest("Cannot call yourself".to_owned()));
    }
    state
        .auth
        .get_user(request.callee_id)
        .await
        .map_err(map_auth_error)?;
    let are_friends = state
        .social
        .are_friends(auth.id, request.callee_id)
        .await
        .map_err(map_social_error)?;
    let blocked = state
        .social
        .is_blocked_between(auth.id, request.callee_id)
        .await
        .map_err(map_social_error)?;
    if !are_friends || blocked {
        return Err(AppError::Forbidden("You can only call friends".to_owned()));
    }
    let caller_profile = state.auth.get_user(auth.id).await.map_err(map_auth_error)?;
    let call = state
        .calls
        .create(auth.id, request.callee_id, request.video)
        .map_err(map_call_error)?;
    let minted = match mint_call_token(
        &state.livekit_api_key,
        &state.livekit_api_secret,
        auth.id,
        &caller_profile.display_name,
        call.id,
        call.video,
        state.voice_token_ttl,
        Utc::now(),
    ) {
        Ok(minted) => minted,
        Err(error) => {
            let _ = state.calls.cancel(call.id, auth.id);
            return Err(map_voice_error(error));
        }
    };

    realtime::publish_call_ring(&state, call.callee_id, call.id, call.caller_id, call.video);
    crate::push::spawn_call_ring_push_notifications(
        &state,
        call.id,
        call.caller_id,
        call.callee_id,
        caller_profile.display_name.clone(),
        call.video,
    );
    let timeout_state = state.clone();
    let timeout = state.call_ring_timeout;
    let call_id = call.id;
    tokio::spawn(async move {
        tokio::time::sleep(timeout).await;
        expire_ringing_call(&timeout_state, call_id).await;
    });

    let media = call_media(&state, minted);
    Ok((StatusCode::CREATED, Json(CallResponse { call, media })))
}

/// `POST /v1/calls/{id}/accept` — callee accepts a ringing call and receives
/// its LiveKit token. Emits `call.accepted` to both participants.
pub async fn accept_call(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
) -> AppResult<Json<CallResponse>> {
    let call_id = parse_uuid(&raw_id, "call")?;
    let profile = state.auth.get_user(auth.id).await.map_err(map_auth_error)?;
    let call = state
        .calls
        .accept(call_id, auth.id)
        .map_err(map_call_error)?;
    let minted = match mint_call_token(
        &state.livekit_api_key,
        &state.livekit_api_secret,
        auth.id,
        &profile.display_name,
        call.id,
        call.video,
        state.voice_token_ttl,
        Utc::now(),
    ) {
        Ok(minted) => minted,
        Err(error) => {
            let _ = state.calls.end(call.id, auth.id);
            return Err(map_voice_error(error));
        }
    };
    let media = call_media(&state, minted);
    realtime::publish_call_accepted(&state, call.caller_id, call.callee_id, call.id);
    Ok(Json(CallResponse { call, media }))
}

/// `POST /v1/calls/{id}/decline` — callee declines a ringing call. Emits
/// `call.declined` then `call.ended` (`declined`) to both participants.
pub async fn decline_call(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
) -> AppResult<StatusCode> {
    let call_id = parse_uuid(&raw_id, "call")?;
    let call = state
        .calls
        .decline(call_id, auth.id)
        .map_err(map_call_error)?;
    realtime::publish_call_declined(&state, call.caller_id, call.callee_id, call.id);
    realtime::publish_call_ended(
        &state,
        call.caller_id,
        call.callee_id,
        call.id,
        CallEndReason::Declined,
    );
    delete_call_room(&state, call.id).await;
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /v1/calls/{id}/cancel` — caller cancels a ringing call. Emits
/// `call.ended` (`cancelled`) to both participants.
pub async fn cancel_call(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
) -> AppResult<StatusCode> {
    let call_id = parse_uuid(&raw_id, "call")?;
    let call = state
        .calls
        .cancel(call_id, auth.id)
        .map_err(map_call_error)?;
    realtime::publish_call_ended(
        &state,
        call.caller_id,
        call.callee_id,
        call.id,
        CallEndReason::Cancelled,
    );
    delete_call_room(&state, call.id).await;
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /v1/calls/{id}/end` — either participant ends an accepted call.
/// Emits `call.ended` (`ended`) to both participants.
pub async fn end_call(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
) -> AppResult<StatusCode> {
    let call_id = parse_uuid(&raw_id, "call")?;
    let call = state.calls.end(call_id, auth.id).map_err(map_call_error)?;
    realtime::publish_call_ended(
        &state,
        call.caller_id,
        call.callee_id,
        call.id,
        CallEndReason::Ended,
    );
    delete_call_room(&state, call.id).await;
    Ok(StatusCode::NO_CONTENT)
}
