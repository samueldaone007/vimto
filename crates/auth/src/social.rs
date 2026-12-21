//! Friendships, friend requests, blocks, and user search.
//!
//! Social data lives alongside users in the auth domain. All pair mutations
//! (request send, accept, decline, remove, block, unblock) take a
//! transaction-scoped advisory lock keyed by the canonical user pair before
//! re-reading the row, so concurrent requests for the same pair serialize.

use chrono::{DateTime, Utc};
use sqlx::{PgPool, Postgres, Transaction};
use thiserror::Error;
use uuid::Uuid;

use crate::service::UserProfile;

/// Maximum user-search query length in characters.
pub const SEARCH_QUERY_MAX_CHARS: usize = 64;
/// Maximum number of users returned by search.
pub const SEARCH_RESULT_LIMIT: i64 = 20;

const SELECT_FRIENDSHIP: &str =
    "SELECT id, user_a, user_b, requested_by, status, created_at, updated_at FROM friendships";

const SELECT_PROFILE: &str = "SELECT id, username::text AS username, display_name, \
    avatar_url, bio, created_at, updated_at FROM users";

/// Errors produced by social operations. Mapped to the JSON error envelope by
/// `server/api`.
#[derive(Debug, Error)]
pub enum SocialError {
    /// Input failed validation. Safe to show to clients.
    #[error("{0}")]
    InvalidInput(String),
    /// The caller is authenticated but not permitted to perform the action.
    #[error("{0}")]
    Forbidden(String),
    /// The resource does not exist or is hidden from the caller.
    #[error("{0}")]
    NotFound(String),
    /// The request conflicts with current state (duplicate/reverse request,
    /// already friends, no longer pending).
    #[error("{0}")]
    Conflict(String),
    /// A database operation failed. Details are for server logs only.
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
    /// An internal failure whose details must not be returned to clients.
    #[error("internal error: {0}")]
    Internal(String),
}

/// A pending friend request with both public profiles embedded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FriendRequestRecord {
    pub id: Uuid,
    pub from: UserProfile,
    pub to: UserProfile,
    pub created_at: DateTime<Utc>,
}

/// A friendship row (any status).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SocialFriendshipRecord {
    pub id: Uuid,
    pub user_a: Uuid,
    pub user_b: Uuid,
    pub requested_by: Uuid,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Result of accepting a friend request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcceptOutcome {
    /// The other user (now a friend).
    pub friend: UserProfile,
    /// The updated accepted friendship row.
    pub friendship: SocialFriendshipRecord,
}

/// Result of blocking a user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockOutcome {
    /// The friendship/request row deleted by the block, if any.
    pub removed_friendship: Option<SocialFriendshipRecord>,
}

#[derive(Debug, sqlx::FromRow)]
struct FriendshipRow {
    id: Uuid,
    user_a: Uuid,
    user_b: Uuid,
    requested_by: Uuid,
    status: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<FriendshipRow> for SocialFriendshipRecord {
    fn from(row: FriendshipRow) -> Self {
        Self {
            id: row.id,
            user_a: row.user_a,
            user_b: row.user_b,
            requested_by: row.requested_by,
            status: row.status,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Debug, sqlx::FromRow)]
struct RequestRow {
    id: Uuid,
    requested_by: Uuid,
    created_at: DateTime<Utc>,
    from_id: Uuid,
    from_username: String,
    from_display_name: String,
    from_avatar_url: Option<String>,
    from_bio: Option<String>,
    from_created_at: DateTime<Utc>,
    from_updated_at: DateTime<Utc>,
    to_id: Uuid,
    to_username: String,
    to_display_name: String,
    to_avatar_url: Option<String>,
    to_bio: Option<String>,
    to_created_at: DateTime<Utc>,
    to_updated_at: DateTime<Utc>,
}

impl RequestRow {
    fn into_record(self) -> FriendRequestRecord {
        FriendRequestRecord {
            id: self.id,
            from: UserProfile {
                id: self.from_id,
                username: self.from_username,
                display_name: self.from_display_name,
                avatar_url: self.from_avatar_url,
                bio: self.from_bio,
                created_at: self.from_created_at,
                updated_at: self.from_updated_at,
            },
            to: UserProfile {
                id: self.to_id,
                username: self.to_username,
                display_name: self.to_display_name,
                avatar_url: self.to_avatar_url,
                bio: self.to_bio,
                created_at: self.to_created_at,
                updated_at: self.to_updated_at,
            },
            created_at: self.created_at,
        }
    }
}

/// Canonical ordering of a user pair: `(min, max)` by UUID value.
pub fn canonical_pair(first: Uuid, second: Uuid) -> (Uuid, Uuid) {
    if first <= second {
        (first, second)
    } else {
        (second, first)
    }
}

/// Stable advisory-lock key string for a canonical user pair
/// (`"<user_a>:<user_b>"`, matching PostgreSQL's `uuid::text` format).
pub fn pair_lock_key(first: Uuid, second: Uuid) -> String {
    let (user_a, user_b) = canonical_pair(first, second);
    format!("{user_a}:{user_b}")
}

/// Escape `\`, `%`, and `_` so user input is matched literally inside an
/// `ILIKE ... ESCAPE '\'` pattern.
pub fn escape_like_pattern(term: &str) -> String {
    let mut escaped = String::with_capacity(term.len());
    for ch in term.chars() {
        if matches!(ch, '\\' | '%' | '_') {
            escaped.push('\\');
        }
        escaped.push(ch);
    }
    escaped
}

/// Trim and validate a user-search query (required, 1–64 characters).
pub fn validate_search_query(raw: &str) -> Result<String, SocialError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(SocialError::InvalidInput(
            "Search query is required".to_owned(),
        ));
    }
    if trimmed.chars().count() > SEARCH_QUERY_MAX_CHARS {
        return Err(SocialError::InvalidInput(format!(
            "Search query must be at most {SEARCH_QUERY_MAX_CHARS} characters long"
        )));
    }
    Ok(trimmed.to_owned())
}

/// What to do with a friend request given the existing friendship row (if
/// any) for the canonical pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FriendRequestAction {
    /// No row exists; insert a new pending request.
    InsertNew,
    /// A declined row exists; re-open it for the caller.
    ReopenDeclined,
}

/// Classify a `POST /v1/friends/requests` attempt against the existing row.
///
/// `existing` is `Some((requested_by, status))` when a row already exists for
/// the pair. Duplicate/reverse pending requests and existing accepted
/// friendships are conflicts; declined rows are re-opened.
pub fn classify_friend_request(
    existing: Option<(Uuid, &str)>,
    caller_id: Uuid,
) -> Result<FriendRequestAction, SocialError> {
    match existing {
        None => Ok(FriendRequestAction::InsertNew),
        Some((_, "declined")) => Ok(FriendRequestAction::ReopenDeclined),
        Some((requested_by, "pending")) if requested_by == caller_id => Err(SocialError::Conflict(
            "Friend request already sent".to_owned(),
        )),
        Some((_, "pending")) => Err(SocialError::Conflict(
            "This user already sent you a friend request".to_owned(),
        )),
        Some((_, "accepted")) => Err(SocialError::Conflict("Already friends".to_owned())),
        Some((_, other)) => Err(SocialError::Internal(format!(
            "invalid friendship status in database: {other}"
        ))),
    }
}

/// Friendships, blocks, and user search domain service.
#[derive(Debug, Clone)]
pub struct SocialService {
    pool: PgPool,
}

impl SocialService {
    /// Create the service from a PostgreSQL pool.
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Send a friend request from `actor_id` to `target_id`.
    pub async fn send_friend_request(
        &self,
        actor_id: Uuid,
        target_id: Uuid,
    ) -> Result<FriendRequestRecord, SocialError> {
        if actor_id == target_id {
            return Err(SocialError::InvalidInput("Cannot add yourself".to_owned()));
        }
        let (user_a, user_b) = canonical_pair(actor_id, target_id);
        let mut tx = self.pool.begin().await?;
        lock_pair(&mut tx, user_a, user_b).await?;

        let Some(target_profile) = fetch_profile(&mut *tx, target_id).await? else {
            tx.rollback().await?;
            return Err(SocialError::NotFound("User not found".to_owned()));
        };
        if pair_blocked(&mut tx, user_a, user_b).await? {
            tx.rollback().await?;
            return Err(SocialError::Forbidden(
                "Cannot send a friend request to this user".to_owned(),
            ));
        }

        let existing = sqlx::query_as::<_, FriendshipRow>(&format!(
            "{SELECT_FRIENDSHIP} WHERE user_a = $1 AND user_b = $2 FOR UPDATE"
        ))
        .bind(user_a)
        .bind(user_b)
        .fetch_optional(&mut *tx)
        .await?;

        let action = match classify_friend_request(
            existing
                .as_ref()
                .map(|row| (row.requested_by, row.status.as_str())),
            actor_id,
        ) {
            Ok(action) => action,
            Err(error) => {
                tx.rollback().await?;
                return Err(error);
            }
        };

        let (request_id, created_at) = match action {
            FriendRequestAction::InsertNew => {
                let id = Uuid::now_v7();
                let row = sqlx::query_as::<_, FriendshipRow>(
                    "INSERT INTO friendships (id, user_a, user_b, requested_by, status) \
                     VALUES ($1, $2, $3, $4, 'pending') \
                     RETURNING id, user_a, user_b, requested_by, status, created_at, updated_at",
                )
                .bind(id)
                .bind(user_a)
                .bind(user_b)
                .bind(actor_id)
                .fetch_one(&mut *tx)
                .await?;
                (row.id, row.created_at)
            }
            FriendRequestAction::ReopenDeclined => {
                let Some(existing_row) = existing else {
                    tx.rollback().await?;
                    return Err(SocialError::Internal(
                        "declined friendship row missing during reopen".to_owned(),
                    ));
                };
                let row = sqlx::query_as::<_, FriendshipRow>(
                    "UPDATE friendships \
                     SET status = 'pending', requested_by = $2, updated_at = now() \
                     WHERE id = $1 \
                     RETURNING id, user_a, user_b, requested_by, status, created_at, updated_at",
                )
                .bind(existing_row.id)
                .bind(actor_id)
                .fetch_one(&mut *tx)
                .await?;
                (row.id, row.created_at)
            }
        };

        let Some(actor_profile) = fetch_profile(&mut *tx, actor_id).await? else {
            tx.rollback().await?;
            return Err(SocialError::Internal(
                "caller profile missing while building friend request".to_owned(),
            ));
        };
        tx.commit().await?;
        Ok(FriendRequestRecord {
            id: request_id,
            from: actor_profile,
            to: target_profile,
            created_at,
        })
    }

    /// Accepted friends of `actor_id`, ordered by username (citext).
    pub async fn list_friends(&self, actor_id: Uuid) -> Result<Vec<UserProfile>, SocialError> {
        let rows = sqlx::query_as::<_, UserProfile>(
            "SELECT u.id, u.username::text AS username, u.display_name, u.avatar_url, \
                    u.bio, u.created_at, u.updated_at \
             FROM friendships f \
             JOIN users u ON u.id = CASE WHEN f.user_a = $1 THEN f.user_b ELSE f.user_a END \
             WHERE f.status = 'accepted' AND (f.user_a = $1 OR f.user_b = $1) \
             ORDER BY u.username ASC",
        )
        .bind(actor_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    /// Whether `user_a` and `user_b` have an accepted friendship (either
    /// direction). Internal orchestration helper for 1:1 call preconditions.
    pub async fn are_friends(&self, user_a: Uuid, user_b: Uuid) -> Result<bool, SocialError> {
        if user_a == user_b {
            return Ok(false);
        }
        let (low, high) = canonical_pair(user_a, user_b);
        let exists = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM friendships \
             WHERE user_a = $1 AND user_b = $2 AND status = 'accepted')",
        )
        .bind(low)
        .bind(high)
        .fetch_one(&self.pool)
        .await?;
        Ok(exists)
    }

    /// Whether a block exists in either direction between `user_a` and
    /// `user_b`. Internal orchestration helper for 1:1 call preconditions.
    pub async fn is_blocked_between(
        &self,
        user_a: Uuid,
        user_b: Uuid,
    ) -> Result<bool, SocialError> {
        if user_a == user_b {
            return Ok(false);
        }
        let exists = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM user_blocks \
             WHERE (blocker_id = $1 AND blocked_id = $2) \
                OR (blocker_id = $2 AND blocked_id = $1))",
        )
        .bind(user_a)
        .bind(user_b)
        .fetch_one(&self.pool)
        .await?;
        Ok(exists)
    }

    /// Users that `actor_id` has blocked (own blocks only), ordered
    /// `username ASC` (citext).
    pub async fn blocked_users(&self, actor_id: Uuid) -> Result<Vec<UserProfile>, SocialError> {
        let rows = sqlx::query_as::<_, UserProfile>(
            "SELECT u.id, u.username::text AS username, u.display_name, u.avatar_url, \
                    u.bio, u.created_at, u.updated_at \
             FROM user_blocks b \
             JOIN users u ON u.id = b.blocked_id \
             WHERE b.blocker_id = $1 \
             ORDER BY u.username ASC",
        )
        .bind(actor_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    /// Pending friend requests for `actor_id`: `(incoming, outgoing)`.
    pub async fn list_friend_requests(
        &self,
        actor_id: Uuid,
    ) -> Result<(Vec<FriendRequestRecord>, Vec<FriendRequestRecord>), SocialError> {
        let rows = sqlx::query_as::<_, RequestRow>(
            "SELECT f.id, f.requested_by, f.created_at, \
                    fu.id AS from_id, fu.username::text AS from_username, \
                    fu.display_name AS from_display_name, fu.avatar_url AS from_avatar_url, \
                    fu.bio AS from_bio, fu.created_at AS from_created_at, \
                    fu.updated_at AS from_updated_at, \
                    tu.id AS to_id, tu.username::text AS to_username, \
                    tu.display_name AS to_display_name, tu.avatar_url AS to_avatar_url, \
                    tu.bio AS to_bio, tu.created_at AS to_created_at, \
                    tu.updated_at AS to_updated_at \
             FROM friendships f \
             JOIN users fu ON fu.id = f.requested_by \
             JOIN users tu ON tu.id = CASE WHEN f.requested_by = f.user_a THEN f.user_b ELSE f.user_a END \
             WHERE f.status = 'pending' AND (f.user_a = $1 OR f.user_b = $1) \
             ORDER BY f.created_at DESC, f.id DESC",
        )
        .bind(actor_id)
        .fetch_all(&self.pool)
        .await?;

        let mut incoming = Vec::new();
        let mut outgoing = Vec::new();
        for row in rows {
            let is_outgoing = row.requested_by == actor_id;
            let record = row.into_record();
            if is_outgoing {
                outgoing.push(record);
            } else {
                incoming.push(record);
            }
        }
        Ok((incoming, outgoing))
    }

    /// Accept a pending friend request as its recipient.
    pub async fn accept_friend_request(
        &self,
        actor_id: Uuid,
        request_id: Uuid,
    ) -> Result<AcceptOutcome, SocialError> {
        let Some(pre) =
            sqlx::query_as::<_, FriendshipRow>(&format!("{SELECT_FRIENDSHIP} WHERE id = $1"))
                .bind(request_id)
                .fetch_optional(&self.pool)
                .await?
        else {
            return Err(SocialError::NotFound("Friend request not found".to_owned()));
        };

        let mut tx = self.pool.begin().await?;
        lock_pair(&mut tx, pre.user_a, pre.user_b).await?;
        let row = sqlx::query_as::<_, FriendshipRow>(&format!(
            "{SELECT_FRIENDSHIP} WHERE id = $1 FOR UPDATE"
        ))
        .bind(request_id)
        .fetch_optional(&mut *tx)
        .await?;
        let Some(row) = row else {
            tx.rollback().await?;
            return Err(SocialError::NotFound("Friend request not found".to_owned()));
        };

        if actor_id != row.user_a && actor_id != row.user_b {
            tx.rollback().await?;
            return Err(SocialError::NotFound("Friend request not found".to_owned()));
        }
        if actor_id == row.requested_by {
            tx.rollback().await?;
            return Err(SocialError::Forbidden(
                "Only the recipient can respond to a friend request".to_owned(),
            ));
        }
        if row.status != "pending" {
            tx.rollback().await?;
            return Err(SocialError::Conflict(
                "Friend request is no longer pending".to_owned(),
            ));
        }
        if pair_blocked(&mut tx, row.user_a, row.user_b).await? {
            tx.rollback().await?;
            return Err(SocialError::Forbidden(
                "Cannot accept this request".to_owned(),
            ));
        }

        let updated = sqlx::query_as::<_, FriendshipRow>(
            "UPDATE friendships SET status = 'accepted', updated_at = now() \
             WHERE id = $1 \
             RETURNING id, user_a, user_b, requested_by, status, created_at, updated_at",
        )
        .bind(request_id)
        .fetch_one(&mut *tx)
        .await?;

        let other_id = if row.user_a == actor_id {
            row.user_b
        } else {
            row.user_a
        };
        let Some(friend) = fetch_profile(&mut *tx, other_id).await? else {
            tx.rollback().await?;
            return Err(SocialError::Internal(
                "friend profile missing while accepting request".to_owned(),
            ));
        };
        tx.commit().await?;
        Ok(AcceptOutcome {
            friend,
            friendship: updated.into(),
        })
    }

    /// Decline a pending friend request as its recipient. Returns the
    /// declined friendship row for the `friendship.removed` event.
    pub async fn decline_friend_request(
        &self,
        actor_id: Uuid,
        request_id: Uuid,
    ) -> Result<SocialFriendshipRecord, SocialError> {
        let Some(pre) =
            sqlx::query_as::<_, FriendshipRow>(&format!("{SELECT_FRIENDSHIP} WHERE id = $1"))
                .bind(request_id)
                .fetch_optional(&self.pool)
                .await?
        else {
            return Err(SocialError::NotFound("Friend request not found".to_owned()));
        };

        let mut tx = self.pool.begin().await?;
        lock_pair(&mut tx, pre.user_a, pre.user_b).await?;
        let row = sqlx::query_as::<_, FriendshipRow>(&format!(
            "{SELECT_FRIENDSHIP} WHERE id = $1 FOR UPDATE"
        ))
        .bind(request_id)
        .fetch_optional(&mut *tx)
        .await?;
        let Some(row) = row else {
            tx.rollback().await?;
            return Err(SocialError::NotFound("Friend request not found".to_owned()));
        };

        if actor_id != row.user_a && actor_id != row.user_b {
            tx.rollback().await?;
            return Err(SocialError::NotFound("Friend request not found".to_owned()));
        }
        if actor_id == row.requested_by {
            tx.rollback().await?;
            return Err(SocialError::Forbidden(
                "Only the recipient can respond to a friend request".to_owned(),
            ));
        }
        if row.status != "pending" {
            tx.rollback().await?;
            return Err(SocialError::Conflict(
                "Friend request is no longer pending".to_owned(),
            ));
        }

        let updated = sqlx::query_as::<_, FriendshipRow>(
            "UPDATE friendships SET status = 'declined', updated_at = now() \
             WHERE id = $1 \
             RETURNING id, user_a, user_b, requested_by, status, created_at, updated_at",
        )
        .bind(request_id)
        .fetch_one(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(updated.into())
    }

    /// Remove an accepted friendship (hard delete). Returns the deleted row
    /// for the `friendship.removed` event.
    pub async fn remove_friend(
        &self,
        actor_id: Uuid,
        target_id: Uuid,
    ) -> Result<SocialFriendshipRecord, SocialError> {
        if actor_id == target_id {
            return Err(SocialError::InvalidInput("Invalid user ID".to_owned()));
        }
        let (user_a, user_b) = canonical_pair(actor_id, target_id);
        let mut tx = self.pool.begin().await?;
        lock_pair(&mut tx, user_a, user_b).await?;

        let row = sqlx::query_as::<_, FriendshipRow>(&format!(
            "{SELECT_FRIENDSHIP} \
             WHERE user_a = $1 AND user_b = $2 AND status = 'accepted' FOR UPDATE"
        ))
        .bind(user_a)
        .bind(user_b)
        .fetch_optional(&mut *tx)
        .await?;
        let Some(row) = row else {
            tx.rollback().await?;
            return Err(SocialError::NotFound("Friendship not found".to_owned()));
        };

        sqlx::query("DELETE FROM friendships WHERE id = $1")
            .bind(row.id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(row.into())
    }

    /// Block `target_id`. Idempotent. Atomically removes any friendship or
    /// pending/declined request row between the pair and returns it so the
    /// caller can publish `friendship.removed`.
    pub async fn block_user(
        &self,
        actor_id: Uuid,
        target_id: Uuid,
    ) -> Result<BlockOutcome, SocialError> {
        if actor_id == target_id {
            return Err(SocialError::InvalidInput(
                "Cannot block yourself".to_owned(),
            ));
        }
        let (user_a, user_b) = canonical_pair(actor_id, target_id);
        let mut tx = self.pool.begin().await?;
        lock_pair(&mut tx, user_a, user_b).await?;

        if fetch_profile(&mut *tx, target_id).await?.is_none() {
            tx.rollback().await?;
            return Err(SocialError::NotFound("User not found".to_owned()));
        }

        sqlx::query(
            "INSERT INTO user_blocks (blocker_id, blocked_id) VALUES ($1, $2) \
             ON CONFLICT (blocker_id, blocked_id) DO NOTHING",
        )
        .bind(actor_id)
        .bind(target_id)
        .execute(&mut *tx)
        .await?;

        let existing = sqlx::query_as::<_, FriendshipRow>(&format!(
            "{SELECT_FRIENDSHIP} WHERE user_a = $1 AND user_b = $2 FOR UPDATE"
        ))
        .bind(user_a)
        .bind(user_b)
        .fetch_optional(&mut *tx)
        .await?;
        let removed_friendship = if let Some(row) = existing {
            sqlx::query("DELETE FROM friendships WHERE id = $1")
                .bind(row.id)
                .execute(&mut *tx)
                .await?;
            Some(row.into())
        } else {
            None
        };

        tx.commit().await?;
        Ok(BlockOutcome { removed_friendship })
    }

    /// Unblock `target_id`. Idempotent.
    pub async fn unblock_user(&self, actor_id: Uuid, target_id: Uuid) -> Result<(), SocialError> {
        if actor_id == target_id {
            return Err(SocialError::InvalidInput(
                "Cannot unblock yourself".to_owned(),
            ));
        }
        let (user_a, user_b) = canonical_pair(actor_id, target_id);
        let mut tx = self.pool.begin().await?;
        lock_pair(&mut tx, user_a, user_b).await?;

        if fetch_profile(&mut *tx, target_id).await?.is_none() {
            tx.rollback().await?;
            return Err(SocialError::NotFound("User not found".to_owned()));
        }

        sqlx::query("DELETE FROM user_blocks WHERE blocker_id = $1 AND blocked_id = $2")
            .bind(actor_id)
            .bind(target_id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Search users by username or display name (case-insensitive substring
    /// match, wildcards treated literally), excluding the caller and any user
    /// with a block relationship in either direction. Prefix username matches
    /// sort first, then username ascending; at most 20 results.
    pub async fn search_users(
        &self,
        actor_id: Uuid,
        raw_query: &str,
    ) -> Result<Vec<UserProfile>, SocialError> {
        let trimmed = validate_search_query(raw_query)?;
        let escaped = escape_like_pattern(&trimmed);
        let contains_pattern = format!("%{escaped}%");
        let prefix_pattern = format!("{escaped}%");

        let rows = sqlx::query_as::<_, UserProfile>(&format!(
            "SELECT u.id, u.username::text AS username, u.display_name, u.avatar_url, \
                    u.bio, u.created_at, u.updated_at \
             FROM users u \
             WHERE u.id <> $3 \
               AND (u.username::text ILIKE $1 ESCAPE '\\' \
                    OR u.display_name ILIKE $1 ESCAPE '\\') \
               AND NOT EXISTS ( \
                   SELECT 1 FROM user_blocks b \
                   WHERE (b.blocker_id = $3 AND b.blocked_id = u.id) \
                      OR (b.blocker_id = u.id AND b.blocked_id = $3) \
               ) \
             ORDER BY CASE WHEN u.username::text ILIKE $2 ESCAPE '\\' THEN 0 ELSE 1 END ASC, \
                      u.username ASC \
             LIMIT {SEARCH_RESULT_LIMIT}"
        ))
        .bind(contains_pattern.as_str())
        .bind(prefix_pattern.as_str())
        .bind(actor_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }
}

/// Acquire the transaction-scoped advisory lock for a canonical user pair.
async fn lock_pair(
    tx: &mut Transaction<'_, Postgres>,
    user_a: Uuid,
    user_b: Uuid,
) -> Result<(), SocialError> {
    let key = pair_lock_key(user_a, user_b);
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext('vimto:friendship'), hashtext($1))")
        .bind(key.as_str())
        .execute(&mut **tx)
        .await?;
    Ok(())
}

/// Whether either user has blocked the other.
async fn pair_blocked(
    tx: &mut Transaction<'_, Postgres>,
    user_a: Uuid,
    user_b: Uuid,
) -> Result<bool, SocialError> {
    let blocked: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM user_blocks \
         WHERE (blocker_id = $1 AND blocked_id = $2) \
            OR (blocker_id = $2 AND blocked_id = $1))",
    )
    .bind(user_a)
    .bind(user_b)
    .fetch_one(&mut **tx)
    .await?;
    Ok(blocked)
}

async fn fetch_profile<'e, E>(
    executor: E,
    user_id: Uuid,
) -> Result<Option<UserProfile>, SocialError>
where
    E: sqlx::Executor<'e, Database = Postgres>,
{
    let profile = sqlx::query_as::<_, UserProfile>(&format!("{SELECT_PROFILE} WHERE id = $1"))
        .bind(user_id)
        .fetch_optional(executor)
        .await?;
    Ok(profile)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_pair_orders_by_uuid_value() {
        let lower = Uuid::from_u128(1);
        let upper = Uuid::from_u128(2);
        assert_eq!(canonical_pair(lower, upper), (lower, upper));
        assert_eq!(canonical_pair(upper, lower), (lower, upper));
        assert_eq!(canonical_pair(lower, lower), (lower, lower));

        let a = Uuid::parse_str("0190f0f0-0000-7000-8000-000000000001").unwrap();
        let b = Uuid::parse_str("0190f0f0-0000-7000-9000-000000000000").unwrap();
        let expected = if a <= b { (a, b) } else { (b, a) };
        assert_eq!(canonical_pair(b, a), expected);
        assert_eq!(canonical_pair(a, b), expected);
    }

    #[test]
    fn pair_lock_key_is_canonical_stable_and_matches_postgres_text_format() {
        let lower = Uuid::from_u128(0x11);
        let upper = Uuid::from_u128(0x22);
        let key_ab = pair_lock_key(lower, upper);
        let key_ba = pair_lock_key(upper, lower);
        assert_eq!(key_ab, key_ba);
        assert_eq!(key_ab, format!("{lower}:{upper}"));
        assert_eq!(key_ab, key_ab.to_lowercase());
        assert_eq!(key_ab.matches(':').count(), 1);
        assert_eq!(key_ab.len(), 36 + 1 + 36);
    }

    #[test]
    fn like_pattern_escaping_treats_wildcards_and_backslash_literally() {
        assert_eq!(escape_like_pattern("plain"), "plain");
        assert_eq!(escape_like_pattern(""), "");
        assert_eq!(escape_like_pattern("100%"), r"100\%");
        assert_eq!(escape_like_pattern("a_b"), r"a\_b");
        assert_eq!(escape_like_pattern(r"back\slash"), r"back\\slash");
        assert_eq!(escape_like_pattern(r"%_\\"), r"\%\_\\\\");
        assert_eq!(escape_like_pattern("é_%"), r"é\_\%");

        // The escaped term is used inside `%...%` / `...%` patterns.
        let contains = format!("%{}%", escape_like_pattern("50%_off"));
        assert_eq!(contains, r"%50\%\_off%");
        let prefix = format!("{}%", escape_like_pattern("a%b"));
        assert_eq!(prefix, r"a\%b%");
    }

    #[test]
    fn friend_request_transition_table() {
        let caller = Uuid::from_u128(1);
        let other = Uuid::from_u128(2);

        assert_eq!(
            classify_friend_request(None, caller).unwrap(),
            FriendRequestAction::InsertNew
        );
        assert_eq!(
            classify_friend_request(Some((caller, "declined")), caller).unwrap(),
            FriendRequestAction::ReopenDeclined
        );
        assert_eq!(
            classify_friend_request(Some((other, "declined")), caller).unwrap(),
            FriendRequestAction::ReopenDeclined
        );

        // Duplicate outgoing pending request.
        assert!(matches!(
            classify_friend_request(Some((caller, "pending")), caller),
            Err(SocialError::Conflict(message)) if message == "Friend request already sent"
        ));
        // Reverse pending request (other user already sent it to caller).
        assert!(matches!(
            classify_friend_request(Some((other, "pending")), caller),
            Err(SocialError::Conflict(message))
                if message == "This user already sent you a friend request"
        ));
        // Already friends.
        assert!(matches!(
            classify_friend_request(Some((caller, "accepted")), caller),
            Err(SocialError::Conflict(message)) if message == "Already friends"
        ));
        assert!(matches!(
            classify_friend_request(Some((other, "accepted")), caller),
            Err(SocialError::Conflict(message)) if message == "Already friends"
        ));
        // Unknown status is an internal error, never a silent transition.
        assert!(matches!(
            classify_friend_request(Some((caller, "blocked")), caller),
            Err(SocialError::Internal(_))
        ));
    }

    #[test]
    fn search_query_is_trimmed_and_bounded() {
        assert_eq!(validate_search_query("  ada  ").unwrap(), "ada");
        assert_eq!(
            validate_search_query(&"a".repeat(SEARCH_QUERY_MAX_CHARS)).unwrap(),
            "a".repeat(SEARCH_QUERY_MAX_CHARS)
        );
        for bad in ["", "   ", "\n\t", &"a".repeat(SEARCH_QUERY_MAX_CHARS + 1)] {
            assert!(
                matches!(
                    validate_search_query(bad),
                    Err(SocialError::InvalidInput(_))
                ),
                "query {bad:?} should be rejected"
            );
        }
        // Multi-byte characters are counted as characters, not bytes.
        let multibyte_64 = "é".repeat(SEARCH_QUERY_MAX_CHARS);
        assert_eq!(multibyte_64.len(), 128);
        assert!(validate_search_query(&multibyte_64).is_ok());
        assert!(validate_search_query(&"é".repeat(SEARCH_QUERY_MAX_CHARS + 1)).is_err());
    }
}
