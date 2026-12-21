//! Authenticated user profile routes.

use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;
use vimto_common::{PublicUser, UpdateMeRequest, UserResponse};

use vimto_auth::{ProfileUpdate, UserProfile};

use crate::AppState;
use crate::error::{AppError, AppResult};
use crate::extract::{ApiJson, AuthUser, map_auth_error};

/// Convert a domain profile into the public wire DTO.
pub(crate) fn to_public_user(profile: UserProfile) -> PublicUser {
    PublicUser {
        id: profile.id,
        username: profile.username,
        display_name: profile.display_name,
        avatar_url: profile.avatar_url,
        bio: profile.bio,
        created_at: profile.created_at,
    }
}

/// `GET /v1/users/me` — current authenticated user's profile.
pub async fn get_me(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<UserResponse>> {
    let profile = state.auth.get_user(auth.id).await.map_err(map_auth_error)?;
    Ok(Json(UserResponse {
        user: to_public_user(profile),
    }))
}

/// `PATCH /v1/users/me` — partial profile update.
pub async fn update_me(
    State(state): State<AppState>,
    auth: AuthUser,
    ApiJson(request): ApiJson<UpdateMeRequest>,
) -> AppResult<Json<UserResponse>> {
    let update = ProfileUpdate {
        display_name: request.display_name,
        avatar_url: request.avatar_url,
        bio: request.bio,
    };
    let profile = state
        .auth
        .update_profile(auth.id, update)
        .await
        .map_err(map_auth_error)?;
    Ok(Json(UserResponse {
        user: to_public_user(profile),
    }))
}

/// `GET /v1/users/{id}` — public profile of a user.
pub async fn get_user(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(raw_id): Path<String>,
) -> AppResult<Json<UserResponse>> {
    let user_id =
        Uuid::parse_str(&raw_id).map_err(|_| AppError::BadRequest("Invalid user ID".to_owned()))?;
    let profile = state.auth.get_user(user_id).await.map_err(map_auth_error)?;
    Ok(Json(UserResponse {
        user: to_public_user(profile),
    }))
}
