//! 1:1 direct message routes.

use axum::extract::Query;
use axum::{
    Json,
    extract::{Path, State},
    http::{StatusCode, Uri},
};
use serde::Deserialize;
use uuid::Uuid;
use vimto_common::{
    DirectConversation, DirectConversationListResponse, DirectConversationResponse, DirectMessage,
    DirectMessageListResponse, DirectMessageResponse, DirectRead, DirectReadResponse,
    EditDirectMessageRequest, MarkDirectReadRequest, OpenDirectConversationRequest, PublicUser,
    SendDirectMessageRequest,
};
use vimto_messaging::{
    DirectConversationRecord, DirectMessageRecord, DirectReadRecord, MessageAuthor,
    parse_list_options,
};

use crate::AppState;
use crate::error::{AppError, AppResult};
use crate::extract::{ApiJson, AuthUser, map_auth_error};
use crate::realtime;
use crate::routes::auth::consume_rate_limit;
use crate::routes::messages::map_error as map_messaging_error;
use crate::routes::social::map_error as map_social_error;

fn parse_uuid(raw: &str, label: &str) -> AppResult<Uuid> {
    Uuid::parse_str(raw).map_err(|_| AppError::BadRequest(format!("Invalid {label} ID")))
}

fn author_to_public(author: MessageAuthor) -> PublicUser {
    PublicUser {
        id: author.id,
        username: author.username,
        display_name: author.display_name,
        avatar_url: author.avatar_url,
        bio: author.bio,
        created_at: author.created_at,
    }
}

pub(crate) fn to_direct_message(record: DirectMessageRecord) -> DirectMessage {
    DirectMessage {
        id: record.id,
        conversation_id: record.conversation_id,
        author_id: record.author_id,
        author: author_to_public(record.author),
        content: record.content,
        created_at: record.created_at,
        edited_at: record.edited_at,
        deleted_at: record.deleted_at,
    }
}

fn to_direct_conversation(record: DirectConversationRecord) -> DirectConversation {
    DirectConversation {
        id: record.id,
        peer: author_to_public(record.peer),
        created_at: record.created_at,
        last_message_at: record.last_message_at,
        last_message: record.last_message.map(to_direct_message),
        last_read_message_id: record.last_read_message_id,
        unread_count: record.unread_count,
    }
}

fn to_direct_read(record: DirectReadRecord) -> DirectRead {
    DirectRead {
        conversation_id: record.conversation_id,
        last_read_message_id: record.last_read_message_id,
        updated_at: record.updated_at,
    }
}

/// Resolve the peer for a conversation the caller participates in; unknown or
/// non-participant conversations always return 404.
async fn authorize_conversation(
    state: &AppState,
    user_id: Uuid,
    conversation_id: Uuid,
) -> AppResult<Uuid> {
    state
        .direct
        .participant_peer(conversation_id, user_id)
        .await
        .map_err(map_messaging_error)?
        .ok_or_else(|| AppError::NotFound("Conversation not found".to_owned()))
}

async fn require_friends(state: &AppState, a: Uuid, b: Uuid) -> AppResult<()> {
    let are_friends = state
        .social
        .are_friends(a, b)
        .await
        .map_err(map_social_error)?;
    let blocked = state
        .social
        .is_blocked_between(a, b)
        .await
        .map_err(map_social_error)?;
    if !are_friends || blocked {
        return Err(AppError::Forbidden(
            "You can only message friends".to_owned(),
        ));
    }
    Ok(())
}

/// `GET /v1/dms` — all conversations the caller participates in.
pub async fn list_conversations(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<DirectConversationListResponse>> {
    let conversations = state
        .direct
        .list_conversations(auth.id)
        .await
        .map_err(map_messaging_error)?;
    Ok(Json(DirectConversationListResponse {
        conversations: conversations
            .into_iter()
            .map(to_direct_conversation)
            .collect(),
    }))
}

/// `POST /v1/dms` — open or create a friends-only direct conversation
/// (rate-limited `dm_open:user` = 60/hour/user).
pub async fn open_conversation(
    State(state): State<AppState>,
    auth: AuthUser,
    ApiJson(request): ApiJson<OpenDirectConversationRequest>,
) -> AppResult<(StatusCode, Json<DirectConversationResponse>)> {
    consume_rate_limit(
        &state,
        &format!("dm_open:user:{}", auth.id),
        state.rate_limits.dm_open_per_user,
    )?;
    if request.user_id == auth.id {
        return Err(AppError::BadRequest("Cannot message yourself".to_owned()));
    }
    state
        .auth
        .get_user(request.user_id)
        .await
        .map_err(map_auth_error)?;
    require_friends(&state, auth.id, request.user_id).await?;
    let (record, created) = state
        .direct
        .open_conversation(auth.id, request.user_id)
        .await
        .map_err(map_messaging_error)?;
    let status = if created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((
        status,
        Json(DirectConversationResponse {
            conversation: to_direct_conversation(record),
        }),
    ))
}

#[derive(Debug, Default, Deserialize)]
struct ListDmMessagesQuery {
    before: Option<String>,
    limit: Option<String>,
}

/// `GET /v1/dms/{id}/messages?before=<uuid>&limit=<1..=100>` — newest-first.
pub async fn list_messages(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
    uri: Uri,
) -> AppResult<Json<DirectMessageListResponse>> {
    let conversation_id = parse_uuid(&raw_id, "conversation")?;
    let _peer_id = authorize_conversation(&state, auth.id, conversation_id).await?;
    let query = Query::<ListDmMessagesQuery>::try_from_uri(&uri)
        .map_err(|_| AppError::BadRequest("Invalid query string".to_owned()))?
        .0;
    let options = parse_list_options(query.before.as_deref(), query.limit.as_deref())
        .map_err(map_messaging_error)?;
    let page = state
        .direct
        .list_messages(conversation_id, options)
        .await
        .map_err(map_messaging_error)?;
    Ok(Json(DirectMessageListResponse {
        messages: page.messages.into_iter().map(to_direct_message).collect(),
        next_before: page.next_before,
    }))
}

/// `POST /v1/dms/{id}/messages` — send a direct message (friends-only;
/// rate-limited `dm_send:user` = 60/minute/user).
pub async fn send_message(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
    ApiJson(request): ApiJson<SendDirectMessageRequest>,
) -> AppResult<(StatusCode, Json<DirectMessageResponse>)> {
    let conversation_id = parse_uuid(&raw_id, "conversation")?;
    consume_rate_limit(
        &state,
        &format!("dm_send:user:{}", auth.id),
        state.rate_limits.dm_send_per_user,
    )?;
    let peer_id = authorize_conversation(&state, auth.id, conversation_id).await?;
    require_friends(&state, auth.id, peer_id).await?;
    let record = state
        .direct
        .create_message(conversation_id, auth.id, &request.content)
        .await
        .map_err(map_messaging_error)?;
    let message = to_direct_message(record);
    realtime::publish_dm_message_created(&state, auth.id, peer_id, message.clone());
    crate::push::spawn_dm_message_push_notifications(
        &state,
        peer_id,
        message.conversation_id,
        message.id,
        auth.id,
        message.author.display_name.clone(),
    );
    Ok((StatusCode::CREATED, Json(DirectMessageResponse { message })))
}

struct DirectMessageAccess {
    record: DirectMessageRecord,
    peer_id: Uuid,
}

/// Fetch a direct message and ensure the caller is a participant. Unknown
/// messages and non-participants both return 404 "Message not found".
async fn authorize_message(
    state: &AppState,
    user_id: Uuid,
    message_id: Uuid,
) -> AppResult<DirectMessageAccess> {
    let Some(record) = state
        .direct
        .get_message(message_id)
        .await
        .map_err(map_messaging_error)?
    else {
        return Err(AppError::NotFound("Message not found".to_owned()));
    };
    let Some(peer_id) = state
        .direct
        .participant_peer(record.conversation_id, user_id)
        .await
        .map_err(map_messaging_error)?
    else {
        return Err(AppError::NotFound("Message not found".to_owned()));
    };
    Ok(DirectMessageAccess { record, peer_id })
}

/// `PATCH /v1/dms/messages/{id}` — author edits a live direct message.
pub async fn edit_message(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
    ApiJson(request): ApiJson<EditDirectMessageRequest>,
) -> AppResult<Json<DirectMessageResponse>> {
    let message_id = parse_uuid(&raw_id, "message")?;
    let access = authorize_message(&state, auth.id, message_id).await?;
    if access.record.author_id != auth.id {
        return Err(AppError::Forbidden(
            "Only the author can edit this message".to_owned(),
        ));
    }
    if access.record.deleted_at.is_some() {
        return Err(AppError::Conflict("Message has been deleted".to_owned()));
    }
    let record = state
        .direct
        .edit_message(message_id, &request.content)
        .await
        .map_err(map_messaging_error)?;
    let message = to_direct_message(record);
    realtime::publish_dm_message_updated(&state, auth.id, access.peer_id, message.clone());
    Ok(Json(DirectMessageResponse { message }))
}

/// `DELETE /v1/dms/messages/{id}` — author tombstones a direct message
/// (idempotent; second delete returns 200 with no event).
pub async fn delete_message(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
) -> AppResult<Json<DirectMessageResponse>> {
    let message_id = parse_uuid(&raw_id, "message")?;
    let access = authorize_message(&state, auth.id, message_id).await?;
    if access.record.author_id != auth.id {
        return Err(AppError::Forbidden(
            "Only the author can delete this message".to_owned(),
        ));
    }
    let outcome = state
        .direct
        .delete_message(message_id)
        .await
        .map_err(map_messaging_error)?;
    let message = to_direct_message(outcome.message.clone());
    if outcome.newly_deleted {
        let deleted_at = outcome.message.deleted_at.ok_or_else(|| {
            AppError::InternalMessage("tombstoned message missing deleted_at".to_owned())
        })?;
        realtime::publish_dm_message_deleted(
            &state,
            auth.id,
            access.peer_id,
            message.id,
            message.conversation_id,
            deleted_at,
        );
    }
    Ok(Json(DirectMessageResponse { message }))
}

/// `POST /v1/dms/{id}/read` — forward-only read marker update.
pub async fn mark_read(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
    ApiJson(request): ApiJson<MarkDirectReadRequest>,
) -> AppResult<Json<DirectReadResponse>> {
    let conversation_id = parse_uuid(&raw_id, "conversation")?;
    let _peer_id = authorize_conversation(&state, auth.id, conversation_id).await?;
    let record = state
        .direct
        .mark_read(auth.id, conversation_id, request.last_read_message_id)
        .await
        .map_err(map_messaging_error)?;
    Ok(Json(DirectReadResponse {
        read: to_direct_read(record),
    }))
}
