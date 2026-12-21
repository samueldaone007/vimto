//! Community, membership, and channel service backed by PostgreSQL.
//!
//! Every mutating operation on a community-scoped resource locks the
//! community row (`FOR UPDATE`) inside its transaction, which serializes
//! membership/role changes, ownership transfers, invite rotation, channel
//! writes, and community deletion for that community.

use chrono::{DateTime, Utc};
use sqlx::{PgPool, Postgres};
use uuid::Uuid;

use crate::error::CommunitiesError;
use crate::models::{
    ChannelKind, ChannelRecord, CommunityMemberRecord, CommunityRecord, CreateChannelInput,
    CreateCommunityInput, UpdateChannelInput, UpdateCommunityInput, UserSummary,
};
use crate::roles::Role;
use crate::validation;

/// Maximum attempts to generate a unique invite code before giving up.
const MAX_INVITE_CODE_ATTEMPTS: usize = 5;

const NOT_FOUND_COMMUNITY: &str = "Community not found";
const NOT_FOUND_CHANNEL: &str = "Channel not found";

const SELECT_COMMUNITY: &str =
    "SELECT id, name, description, icon_url, owner_id, invite_code, created_at FROM communities";

const SELECT_MEMBER: &str = "SELECT u.id AS user_id, u.username::text AS username, \
    u.display_name, u.avatar_url, u.bio, u.created_at AS user_created_at, \
    m.role AS role, m.joined_at \
    FROM community_members m JOIN users u ON u.id = m.user_id";

const SELECT_CHANNEL: &str =
    "SELECT id, community_id, name::text AS name, topic, kind, position, created_at FROM channels";

#[derive(Debug, sqlx::FromRow)]
struct CommunityRow {
    id: Uuid,
    name: String,
    description: Option<String>,
    icon_url: Option<String>,
    owner_id: Uuid,
    invite_code: String,
    created_at: DateTime<Utc>,
}

impl CommunityRow {
    fn with_role(self, role: Role) -> CommunityRecord {
        let invite_code = role.can_view_invite_code().then_some(self.invite_code);
        CommunityRecord {
            id: self.id,
            name: self.name,
            description: self.description,
            icon_url: self.icon_url,
            owner_id: self.owner_id,
            invite_code,
            role,
            created_at: self.created_at,
        }
    }
}

#[derive(Debug, sqlx::FromRow)]
struct CommunityListRow {
    id: Uuid,
    name: String,
    description: Option<String>,
    icon_url: Option<String>,
    owner_id: Uuid,
    invite_code: String,
    created_at: DateTime<Utc>,
    role: String,
}

#[derive(Debug, sqlx::FromRow)]
struct MemberRow {
    user_id: Uuid,
    username: String,
    display_name: String,
    avatar_url: Option<String>,
    bio: Option<String>,
    user_created_at: DateTime<Utc>,
    role: String,
    joined_at: DateTime<Utc>,
}

impl MemberRow {
    fn into_record(self) -> Result<CommunityMemberRecord, CommunitiesError> {
        let role = parse_role(&self.role)?;
        Ok(CommunityMemberRecord {
            user: UserSummary {
                id: self.user_id,
                username: self.username,
                display_name: self.display_name,
                avatar_url: self.avatar_url,
                bio: self.bio,
                created_at: self.user_created_at,
            },
            role,
            joined_at: self.joined_at,
        })
    }
}

#[derive(Debug, sqlx::FromRow)]
struct ChannelRow {
    id: Uuid,
    community_id: Uuid,
    name: String,
    topic: Option<String>,
    kind: String,
    position: i32,
    created_at: DateTime<Utc>,
}

impl ChannelRow {
    fn into_record(self) -> Result<ChannelRecord, CommunitiesError> {
        let kind = ChannelKind::parse(&self.kind).ok_or_else(|| {
            CommunitiesError::Internal(format!("invalid channel kind in database: {}", self.kind))
        })?;
        Ok(ChannelRecord {
            id: self.id,
            community_id: self.community_id,
            name: self.name,
            topic: self.topic,
            kind,
            position: self.position,
            created_at: self.created_at,
        })
    }
}

/// Communities, memberships, and channels domain service.
#[derive(Debug, Clone)]
pub struct CommunitiesService {
    pool: PgPool,
}

impl CommunitiesService {
    /// Create the service from a PostgreSQL pool.
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create a community owned by `actor_id` with two default channels
    /// (`general` text, `lounge` voice) in one transaction.
    pub async fn create_community(
        &self,
        actor_id: Uuid,
        input: CreateCommunityInput,
    ) -> Result<CommunityRecord, CommunitiesError> {
        let name = validation::normalize_community_name(&input.name)?;
        let description = match input.description {
            Some(raw) => Some(validation::validate_description(&raw)?),
            None => None,
        };
        let icon_url = match input.icon_url {
            Some(raw) => Some(validation::validate_icon_url(&raw)?),
            None => None,
        };

        let mut attempt = 0;
        loop {
            let invite_code = validation::generate_invite_code();
            let community_id = Uuid::now_v7();
            let mut tx = self.pool.begin().await?;

            let insert = sqlx::query_as::<_, CommunityRow>(
                "INSERT INTO communities (id, name, description, icon_url, owner_id, invite_code) \
                 VALUES ($1, $2, $3, $4, $5, $6) \
                 RETURNING id, name, description, icon_url, owner_id, invite_code, created_at",
            )
            .bind(community_id)
            .bind(name.as_str())
            .bind(description.as_deref())
            .bind(icon_url.as_deref())
            .bind(actor_id)
            .bind(invite_code.as_str())
            .fetch_one(&mut *tx)
            .await;

            let row = match insert {
                Ok(row) => row,
                Err(error)
                    if is_unique_violation(&error) && attempt + 1 < MAX_INVITE_CODE_ATTEMPTS =>
                {
                    attempt += 1;
                    tx.rollback().await?;
                    continue;
                }
                Err(error) => {
                    tx.rollback().await?;
                    return Err(error.into());
                }
            };

            sqlx::query(
                "INSERT INTO community_members (community_id, user_id, role) \
                 VALUES ($1, $2, 'owner')",
            )
            .bind(community_id)
            .bind(actor_id)
            .execute(&mut *tx)
            .await?;

            for (channel_name, kind, position) in
                [("general", "text", 0i32), ("lounge", "voice", 0i32)]
            {
                sqlx::query(
                    "INSERT INTO channels (id, community_id, name, kind, position) \
                     VALUES ($1, $2, $3::text::citext, $4, $5)",
                )
                .bind(Uuid::now_v7())
                .bind(community_id)
                .bind(channel_name)
                .bind(kind)
                .bind(position)
                .execute(&mut *tx)
                .await?;
            }

            tx.commit().await?;
            return Ok(row.with_role(Role::Owner));
        }
    }

    /// List the communities the caller is a member of, oldest membership first.
    pub async fn list_communities(
        &self,
        actor_id: Uuid,
    ) -> Result<Vec<CommunityRecord>, CommunitiesError> {
        let rows = sqlx::query_as::<_, CommunityListRow>(
            "SELECT c.id, c.name, c.description, c.icon_url, c.owner_id, c.invite_code, \
             c.created_at, m.role AS role \
             FROM community_members m JOIN communities c ON c.id = m.community_id \
             WHERE m.user_id = $1 \
             ORDER BY m.joined_at ASC, c.id ASC",
        )
        .bind(actor_id)
        .fetch_all(&self.pool)
        .await?;

        let mut communities = Vec::with_capacity(rows.len());
        for row in rows {
            let role = parse_role(&row.role)?;
            communities.push(
                CommunityRow {
                    id: row.id,
                    name: row.name,
                    description: row.description,
                    icon_url: row.icon_url,
                    owner_id: row.owner_id,
                    invite_code: row.invite_code,
                    created_at: row.created_at,
                }
                .with_role(role),
            );
        }
        Ok(communities)
    }

    /// Fetch a community visible to a member. Non-members get `NotFound`.
    pub async fn get_community(
        &self,
        actor_id: Uuid,
        community_id: Uuid,
    ) -> Result<CommunityRecord, CommunitiesError> {
        let role = fetch_role(&self.pool, community_id, actor_id)
            .await?
            .ok_or_else(|| CommunitiesError::NotFound(NOT_FOUND_COMMUNITY.to_owned()))?;
        let row = sqlx::query_as::<_, CommunityRow>(&format!("{SELECT_COMMUNITY} WHERE id = $1"))
            .bind(community_id)
            .fetch_optional(&self.pool)
            .await?
            .ok_or_else(|| CommunitiesError::NotFound(NOT_FOUND_COMMUNITY.to_owned()))?;
        Ok(row.with_role(role))
    }

    /// Update a community's name/description/icon (owner or admin only).
    pub async fn update_community(
        &self,
        actor_id: Uuid,
        community_id: Uuid,
        update: UpdateCommunityInput,
    ) -> Result<CommunityRecord, CommunitiesError> {
        let mut tx = self.pool.begin().await?;
        let community = sqlx::query_as::<_, CommunityRow>(&format!(
            "{SELECT_COMMUNITY} WHERE id = $1 FOR UPDATE"
        ))
        .bind(community_id)
        .fetch_optional(&mut *tx)
        .await?;
        let Some(community) = community else {
            tx.rollback().await?;
            return Err(CommunitiesError::NotFound(NOT_FOUND_COMMUNITY.to_owned()));
        };

        let Some(actor_role) = fetch_role(&mut *tx, community_id, actor_id).await? else {
            tx.rollback().await?;
            return Err(CommunitiesError::NotFound(NOT_FOUND_COMMUNITY.to_owned()));
        };
        if !actor_role.can_manage_community() {
            tx.rollback().await?;
            return Err(CommunitiesError::Forbidden(
                "Only community owners and admins can update the community".to_owned(),
            ));
        }

        let validated =
            (|| -> Result<(String, Option<String>, Option<String>), CommunitiesError> {
                let name = match update.name {
                    Some(raw) => validation::normalize_community_name(&raw)?,
                    None => community.name.clone(),
                };
                let description = match update.description {
                    Some(inner) => match inner {
                        Some(raw) => Some(validation::validate_description(&raw)?),
                        None => None,
                    },
                    None => community.description.clone(),
                };
                let icon_url = match update.icon_url {
                    Some(inner) => match inner {
                        Some(raw) => Some(validation::validate_icon_url(&raw)?),
                        None => None,
                    },
                    None => community.icon_url.clone(),
                };
                Ok((name, description, icon_url))
            })();
        let (name, description, icon_url) = match validated {
            Ok(values) => values,
            Err(error) => {
                tx.rollback().await?;
                return Err(error);
            }
        };

        let updated = sqlx::query_as::<_, CommunityRow>(
            "UPDATE communities \
             SET name = $2, description = $3, icon_url = $4, updated_at = now() \
             WHERE id = $1 \
             RETURNING id, name, description, icon_url, owner_id, invite_code, created_at",
        )
        .bind(community_id)
        .bind(name.as_str())
        .bind(description.as_deref())
        .bind(icon_url.as_deref())
        .fetch_one(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(updated.with_role(actor_role))
    }

    /// Delete a community (owner only). Memberships and channels cascade.
    ///
    /// Returns the user ids of the members that belonged to the community
    /// before deletion (internal orchestration helper for realtime events).
    pub async fn delete_community(
        &self,
        actor_id: Uuid,
        community_id: Uuid,
    ) -> Result<Vec<Uuid>, CommunitiesError> {
        let mut tx = self.pool.begin().await?;
        let exists: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM communities WHERE id = $1 FOR UPDATE")
                .bind(community_id)
                .fetch_optional(&mut *tx)
                .await?;
        if exists.is_none() {
            tx.rollback().await?;
            return Err(CommunitiesError::NotFound(NOT_FOUND_COMMUNITY.to_owned()));
        }

        let Some(actor_role) = fetch_role(&mut *tx, community_id, actor_id).await? else {
            tx.rollback().await?;
            return Err(CommunitiesError::NotFound(NOT_FOUND_COMMUNITY.to_owned()));
        };
        if !actor_role.can_delete_community() {
            tx.rollback().await?;
            return Err(CommunitiesError::Forbidden(
                "Only the community owner can delete the community".to_owned(),
            ));
        }

        let member_ids: Vec<Uuid> = sqlx::query_scalar(
            "SELECT user_id FROM community_members WHERE community_id = $1 ORDER BY user_id",
        )
        .bind(community_id)
        .fetch_all(&mut *tx)
        .await?;

        sqlx::query("DELETE FROM communities WHERE id = $1")
            .bind(community_id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(member_ids)
    }

    /// List all member user ids of a community (internal orchestration helper
    /// for realtime fan-out; callers must perform their own authorization when
    /// exposing anything derived from this).
    pub async fn member_ids(&self, community_id: Uuid) -> Result<Vec<Uuid>, CommunitiesError> {
        let ids = sqlx::query_scalar(
            "SELECT user_id FROM community_members WHERE community_id = $1 ORDER BY user_id",
        )
        .bind(community_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(ids)
    }

    /// Fetch a channel by id without authorizing a caller (internal
    /// orchestration helper for message/read/typing checks performed by
    /// `server/api`).
    pub async fn get_channel(
        &self,
        channel_id: Uuid,
    ) -> Result<Option<ChannelRecord>, CommunitiesError> {
        let row = sqlx::query_as::<_, ChannelRow>(&format!("{SELECT_CHANNEL} WHERE id = $1"))
            .bind(channel_id)
            .fetch_optional(&self.pool)
            .await?;
        row.map(ChannelRow::into_record).transpose()
    }

    /// Fetch a user's role in a community, if they are a member (internal
    /// orchestration helper for cross-domain permission checks in
    /// `server/api`).
    pub async fn member_role(
        &self,
        community_id: Uuid,
        user_id: Uuid,
    ) -> Result<Option<Role>, CommunitiesError> {
        fetch_role(&self.pool, community_id, user_id).await
    }

    /// Deduplicated user ids that share at least one community with
    /// `user_id`, always including `user_id` itself (internal orchestration
    /// helper for presence visibility and recipients).
    pub async fn co_member_ids(&self, user_id: Uuid) -> Result<Vec<Uuid>, CommunitiesError> {
        let mut ids: Vec<Uuid> = sqlx::query_scalar(
            "SELECT DISTINCT member.user_id \
             FROM community_members membership \
             JOIN community_members member ON member.community_id = membership.community_id \
             WHERE membership.user_id = $1",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;
        if !ids.contains(&user_id) {
            ids.push(user_id);
        }
        ids.sort_unstable();
        ids.dedup();
        Ok(ids)
    }

    /// Join a community via its invite code as a regular member.
    pub async fn join_community(
        &self,
        actor_id: Uuid,
        invite_code: &str,
    ) -> Result<CommunityRecord, CommunitiesError> {
        let code = validation::normalize_invite_code(invite_code);
        let mut tx = self.pool.begin().await?;
        let community = sqlx::query_as::<_, CommunityRow>(&format!(
            "{SELECT_COMMUNITY} WHERE invite_code = $1 FOR UPDATE"
        ))
        .bind(code.as_str())
        .fetch_optional(&mut *tx)
        .await?;
        let Some(community) = community else {
            tx.rollback().await?;
            return Err(CommunitiesError::NotFound("Invalid invite code".to_owned()));
        };

        if fetch_role(&mut *tx, community.id, actor_id)
            .await?
            .is_some()
        {
            tx.rollback().await?;
            return Err(CommunitiesError::Conflict("Already a member".to_owned()));
        }

        let insert = sqlx::query(
            "INSERT INTO community_members (community_id, user_id, role) \
             VALUES ($1, $2, 'member')",
        )
        .bind(community.id)
        .bind(actor_id)
        .execute(&mut *tx)
        .await;
        match insert {
            Ok(_) => {}
            Err(error) if is_unique_violation(&error) => {
                tx.rollback().await?;
                return Err(CommunitiesError::Conflict("Already a member".to_owned()));
            }
            Err(error) => {
                tx.rollback().await?;
                return Err(error.into());
            }
        }

        tx.commit().await?;
        Ok(community.with_role(Role::Member))
    }

    /// Rotate a community's invite code (owner or admin only). The old code
    /// stops working immediately.
    pub async fn rotate_invite_code(
        &self,
        actor_id: Uuid,
        community_id: Uuid,
    ) -> Result<CommunityRecord, CommunitiesError> {
        let mut attempt = 0;
        loop {
            let mut tx = self.pool.begin().await?;
            let exists: Option<Uuid> =
                sqlx::query_scalar("SELECT id FROM communities WHERE id = $1 FOR UPDATE")
                    .bind(community_id)
                    .fetch_optional(&mut *tx)
                    .await?;
            if exists.is_none() {
                tx.rollback().await?;
                return Err(CommunitiesError::NotFound(NOT_FOUND_COMMUNITY.to_owned()));
            }

            let Some(actor_role) = fetch_role(&mut *tx, community_id, actor_id).await? else {
                tx.rollback().await?;
                return Err(CommunitiesError::NotFound(NOT_FOUND_COMMUNITY.to_owned()));
            };
            if !actor_role.can_view_invite_code() {
                tx.rollback().await?;
                return Err(CommunitiesError::Forbidden(
                    "Only community owners and admins can rotate the invite code".to_owned(),
                ));
            }

            let new_code = validation::generate_invite_code();
            let update = sqlx::query_as::<_, CommunityRow>(
                "UPDATE communities SET invite_code = $2, updated_at = now() \
                 WHERE id = $1 \
                 RETURNING id, name, description, icon_url, owner_id, invite_code, created_at",
            )
            .bind(community_id)
            .bind(new_code.as_str())
            .fetch_one(&mut *tx)
            .await;

            match update {
                Ok(row) => {
                    tx.commit().await?;
                    return Ok(row.with_role(actor_role));
                }
                Err(error)
                    if is_unique_violation(&error) && attempt + 1 < MAX_INVITE_CODE_ATTEMPTS =>
                {
                    attempt += 1;
                    tx.rollback().await?;
                    continue;
                }
                Err(error) => {
                    tx.rollback().await?;
                    return Err(error.into());
                }
            }
        }
    }

    /// List members of a community visible to the caller.
    pub async fn list_members(
        &self,
        actor_id: Uuid,
        community_id: Uuid,
    ) -> Result<Vec<CommunityMemberRecord>, CommunitiesError> {
        if fetch_role(&self.pool, community_id, actor_id)
            .await?
            .is_none()
        {
            return Err(CommunitiesError::NotFound(NOT_FOUND_COMMUNITY.to_owned()));
        }
        let rows = sqlx::query_as::<_, MemberRow>(&format!(
            "{SELECT_MEMBER} WHERE m.community_id = $1 \
             ORDER BY m.joined_at ASC, m.user_id ASC"
        ))
        .bind(community_id)
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(MemberRow::into_record).collect()
    }

    /// Change a member's role, including ownership transfer (owner only).
    pub async fn update_member_role(
        &self,
        actor_id: Uuid,
        community_id: Uuid,
        target_user_id: Uuid,
        new_role: Role,
    ) -> Result<CommunityMemberRecord, CommunitiesError> {
        let mut tx = self.pool.begin().await?;
        let exists: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM communities WHERE id = $1 FOR UPDATE")
                .bind(community_id)
                .fetch_optional(&mut *tx)
                .await?;
        if exists.is_none() {
            tx.rollback().await?;
            return Err(CommunitiesError::NotFound(NOT_FOUND_COMMUNITY.to_owned()));
        }

        let Some(actor_role) = fetch_role(&mut *tx, community_id, actor_id).await? else {
            tx.rollback().await?;
            return Err(CommunitiesError::NotFound(NOT_FOUND_COMMUNITY.to_owned()));
        };
        let Some(target_role) = fetch_role(&mut *tx, community_id, target_user_id).await? else {
            tx.rollback().await?;
            return Err(CommunitiesError::NotFound("Member not found".to_owned()));
        };

        if !actor_role.can_manage_members() {
            tx.rollback().await?;
            return Err(CommunitiesError::Forbidden(
                "Only community owners and admins can change member roles".to_owned(),
            ));
        }

        // Same-role no-op for actors allowed to manage members (including
        // owner/admin targeting themselves with their existing role).
        if target_user_id == actor_id && new_role == target_role {
            let member = fetch_member(&mut *tx, community_id, target_user_id).await?;
            tx.commit().await?;
            return Ok(member);
        }

        if target_user_id == actor_id {
            tx.rollback().await?;
            return match actor_role {
                Role::Owner => Err(CommunitiesError::InvalidInput(
                    "Owner cannot change their own role; transfer ownership instead".to_owned(),
                )),
                Role::Admin => Err(CommunitiesError::Forbidden(
                    "Admins cannot change their own role".to_owned(),
                )),
                Role::Member => Err(CommunitiesError::Forbidden(
                    "Only community owners and admins can change member roles".to_owned(),
                )),
            };
        }

        if !actor_role.can_change_other_role(target_role) {
            tx.rollback().await?;
            return Err(CommunitiesError::Forbidden(
                "Admins cannot modify the community owner".to_owned(),
            ));
        }
        if !actor_role.can_assign_role(new_role) {
            tx.rollback().await?;
            return Err(CommunitiesError::Forbidden(
                "Only the community owner can assign the owner role".to_owned(),
            ));
        }

        if new_role == target_role {
            let member = fetch_member(&mut *tx, community_id, target_user_id).await?;
            tx.commit().await?;
            return Ok(member);
        }

        if new_role == Role::Owner {
            // Ownership transfer: demote the current owner first so the
            // partial unique owner index is never violated, then promote the
            // target and keep communities.owner_id in sync.
            sqlx::query(
                "UPDATE community_members SET role = 'admin' \
                 WHERE community_id = $1 AND user_id = $2",
            )
            .bind(community_id)
            .bind(actor_id)
            .execute(&mut *tx)
            .await?;
            sqlx::query(
                "UPDATE community_members SET role = 'owner' \
                 WHERE community_id = $1 AND user_id = $2",
            )
            .bind(community_id)
            .bind(target_user_id)
            .execute(&mut *tx)
            .await?;
            sqlx::query("UPDATE communities SET owner_id = $2, updated_at = now() WHERE id = $1")
                .bind(community_id)
                .bind(target_user_id)
                .execute(&mut *tx)
                .await?;
        } else {
            sqlx::query(
                "UPDATE community_members SET role = $3 \
                 WHERE community_id = $1 AND user_id = $2",
            )
            .bind(community_id)
            .bind(target_user_id)
            .bind(new_role.as_str())
            .execute(&mut *tx)
            .await?;
        }

        let member = fetch_member(&mut *tx, community_id, target_user_id).await?;
        tx.commit().await?;
        Ok(member)
    }

    /// Leave a community or remove another member (kick).
    pub async fn remove_member(
        &self,
        actor_id: Uuid,
        community_id: Uuid,
        target_user_id: Uuid,
    ) -> Result<(), CommunitiesError> {
        let mut tx = self.pool.begin().await?;
        let exists: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM communities WHERE id = $1 FOR UPDATE")
                .bind(community_id)
                .fetch_optional(&mut *tx)
                .await?;
        if exists.is_none() {
            tx.rollback().await?;
            return Err(CommunitiesError::NotFound(NOT_FOUND_COMMUNITY.to_owned()));
        }

        let Some(actor_role) = fetch_role(&mut *tx, community_id, actor_id).await? else {
            tx.rollback().await?;
            return Err(CommunitiesError::NotFound(NOT_FOUND_COMMUNITY.to_owned()));
        };
        let Some(target_role) = fetch_role(&mut *tx, community_id, target_user_id).await? else {
            tx.rollback().await?;
            return Err(CommunitiesError::NotFound("Member not found".to_owned()));
        };

        if target_user_id == actor_id {
            if actor_role == Role::Owner {
                tx.rollback().await?;
                return Err(CommunitiesError::InvalidInput(
                    "Owner cannot leave; transfer ownership or delete the community".to_owned(),
                ));
            }
        } else if !actor_role.can_kick(target_role) {
            tx.rollback().await?;
            let message = match actor_role {
                Role::Owner => "The community owner cannot be removed",
                Role::Admin => "Admins can only remove members",
                Role::Member => "Members cannot remove other members",
            };
            return Err(CommunitiesError::Forbidden(message.to_owned()));
        }

        sqlx::query("DELETE FROM community_members WHERE community_id = $1 AND user_id = $2")
            .bind(community_id)
            .bind(target_user_id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }

    /// List channels of a community visible to the caller: text channels
    /// first, then voice channels, each by position, creation time, and id.
    pub async fn list_channels(
        &self,
        actor_id: Uuid,
        community_id: Uuid,
    ) -> Result<Vec<ChannelRecord>, CommunitiesError> {
        if fetch_role(&self.pool, community_id, actor_id)
            .await?
            .is_none()
        {
            return Err(CommunitiesError::NotFound(NOT_FOUND_COMMUNITY.to_owned()));
        }
        let rows = sqlx::query_as::<_, ChannelRow>(&format!(
            "{SELECT_CHANNEL} WHERE community_id = $1 \
             ORDER BY CASE kind WHEN 'text' THEN 0 ELSE 1 END ASC, \
             position ASC, created_at ASC, id ASC"
        ))
        .bind(community_id)
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(ChannelRow::into_record).collect()
    }

    /// Create a channel in a community (owner or admin only).
    pub async fn create_channel(
        &self,
        actor_id: Uuid,
        community_id: Uuid,
        input: CreateChannelInput,
    ) -> Result<ChannelRecord, CommunitiesError> {
        let mut tx = self.pool.begin().await?;
        let exists: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM communities WHERE id = $1 FOR UPDATE")
                .bind(community_id)
                .fetch_optional(&mut *tx)
                .await?;
        if exists.is_none() {
            tx.rollback().await?;
            return Err(CommunitiesError::NotFound(NOT_FOUND_COMMUNITY.to_owned()));
        }
        let Some(actor_role) = fetch_role(&mut *tx, community_id, actor_id).await? else {
            tx.rollback().await?;
            return Err(CommunitiesError::NotFound(NOT_FOUND_COMMUNITY.to_owned()));
        };
        if !actor_role.can_manage_channels() {
            tx.rollback().await?;
            return Err(CommunitiesError::Forbidden(
                "Only community owners and admins can manage channels".to_owned(),
            ));
        }

        let validated = (|| -> Result<(String, Option<String>), CommunitiesError> {
            let name = validation::normalize_channel_name(&input.name)?;
            let topic = match input.topic {
                Some(raw) => Some(validation::validate_topic(&raw)?),
                None => None,
            };
            Ok((name, topic))
        })();
        let (name, topic) = match validated {
            Ok(values) => values,
            Err(error) => {
                tx.rollback().await?;
                return Err(error);
            }
        };

        let position = match input.position {
            Some(position) => match validation::validate_position(position) {
                Ok(position) => position,
                Err(error) => {
                    tx.rollback().await?;
                    return Err(error);
                }
            },
            None => {
                let next: i32 = sqlx::query_scalar(
                    "SELECT COALESCE(MAX(position) + 1, 0) FROM channels \
                     WHERE community_id = $1 AND kind = $2",
                )
                .bind(community_id)
                .bind(input.kind.as_str())
                .fetch_one(&mut *tx)
                .await?;
                match validation::validate_position(next) {
                    Ok(position) => position,
                    Err(error) => {
                        tx.rollback().await?;
                        return Err(error);
                    }
                }
            }
        };

        let channel_id = Uuid::now_v7();
        let insert = sqlx::query_as::<_, ChannelRow>(
            "INSERT INTO channels (id, community_id, name, topic, kind, position) \
             VALUES ($1, $2, $3::text::citext, $4, $5, $6) \
             RETURNING id, community_id, name::text AS name, topic, kind, position, created_at",
        )
        .bind(channel_id)
        .bind(community_id)
        .bind(name.as_str())
        .bind(topic.as_deref())
        .bind(input.kind.as_str())
        .bind(position)
        .fetch_one(&mut *tx)
        .await;

        let row = match insert {
            Ok(row) => row,
            Err(error) if is_unique_violation(&error) => {
                tx.rollback().await?;
                return Err(CommunitiesError::Conflict(
                    "A channel with that name already exists".to_owned(),
                ));
            }
            Err(error) => {
                tx.rollback().await?;
                return Err(error.into());
            }
        };

        tx.commit().await?;
        row.into_record()
    }

    /// Update a channel's name/topic/position (owner or admin of the
    /// channel's community).
    pub async fn update_channel(
        &self,
        actor_id: Uuid,
        channel_id: Uuid,
        update: UpdateChannelInput,
    ) -> Result<ChannelRecord, CommunitiesError> {
        let mut tx = self.pool.begin().await?;
        let community_id: Option<Uuid> =
            sqlx::query_scalar("SELECT community_id FROM channels WHERE id = $1")
                .bind(channel_id)
                .fetch_optional(&mut *tx)
                .await?;
        let Some(community_id) = community_id else {
            tx.rollback().await?;
            return Err(CommunitiesError::NotFound(NOT_FOUND_CHANNEL.to_owned()));
        };

        let exists: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM communities WHERE id = $1 FOR UPDATE")
                .bind(community_id)
                .fetch_optional(&mut *tx)
                .await?;
        if exists.is_none() {
            tx.rollback().await?;
            return Err(CommunitiesError::NotFound(NOT_FOUND_CHANNEL.to_owned()));
        }

        let Some(actor_role) = fetch_role(&mut *tx, community_id, actor_id).await? else {
            tx.rollback().await?;
            return Err(CommunitiesError::NotFound(NOT_FOUND_CHANNEL.to_owned()));
        };
        if !actor_role.can_manage_channels() {
            tx.rollback().await?;
            return Err(CommunitiesError::Forbidden(
                "Only community owners and admins can manage channels".to_owned(),
            ));
        }

        let current = sqlx::query_as::<_, ChannelRow>(&format!(
            "{SELECT_CHANNEL} WHERE id = $1 AND community_id = $2 FOR UPDATE"
        ))
        .bind(channel_id)
        .bind(community_id)
        .fetch_optional(&mut *tx)
        .await?;
        let Some(current) = current else {
            tx.rollback().await?;
            return Err(CommunitiesError::NotFound(NOT_FOUND_CHANNEL.to_owned()));
        };

        let validated = (|| -> Result<(String, Option<String>, i32), CommunitiesError> {
            let name = match update.name {
                Some(raw) => validation::normalize_channel_name(&raw)?,
                None => current.name.clone(),
            };
            let topic = match update.topic {
                Some(inner) => match inner {
                    Some(raw) => Some(validation::validate_topic(&raw)?),
                    None => None,
                },
                None => current.topic.clone(),
            };
            let position = match update.position {
                Some(position) => validation::validate_position(position)?,
                None => current.position,
            };
            Ok((name, topic, position))
        })();
        let (name, topic, position) = match validated {
            Ok(values) => values,
            Err(error) => {
                tx.rollback().await?;
                return Err(error);
            }
        };

        let update_result = sqlx::query_as::<_, ChannelRow>(
            "UPDATE channels SET name = $2, topic = $3, position = $4 \
             WHERE id = $1 \
             RETURNING id, community_id, name::text AS name, topic, kind, position, created_at",
        )
        .bind(channel_id)
        .bind(name.as_str())
        .bind(topic.as_deref())
        .bind(position)
        .fetch_one(&mut *tx)
        .await;

        let row = match update_result {
            Ok(row) => row,
            Err(error) if is_unique_violation(&error) => {
                tx.rollback().await?;
                return Err(CommunitiesError::Conflict(
                    "A channel with that name already exists".to_owned(),
                ));
            }
            Err(error) => {
                tx.rollback().await?;
                return Err(error.into());
            }
        };

        tx.commit().await?;
        row.into_record()
    }

    /// Delete a channel (owner or admin of the channel's community).
    ///
    /// Returns the id of the community the channel belonged to (internal
    /// orchestration helper for realtime fan-out).
    pub async fn delete_channel(
        &self,
        actor_id: Uuid,
        channel_id: Uuid,
    ) -> Result<Uuid, CommunitiesError> {
        let mut tx = self.pool.begin().await?;
        let community_id: Option<Uuid> =
            sqlx::query_scalar("SELECT community_id FROM channels WHERE id = $1")
                .bind(channel_id)
                .fetch_optional(&mut *tx)
                .await?;
        let Some(community_id) = community_id else {
            tx.rollback().await?;
            return Err(CommunitiesError::NotFound(NOT_FOUND_CHANNEL.to_owned()));
        };

        let exists: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM communities WHERE id = $1 FOR UPDATE")
                .bind(community_id)
                .fetch_optional(&mut *tx)
                .await?;
        if exists.is_none() {
            tx.rollback().await?;
            return Err(CommunitiesError::NotFound(NOT_FOUND_CHANNEL.to_owned()));
        }

        let Some(actor_role) = fetch_role(&mut *tx, community_id, actor_id).await? else {
            tx.rollback().await?;
            return Err(CommunitiesError::NotFound(NOT_FOUND_CHANNEL.to_owned()));
        };
        if !actor_role.can_manage_channels() {
            tx.rollback().await?;
            return Err(CommunitiesError::Forbidden(
                "Only community owners and admins can manage channels".to_owned(),
            ));
        }

        let deleted = sqlx::query("DELETE FROM channels WHERE id = $1 AND community_id = $2")
            .bind(channel_id)
            .bind(community_id)
            .execute(&mut *tx)
            .await?;
        if deleted.rows_affected() != 1 {
            tx.rollback().await?;
            return Err(CommunitiesError::NotFound(NOT_FOUND_CHANNEL.to_owned()));
        }
        tx.commit().await?;
        Ok(community_id)
    }
}

/// Fetch a member's role within a community, if they are a member.
async fn fetch_role<'e, E>(
    executor: E,
    community_id: Uuid,
    user_id: Uuid,
) -> Result<Option<Role>, CommunitiesError>
where
    E: sqlx::Executor<'e, Database = Postgres>,
{
    let raw: Option<String> = sqlx::query_scalar(
        "SELECT role FROM community_members WHERE community_id = $1 AND user_id = $2",
    )
    .bind(community_id)
    .bind(user_id)
    .fetch_optional(executor)
    .await?;
    raw.map(|value| parse_role(&value)).transpose()
}

async fn fetch_member<'e, E>(
    executor: E,
    community_id: Uuid,
    user_id: Uuid,
) -> Result<CommunityMemberRecord, CommunitiesError>
where
    E: sqlx::Executor<'e, Database = Postgres>,
{
    let row = sqlx::query_as::<_, MemberRow>(&format!(
        "{SELECT_MEMBER} WHERE m.community_id = $1 AND m.user_id = $2"
    ))
    .bind(community_id)
    .bind(user_id)
    .fetch_one(executor)
    .await?;
    row.into_record()
}

fn parse_role(raw: &str) -> Result<Role, CommunitiesError> {
    Role::parse(raw)
        .ok_or_else(|| CommunitiesError::Internal(format!("invalid role in database: {raw}")))
}

fn is_unique_violation(error: &sqlx::Error) -> bool {
    matches!(error, sqlx::Error::Database(db) if db.is_unique_violation())
}
