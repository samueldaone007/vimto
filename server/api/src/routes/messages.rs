//! Message, history, edit/tombstone, and channel read-state routes.

use axum::extract::Query;
use axum::{
    Json,
    extract::{Path, State},
    http::{StatusCode, Uri},
};
use serde::Deserialize;
use uuid::Uuid;
use vimto_common::{
    ChannelRead, ChannelReadResponse, EditMessageRequest, MarkReadRequest, Message,
    MessageListResponse, MessageResponse, PublicUser, SendMessageRequest,
};
use vimto_communities::ChannelKind as DomainChannelKind;
use vimto_messaging::{ChannelReadRecord, MessageRecord, MessagingError, parse_list_options};

use crate::AppState;
use crate::error::{AppError, AppResult};
use crate::extract::{ApiJson, AuthUser};
use crate::realtime;
use crate::routes::auth::consume_rate_limit;
use crate::routes::communities::map_error as map_communities_error;

/// Map domain messaging errors onto HTTP application errors.
pub(crate) fn map_error(error: MessagingError) -> AppError {
    match error {
        MessagingError::InvalidInput(message) => AppError::BadRequest(message),
        MessagingError::Forbidden(message) => AppError::Forbidden(message),
        MessagingError::NotFound(message) => AppError::NotFound(message),
        MessagingError::Conflict(message) => AppError::Conflict(message),
        MessagingError::Database(error) => AppError::Internal(error),
        MessagingError::Internal(message) => AppError::InternalMessage(message),
    }
}

/// Convert a domain message record into the wire DTO.
pub(crate) fn to_message(record: MessageRecord) -> Message {
    Message {
        id: record.id,
        channel_id: record.channel_id,
        author_id: record.author_id,
        author: PublicUser {
            id: record.author.id,
            username: record.author.username,
            display_name: record.author.display_name,
            avatar_url: record.author.avatar_url,
            bio: record.author.bio,
            created_at: record.author.created_at,
        },
        content: record.content,
        created_at: record.created_at,
        edited_at: record.edited_at,
        deleted_at: record.deleted_at,
    }
}

/// Convert a domain read-state record into the wire DTO.
pub(crate) fn to_channel_read(record: ChannelReadRecord) -> ChannelRead {
    ChannelRead {
        channel_id: record.channel_id,
        last_read_message_id: record.last_read_message_id,
        updated_at: record.updated_at,
    }
}

fn parse_uuid(raw: &str, label: &str) -> AppResult<Uuid> {
    Uuid::parse_str(raw).map_err(|_| AppError::BadRequest(format!("Invalid {label} ID")))
}

/// Authorize membership and text-channel kind for channel-scoped message/read
/// routes. Non-members and unknown channels get the same `404` (hiding
/// existence); members of a voice channel get `400`.
async fn authorize_text_channel(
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
    if channel.kind != DomainChannelKind::Text {
        return Err(AppError::BadRequest(
            "Channel is not a text channel".to_owned(),
        ));
    }
    Ok(channel.community_id)
}

struct MessageAccess {
    record: MessageRecord,
    community_id: Uuid,
}

/// Authorize an edit/delete on a message: caller must be a community member
/// (non-members get `404`, hiding message existence) and either the author or
/// an owner/admin (`403` otherwise).
async fn authorize_message_action(
    state: &AppState,
    user_id: Uuid,
    message_id: Uuid,
) -> AppResult<MessageAccess> {
    let Some(record) = state
        .messaging
        .get_message(message_id)
        .await
        .map_err(map_error)?
    else {
        return Err(AppError::NotFound("Message not found".to_owned()));
    };
    let Some(channel) = state
        .communities
        .get_channel(record.channel_id)
        .await
        .map_err(map_communities_error)?
    else {
        return Err(AppError::NotFound("Message not found".to_owned()));
    };
    let Some(role) = state
        .communities
        .member_role(channel.community_id, user_id)
        .await
        .map_err(map_communities_error)?
    else {
        return Err(AppError::NotFound("Message not found".to_owned()));
    };
    if user_id != record.author_id && !role.can_manage_community() {
        return Err(AppError::Forbidden(
            "Only the author or community admins can modify messages".to_owned(),
        ));
    }
    Ok(MessageAccess {
        record,
        community_id: channel.community_id,
    })
}

#[derive(Debug, Default, Deserialize)]
struct ListMessagesQuery {
    before: Option<String>,
    limit: Option<String>,
}

/// `POST /v1/channels/{id}/messages` — send a message (rate-limited
/// `message_send:user` = 60 per minute per user).
pub async fn send_message(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
    ApiJson(request): ApiJson<SendMessageRequest>,
) -> AppResult<(StatusCode, Json<MessageResponse>)> {
    let channel_id = parse_uuid(&raw_id, "channel")?;
    consume_rate_limit(
        &state,
        &format!("message_send:user:{}", auth.id),
        state.rate_limits.message_send_per_user,
    )?;
    let community_id = authorize_text_channel(&state, auth.id, channel_id).await?;
    let record = state
        .messaging
        .create_message(channel_id, auth.id, &request.content)
        .await
        .map_err(map_error)?;
    let message = to_message(record);
    realtime::publish_message_created(&state, community_id, message.clone()).await;
    Ok((StatusCode::CREATED, Json(MessageResponse { message })))
}

/// `GET /v1/channels/{id}/messages?before=<uuid>&limit=<1..=100>`
pub async fn list_messages(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
    uri: Uri,
) -> AppResult<Json<MessageListResponse>> {
    let channel_id = parse_uuid(&raw_id, "channel")?;
    // Authorize before validating query parameters so non-members always see 404.
    let _community_id = authorize_text_channel(&state, auth.id, channel_id).await?;
    let query = Query::<ListMessagesQuery>::try_from_uri(&uri)
        .map_err(|_| AppError::BadRequest("Invalid query string".to_owned()))?
        .0;
    let options =
        parse_list_options(query.before.as_deref(), query.limit.as_deref()).map_err(map_error)?;
    let page = state
        .messaging
        .list_messages(channel_id, options)
        .await
        .map_err(map_error)?;
    Ok(Json(MessageListResponse {
        messages: page.messages.into_iter().map(to_message).collect(),
        next_before: page.next_before,
    }))
}

/// `PATCH /v1/messages/{id}` — edit a live message (author or owner/admin).
pub async fn edit_message(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
    ApiJson(request): ApiJson<EditMessageRequest>,
) -> AppResult<Json<MessageResponse>> {
    let message_id = parse_uuid(&raw_id, "message")?;
    let access = authorize_message_action(&state, auth.id, message_id).await?;
    if access.record.deleted_at.is_some() {
        return Err(AppError::Conflict("Message has been deleted".to_owned()));
    }
    let record = state
        .messaging
        .edit_message(message_id, &request.content)
        .await
        .map_err(map_error)?;
    let message = to_message(record);
    realtime::publish_message_updated(&state, access.community_id, message.clone()).await;
    Ok(Json(MessageResponse { message }))
}

/// `DELETE /v1/messages/{id}` — tombstone a message (author or
/// owner/admin). Idempotent: an already-tombstoned message returns 200 with
/// the tombstone and emits no event.
pub async fn delete_message(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
) -> AppResult<Json<MessageResponse>> {
    let message_id = parse_uuid(&raw_id, "message")?;
    let access = authorize_message_action(&state, auth.id, message_id).await?;
    let outcome = state
        .messaging
        .delete_message(message_id)
        .await
        .map_err(map_error)?;
    let message = to_message(outcome.message.clone());
    if outcome.newly_deleted {
        let deleted_at = outcome.message.deleted_at.ok_or_else(|| {
            AppError::InternalMessage("tombstoned message missing deleted_at".to_owned())
        })?;
        realtime::publish_message_deleted(
            &state,
            access.community_id,
            outcome.message.id,
            outcome.message.channel_id,
            deleted_at,
        )
        .await;
    }
    Ok(Json(MessageResponse { message }))
}

/// `POST /v1/channels/{id}/read` — advance the caller's read marker for a
/// text channel (forward-only).
pub async fn mark_read(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
    ApiJson(request): ApiJson<MarkReadRequest>,
) -> AppResult<Json<ChannelReadResponse>> {
    let channel_id = parse_uuid(&raw_id, "channel")?;
    let _community_id = authorize_text_channel(&state, auth.id, channel_id).await?;
    let record = state
        .messaging
        .mark_read(auth.id, channel_id, request.last_read_message_id)
        .await
        .map_err(map_error)?;
    Ok(Json(ChannelReadResponse {
        read: to_channel_read(record),
    }))
}
