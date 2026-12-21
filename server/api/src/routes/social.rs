//! Friends, friend requests, blocks, and user-search HTTP routes.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::{StatusCode, Uri},
};
use serde::Deserialize;
use uuid::Uuid;
use vimto_auth::{
    AcceptOutcome, BlockOutcome, FriendRequestRecord, SocialError, SocialFriendshipRecord,
};
use vimto_common::{
    BlockListResponse, FriendRequest, FriendRequestResponse, FriendRequestsResponse,
    FriendResponse, FriendsResponse, Friendship, SendFriendRequest, UserSearchResponse,
};

use crate::AppState;
use crate::error::{AppError, AppResult};
use crate::extract::{ApiJson, AuthUser};
use crate::realtime;
use crate::routes::auth::consume_rate_limit;
use crate::routes::users::to_public_user;

/// Map domain social errors onto HTTP application errors.
pub(crate) fn map_error(error: SocialError) -> AppError {
    match error {
        SocialError::InvalidInput(message) => AppError::BadRequest(message),
        SocialError::Forbidden(message) => AppError::Forbidden(message),
        SocialError::NotFound(message) => AppError::NotFound(message),
        SocialError::Conflict(message) => AppError::Conflict(message),
        SocialError::Database(error) => AppError::Internal(error),
        SocialError::Internal(message) => AppError::InternalMessage(message),
    }
}

fn parse_uuid(raw: &str, label: &str) -> AppResult<Uuid> {
    Uuid::parse_str(raw).map_err(|_| AppError::BadRequest(format!("Invalid {label} ID")))
}

fn to_friend_request(record: FriendRequestRecord) -> FriendRequest {
    FriendRequest {
        id: record.id,
        from: to_public_user(record.from),
        to: to_public_user(record.to),
        created_at: record.created_at,
    }
}

fn to_friendship(record: SocialFriendshipRecord) -> Friendship {
    Friendship {
        id: record.id,
        user_a: record.user_a,
        user_b: record.user_b,
        requested_by: record.requested_by,
        status: record.status,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

/// `POST /v1/friends/requests` — send a friend request (rate-limited
/// `friend_request:user` = 20 per hour per user).
pub async fn send_friend_request(
    State(state): State<AppState>,
    auth: AuthUser,
    ApiJson(request): ApiJson<SendFriendRequest>,
) -> AppResult<(StatusCode, Json<FriendRequestResponse>)> {
    consume_rate_limit(
        &state,
        &format!("friend_request:user:{}", auth.id),
        state.rate_limits.friend_request_per_user,
    )?;
    let record = state
        .social
        .send_friend_request(auth.id, request.user_id)
        .await
        .map_err(map_error)?;
    let from_user_id = record.from.id;
    let to_user_id = record.to.id;
    let created_at = record.created_at;
    let request_id = record.id;
    let request = to_friend_request(record);
    // Recipient only: the target user's connections learn about the request.
    realtime::publish_friend_request_created(
        &state,
        request_id,
        from_user_id,
        to_user_id,
        created_at,
    );
    Ok((StatusCode::CREATED, Json(FriendRequestResponse { request })))
}

/// `GET /v1/friends` — accepted friends ordered by username.
pub async fn list_friends(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<FriendsResponse>> {
    let friends = state
        .social
        .list_friends(auth.id)
        .await
        .map_err(map_error)?;
    Ok(Json(FriendsResponse {
        friends: friends.into_iter().map(to_public_user).collect(),
    }))
}

/// `GET /v1/friends/requests` — pending incoming and outgoing requests.
pub async fn list_friend_requests(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<FriendRequestsResponse>> {
    let (incoming, outgoing) = state
        .social
        .list_friend_requests(auth.id)
        .await
        .map_err(map_error)?;
    Ok(Json(FriendRequestsResponse {
        incoming: incoming.into_iter().map(to_friend_request).collect(),
        outgoing: outgoing.into_iter().map(to_friend_request).collect(),
    }))
}

/// `POST /v1/friends/requests/{id}/accept`
pub async fn accept_friend_request(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
) -> AppResult<Json<FriendResponse>> {
    let request_id = parse_uuid(&raw_id, "request")?;
    let AcceptOutcome { friend, friendship } = state
        .social
        .accept_friend_request(auth.id, request_id)
        .await
        .map_err(map_error)?;
    realtime::publish_friendship_created(&state, to_friendship(friendship));
    Ok(Json(FriendResponse {
        friend: to_public_user(friend),
    }))
}

/// `POST /v1/friends/requests/{id}/decline`
pub async fn decline_friend_request(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
) -> AppResult<StatusCode> {
    let request_id = parse_uuid(&raw_id, "request")?;
    let friendship = state
        .social
        .decline_friend_request(auth.id, request_id)
        .await
        .map_err(map_error)?;
    realtime::publish_friendship_removed(&state, friendship.user_a, friendship.user_b);
    Ok(StatusCode::NO_CONTENT)
}

/// `DELETE /v1/friends/{user_id}`
pub async fn remove_friend(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_user_id): Path<String>,
) -> AppResult<StatusCode> {
    let target_id = parse_uuid(&raw_user_id, "user")?;
    let removed = state
        .social
        .remove_friend(auth.id, target_id)
        .await
        .map_err(map_error)?;
    realtime::publish_friendship_removed(&state, removed.user_a, removed.user_b);
    Ok(StatusCode::NO_CONTENT)
}

/// `PUT /v1/blocks/{user_id}`
pub async fn block_user(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_user_id): Path<String>,
) -> AppResult<StatusCode> {
    let target_id = parse_uuid(&raw_user_id, "user")?;
    let BlockOutcome { removed_friendship } = state
        .social
        .block_user(auth.id, target_id)
        .await
        .map_err(map_error)?;
    if let Some(removed) = removed_friendship {
        realtime::publish_friendship_removed(&state, removed.user_a, removed.user_b);
    }
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /v1/blocks` — users the caller has blocked (own blocks only),
/// ordered `username ASC` (citext). Not rate-limited.
pub async fn list_blocked_users(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<BlockListResponse>> {
    let blocked = state
        .social
        .blocked_users(auth.id)
        .await
        .map_err(map_error)?;
    Ok(Json(BlockListResponse {
        blocks: blocked.into_iter().map(to_public_user).collect(),
    }))
}

/// `DELETE /v1/blocks/{user_id}`
pub async fn unblock_user(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_user_id): Path<String>,
) -> AppResult<StatusCode> {
    let target_id = parse_uuid(&raw_user_id, "user")?;
    state
        .social
        .unblock_user(auth.id, target_id)
        .await
        .map_err(map_error)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Default, Deserialize)]
struct SearchUsersQuery {
    query: Option<String>,
}

/// `GET /v1/users?query=` — authenticated user search (rate-limited
/// `user_search:user` = 60 per minute per user).
pub async fn search_users(
    State(state): State<AppState>,
    auth: AuthUser,
    uri: Uri,
) -> AppResult<Json<UserSearchResponse>> {
    consume_rate_limit(
        &state,
        &format!("user_search:user:{}", auth.id),
        state.rate_limits.user_search_per_user,
    )?;
    let query = Query::<SearchUsersQuery>::try_from_uri(&uri)
        .map_err(|_| AppError::BadRequest("Invalid query string".to_owned()))?
        .0;
    let users = state
        .social
        .search_users(auth.id, query.query.as_deref().unwrap_or_default())
        .await
        .map_err(map_error)?;
    Ok(Json(UserSearchResponse {
        users: users.into_iter().map(to_public_user).collect(),
    }))
}
