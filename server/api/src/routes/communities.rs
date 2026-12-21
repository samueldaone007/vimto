//! Community, membership, role, and channel HTTP routes.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;
use vimto_common::{
    Channel, ChannelKind, ChannelListResponse, ChannelResponse, Community, CommunityListResponse,
    CommunityMember, CommunityMemberListResponse, CommunityMemberResponse, CommunityResponse,
    CreateChannelRequest, CreateCommunityRequest, JoinCommunityRequest, PublicUser, Role,
    UpdateChannelRequest, UpdateCommunityRequest, UpdateMemberRoleRequest,
};
use vimto_communities::{
    ChannelKind as DomainChannelKind, ChannelRecord, CommunitiesError, CommunityMemberRecord,
    CommunityRecord, CreateChannelInput, CreateCommunityInput, Role as DomainRole,
    UpdateChannelInput, UpdateCommunityInput,
};

use crate::AppState;
use crate::error::{AppError, AppResult};
use crate::extract::{ApiJson, AuthUser, ClientIp};
use crate::routes::auth::{consume_rate_limit, ip_key};

fn map_error(error: CommunitiesError) -> AppError {
    match error {
        CommunitiesError::InvalidInput(message) => AppError::BadRequest(message),
        CommunitiesError::Forbidden(message) => AppError::Forbidden(message),
        CommunitiesError::NotFound(message) => AppError::NotFound(message),
        CommunitiesError::Conflict(message) => AppError::Conflict(message),
        CommunitiesError::Database(error) => AppError::Internal(error),
        CommunitiesError::Internal(message) => AppError::InternalMessage(message),
    }
}

fn to_role(role: DomainRole) -> Role {
    match role {
        DomainRole::Owner => Role::Owner,
        DomainRole::Admin => Role::Admin,
        DomainRole::Member => Role::Member,
    }
}

fn from_role(role: Role) -> DomainRole {
    match role {
        Role::Owner => DomainRole::Owner,
        Role::Admin => DomainRole::Admin,
        Role::Member => DomainRole::Member,
    }
}

fn to_channel_kind(kind: DomainChannelKind) -> ChannelKind {
    match kind {
        DomainChannelKind::Text => ChannelKind::Text,
        DomainChannelKind::Voice => ChannelKind::Voice,
    }
}

fn from_channel_kind(kind: ChannelKind) -> DomainChannelKind {
    match kind {
        ChannelKind::Text => DomainChannelKind::Text,
        ChannelKind::Voice => DomainChannelKind::Voice,
    }
}

fn to_community(record: CommunityRecord) -> Community {
    Community {
        id: record.id,
        name: record.name,
        description: record.description,
        icon_url: record.icon_url,
        owner_id: record.owner_id,
        invite_code: record.invite_code,
        role: to_role(record.role),
        created_at: record.created_at,
    }
}

fn to_member(record: CommunityMemberRecord) -> CommunityMember {
    CommunityMember {
        user: PublicUser {
            id: record.user.id,
            username: record.user.username,
            display_name: record.user.display_name,
            avatar_url: record.user.avatar_url,
            bio: record.user.bio,
            created_at: record.user.created_at,
        },
        role: to_role(record.role),
        joined_at: record.joined_at,
    }
}

fn to_channel(record: ChannelRecord) -> Channel {
    Channel {
        id: record.id,
        community_id: record.community_id,
        name: record.name,
        topic: record.topic,
        kind: to_channel_kind(record.kind),
        position: record.position,
        created_at: record.created_at,
    }
}

fn parse_uuid(raw: &str, label: &str) -> AppResult<Uuid> {
    Uuid::parse_str(raw).map_err(|_| AppError::BadRequest(format!("Invalid {label} ID")))
}

/// `POST /v1/communities`
pub async fn create_community(
    State(state): State<AppState>,
    auth: AuthUser,
    ApiJson(request): ApiJson<CreateCommunityRequest>,
) -> AppResult<(StatusCode, Json<CommunityResponse>)> {
    let input = CreateCommunityInput {
        name: request.name,
        description: request.description,
        icon_url: request.icon_url,
    };
    let record = state
        .communities
        .create_community(auth.id, input)
        .await
        .map_err(map_error)?;
    Ok((
        StatusCode::CREATED,
        Json(CommunityResponse {
            community: to_community(record),
        }),
    ))
}

/// `GET /v1/communities`
pub async fn list_communities(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<CommunityListResponse>> {
    let records = state
        .communities
        .list_communities(auth.id)
        .await
        .map_err(map_error)?;
    Ok(Json(CommunityListResponse {
        communities: records.into_iter().map(to_community).collect(),
    }))
}

/// `GET /v1/communities/{id}`
pub async fn get_community(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
) -> AppResult<Json<CommunityResponse>> {
    let community_id = parse_uuid(&raw_id, "community")?;
    let record = state
        .communities
        .get_community(auth.id, community_id)
        .await
        .map_err(map_error)?;
    Ok(Json(CommunityResponse {
        community: to_community(record),
    }))
}

/// `PATCH /v1/communities/{id}`
pub async fn update_community(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
    ApiJson(request): ApiJson<UpdateCommunityRequest>,
) -> AppResult<Json<CommunityResponse>> {
    let community_id = parse_uuid(&raw_id, "community")?;
    let update = UpdateCommunityInput {
        name: request.name,
        description: request.description,
        icon_url: request.icon_url,
    };
    let record = state
        .communities
        .update_community(auth.id, community_id, update)
        .await
        .map_err(map_error)?;
    Ok(Json(CommunityResponse {
        community: to_community(record),
    }))
}

/// `DELETE /v1/communities/{id}`
pub async fn delete_community(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
) -> AppResult<StatusCode> {
    let community_id = parse_uuid(&raw_id, "community")?;
    state
        .communities
        .delete_community(auth.id, community_id)
        .await
        .map_err(map_error)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /v1/communities/join`
pub async fn join_community(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    auth: AuthUser,
    ApiJson(request): ApiJson<JoinCommunityRequest>,
) -> AppResult<Json<CommunityResponse>> {
    consume_rate_limit(&state, &ip_key("join", ip), state.rate_limits.join_per_ip)?;
    let record = state
        .communities
        .join_community(auth.id, &request.invite_code)
        .await
        .map_err(map_error)?;
    Ok(Json(CommunityResponse {
        community: to_community(record),
    }))
}

/// `POST /v1/communities/{id}/invite/rotate`
pub async fn rotate_invite_code(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
) -> AppResult<Json<CommunityResponse>> {
    let community_id = parse_uuid(&raw_id, "community")?;
    let record = state
        .communities
        .rotate_invite_code(auth.id, community_id)
        .await
        .map_err(map_error)?;
    Ok(Json(CommunityResponse {
        community: to_community(record),
    }))
}

/// `GET /v1/communities/{id}/members`
pub async fn list_members(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
) -> AppResult<Json<CommunityMemberListResponse>> {
    let community_id = parse_uuid(&raw_id, "community")?;
    let records = state
        .communities
        .list_members(auth.id, community_id)
        .await
        .map_err(map_error)?;
    Ok(Json(CommunityMemberListResponse {
        members: records.into_iter().map(to_member).collect(),
    }))
}

/// `PATCH /v1/communities/{id}/members/{user_id}`
pub async fn update_member_role(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((raw_community_id, raw_user_id)): Path<(String, String)>,
    ApiJson(request): ApiJson<UpdateMemberRoleRequest>,
) -> AppResult<Json<CommunityMemberResponse>> {
    let community_id = parse_uuid(&raw_community_id, "community")?;
    let user_id = parse_uuid(&raw_user_id, "user")?;
    let record = state
        .communities
        .update_member_role(auth.id, community_id, user_id, from_role(request.role))
        .await
        .map_err(map_error)?;
    Ok(Json(CommunityMemberResponse {
        member: to_member(record),
    }))
}

/// `DELETE /v1/communities/{id}/members/{user_id}`
pub async fn remove_member(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((raw_community_id, raw_user_id)): Path<(String, String)>,
) -> AppResult<StatusCode> {
    let community_id = parse_uuid(&raw_community_id, "community")?;
    let user_id = parse_uuid(&raw_user_id, "user")?;
    state
        .communities
        .remove_member(auth.id, community_id, user_id)
        .await
        .map_err(map_error)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /v1/communities/{id}/channels`
pub async fn list_channels(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
) -> AppResult<Json<ChannelListResponse>> {
    let community_id = parse_uuid(&raw_id, "community")?;
    let records = state
        .communities
        .list_channels(auth.id, community_id)
        .await
        .map_err(map_error)?;
    Ok(Json(ChannelListResponse {
        channels: records.into_iter().map(to_channel).collect(),
    }))
}

/// `POST /v1/communities/{id}/channels`
pub async fn create_channel(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
    ApiJson(request): ApiJson<CreateChannelRequest>,
) -> AppResult<(StatusCode, Json<ChannelResponse>)> {
    let community_id = parse_uuid(&raw_id, "community")?;
    let input = CreateChannelInput {
        name: request.name,
        kind: from_channel_kind(request.kind),
        topic: request.topic,
        position: request.position,
    };
    let record = state
        .communities
        .create_channel(auth.id, community_id, input)
        .await
        .map_err(map_error)?;
    Ok((
        StatusCode::CREATED,
        Json(ChannelResponse {
            channel: to_channel(record),
        }),
    ))
}

/// `PATCH /v1/channels/{id}`
pub async fn update_channel(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
    ApiJson(request): ApiJson<UpdateChannelRequest>,
) -> AppResult<Json<ChannelResponse>> {
    let channel_id = parse_uuid(&raw_id, "channel")?;
    let update = UpdateChannelInput {
        name: request.name,
        topic: request.topic,
        position: request.position,
    };
    let record = state
        .communities
        .update_channel(auth.id, channel_id, update)
        .await
        .map_err(map_error)?;
    Ok(Json(ChannelResponse {
        channel: to_channel(record),
    }))
}

/// `DELETE /v1/channels/{id}`
pub async fn delete_channel(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
) -> AppResult<StatusCode> {
    let channel_id = parse_uuid(&raw_id, "channel")?;
    state
        .communities
        .delete_channel(auth.id, channel_id)
        .await
        .map_err(map_error)?;
    Ok(StatusCode::NO_CONTENT)
}
