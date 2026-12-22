//! Friends-only 1:1 direct conversations, messages, and read markers.

use chrono::{DateTime, Utc};
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::error::MessagingError;
use crate::models::{ListOptions, MessageAuthor};
use crate::validation;

const SELECT_DM_MESSAGE_WITH_AUTHOR: &str = "SELECT m.id, m.conversation_id, m.author_id, m.content, m.created_at, m.edited_at, \
     m.deleted_at, u.username::text AS author_username, u.display_name AS author_display_name, \
     u.avatar_url AS author_avatar_url, u.bio AS author_bio, u.created_at AS author_created_at \
     FROM direct_messages m JOIN users u ON u.id = m.author_id";

const SELECT_DM_CONVERSATION: &str = "SELECT c.id, c.user_a, c.user_b, c.created_at, c.last_message_at, \
     u.id AS peer_id, u.username::text AS peer_username, u.display_name AS peer_display_name, \
     u.avatar_url AS peer_avatar_url, u.bio AS peer_bio, u.created_at AS peer_created_at, \
     r.last_read_message_id AS last_read_message_id \
     FROM direct_conversations c \
     JOIN users u ON u.id = CASE WHEN c.user_a = $1 THEN c.user_b ELSE c.user_a END \
     LEFT JOIN direct_reads r ON r.conversation_id = c.id AND r.user_id = $1";

/// Canonical ordering for a direct conversation's participant pair.
pub fn canonical_dm_pair(first: Uuid, second: Uuid) -> (Uuid, Uuid) {
    if first <= second {
        (first, second)
    } else {
        (second, first)
    }
}

/// Stable advisory-lock key for a canonical pair.
pub fn dm_pair_lock_key(first: Uuid, second: Uuid) -> String {
    let (user_a, user_b) = canonical_dm_pair(first, second);
    format!("{user_a}:{user_b}")
}

/// A direct message joined with its author snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectMessageRecord {
    pub id: Uuid,
    pub conversation_id: Uuid,
    pub author_id: Uuid,
    pub author: MessageAuthor,
    pub content: Option<String>,
    pub created_at: DateTime<Utc>,
    pub edited_at: Option<DateTime<Utc>>,
    pub deleted_at: Option<DateTime<Utc>>,
}

/// A direct conversation as seen by one participant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectConversationRecord {
    pub id: Uuid,
    pub user_a: Uuid,
    pub user_b: Uuid,
    pub created_at: DateTime<Utc>,
    pub last_message_at: Option<DateTime<Utc>>,
    pub peer: MessageAuthor,
    pub last_message: Option<DirectMessageRecord>,
    pub last_read_message_id: Option<Uuid>,
    pub unread_count: u32,
}

/// Per-user direct conversation read marker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectReadRecord {
    pub conversation_id: Uuid,
    pub last_read_message_id: Uuid,
    pub updated_at: DateTime<Utc>,
}

/// A page of direct message history, newest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectMessagePage {
    pub messages: Vec<DirectMessageRecord>,
    pub next_before: Option<Uuid>,
}

/// Tombstone delete outcome (`newly_deleted` drives event emission).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectDeleteOutcome {
    pub message: DirectMessageRecord,
    pub newly_deleted: bool,
}

#[derive(Debug, sqlx::FromRow)]
struct DirectMessageRow {
    id: Uuid,
    conversation_id: Uuid,
    author_id: Uuid,
    content: String,
    created_at: DateTime<Utc>,
    edited_at: Option<DateTime<Utc>>,
    deleted_at: Option<DateTime<Utc>>,
    author_username: String,
    author_display_name: String,
    author_avatar_url: Option<String>,
    author_bio: Option<String>,
    author_created_at: DateTime<Utc>,
}

impl DirectMessageRow {
    fn into_record(self) -> DirectMessageRecord {
        let content = if self.deleted_at.is_some() {
            None
        } else {
            Some(self.content)
        };
        DirectMessageRecord {
            id: self.id,
            conversation_id: self.conversation_id,
            author_id: self.author_id,
            author: MessageAuthor {
                id: self.author_id,
                username: self.author_username,
                display_name: self.author_display_name,
                avatar_url: self.author_avatar_url,
                bio: self.author_bio,
                created_at: self.author_created_at,
            },
            content,
            created_at: self.created_at,
            edited_at: self.edited_at,
            deleted_at: self.deleted_at,
        }
    }
}

#[derive(Debug, sqlx::FromRow)]
struct DirectConversationRow {
    id: Uuid,
    user_a: Uuid,
    user_b: Uuid,
    created_at: DateTime<Utc>,
    last_message_at: Option<DateTime<Utc>>,
    peer_id: Uuid,
    peer_username: String,
    peer_display_name: String,
    peer_avatar_url: Option<String>,
    peer_bio: Option<String>,
    peer_created_at: DateTime<Utc>,
    last_read_message_id: Option<Uuid>,
}

#[derive(Debug, sqlx::FromRow)]
struct DirectReadRow {
    conversation_id: Uuid,
    last_read_message_id: Uuid,
    updated_at: DateTime<Utc>,
}

impl DirectReadRow {
    fn into_record(self) -> DirectReadRecord {
        DirectReadRecord {
            conversation_id: self.conversation_id,
            last_read_message_id: self.last_read_message_id,
            updated_at: self.updated_at,
        }
    }
}

/// Direct message persistence service.
#[derive(Debug, Clone)]
pub struct DirectService {
    pool: PgPool,
}

impl DirectService {
    /// Create the service from a PostgreSQL pool.
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn lock_pair(
        tx: &mut Transaction<'_, Postgres>,
        user_a: Uuid,
        user_b: Uuid,
    ) -> Result<(), MessagingError> {
        let key = dm_pair_lock_key(user_a, user_b);
        sqlx::query(
            "SELECT pg_advisory_xact_lock(hashtext('vimto:direct_conversation'), hashtext($1))",
        )
        .bind(key.as_str())
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    async fn hydrate_conversation(
        &self,
        row: DirectConversationRow,
    ) -> Result<DirectConversationRecord, MessagingError> {
        let last_message = sqlx::query_as::<_, DirectMessageRow>(&format!(
            "{SELECT_DM_MESSAGE_WITH_AUTHOR} WHERE m.conversation_id = $1 \
             ORDER BY m.id DESC LIMIT 1"
        ))
        .bind(row.id)
        .fetch_optional(&self.pool)
        .await?
        .map(DirectMessageRow::into_record);

        let unread: i64 = match row.last_read_message_id {
            Some(last_read) => {
                sqlx::query_scalar(
                    "SELECT count(*) FROM direct_messages \
                     WHERE conversation_id = $1 AND author_id = $2 \
                       AND deleted_at IS NULL AND id > $3",
                )
                .bind(row.id)
                .bind(row.peer_id)
                .bind(last_read)
                .fetch_one(&self.pool)
                .await?
            }
            None => {
                sqlx::query_scalar(
                    "SELECT count(*) FROM direct_messages \
                     WHERE conversation_id = $1 AND author_id = $2 AND deleted_at IS NULL",
                )
                .bind(row.id)
                .bind(row.peer_id)
                .fetch_one(&self.pool)
                .await?
            }
        };
        Ok(DirectConversationRecord {
            id: row.id,
            user_a: row.user_a,
            user_b: row.user_b,
            created_at: row.created_at,
            last_message_at: row.last_message_at,
            peer: MessageAuthor {
                id: row.peer_id,
                username: row.peer_username,
                display_name: row.peer_display_name,
                avatar_url: row.peer_avatar_url,
                bio: row.peer_bio,
                created_at: row.peer_created_at,
            },
            last_message,
            last_read_message_id: row.last_read_message_id,
            unread_count: u32::try_from(unread).unwrap_or(u32::MAX),
        })
    }

    async fn fetch_conversation(
        &self,
        user_id: Uuid,
        conversation_id: Uuid,
    ) -> Result<Option<DirectConversationRecord>, MessagingError> {
        let row = sqlx::query_as::<_, DirectConversationRow>(&format!(
            "{SELECT_DM_CONVERSATION} WHERE (c.user_a = $1 OR c.user_b = $1) AND c.id = $2"
        ))
        .bind(user_id)
        .bind(conversation_id)
        .fetch_optional(&self.pool)
        .await?;
        match row {
            Some(row) => Ok(Some(self.hydrate_conversation(row).await?)),
            None => Ok(None),
        }
    }

    /// Open or create the canonical conversation between two users.
    /// Returns `(conversation, created)`.
    pub async fn open_conversation(
        &self,
        user_id: Uuid,
        peer_id: Uuid,
    ) -> Result<(DirectConversationRecord, bool), MessagingError> {
        if user_id == peer_id {
            return Err(MessagingError::InvalidInput(
                "Cannot message yourself".to_owned(),
            ));
        }
        let (user_a, user_b) = canonical_dm_pair(user_id, peer_id);
        let mut tx = self.pool.begin().await?;
        Self::lock_pair(&mut tx, user_a, user_b).await?;
        let existing: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM direct_conversations WHERE user_a = $1 AND user_b = $2",
        )
        .bind(user_a)
        .bind(user_b)
        .fetch_optional(&mut *tx)
        .await?;
        let (id, created) = match existing {
            Some(id) => (id, false),
            None => {
                let id = Uuid::now_v7();
                sqlx::query(
                    "INSERT INTO direct_conversations (id, user_a, user_b) VALUES ($1, $2, $3)",
                )
                .bind(id)
                .bind(user_a)
                .bind(user_b)
                .execute(&mut *tx)
                .await?;
                (id, true)
            }
        };
        tx.commit().await?;
        let conversation = self.fetch_conversation(user_id, id).await?.ok_or_else(|| {
            MessagingError::Internal("direct conversation missing after open".to_owned())
        })?;
        Ok((conversation, created))
    }

    /// All conversations the user participates in, ordered by last activity.
    pub async fn list_conversations(
        &self,
        user_id: Uuid,
    ) -> Result<Vec<DirectConversationRecord>, MessagingError> {
        let rows = sqlx::query_as::<_, DirectConversationRow>(&format!(
            "{SELECT_DM_CONVERSATION} \
             WHERE c.user_a = $1 OR c.user_b = $1 \
             ORDER BY COALESCE(c.last_message_at, c.created_at) DESC, c.id DESC"
        ))
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;
        let mut conversations = Vec::with_capacity(rows.len());
        for row in rows {
            conversations.push(self.hydrate_conversation(row).await?);
        }
        Ok(conversations)
    }

    /// Whether `user_id` participates in the conversation; returns the peer id.
    pub async fn participant_peer(
        &self,
        conversation_id: Uuid,
        user_id: Uuid,
    ) -> Result<Option<Uuid>, MessagingError> {
        let row: Option<(Uuid, Uuid)> =
            sqlx::query_as("SELECT user_a, user_b FROM direct_conversations WHERE id = $1")
                .bind(conversation_id)
                .fetch_optional(&self.pool)
                .await?;
        Ok(match row {
            Some((a, b)) if a == user_id => Some(b),
            Some((a, b)) if b == user_id => Some(a),
            _ => None,
        })
    }

    /// Fetch a page of conversation history newest-first (`id DESC`).
    pub async fn list_messages(
        &self,
        conversation_id: Uuid,
        options: ListOptions,
    ) -> Result<DirectMessagePage, MessagingError> {
        let fetch_limit = i64::from(options.limit) + 1;
        let mut rows = match options.before {
            Some(before) => {
                sqlx::query_as::<_, DirectMessageRow>(&format!(
                    "{SELECT_DM_MESSAGE_WITH_AUTHOR} \
                     WHERE m.conversation_id = $1 AND m.id < $2 \
                     ORDER BY m.id DESC LIMIT $3"
                ))
                .bind(conversation_id)
                .bind(before)
                .bind(fetch_limit)
                .fetch_all(&self.pool)
                .await?
            }
            None => {
                sqlx::query_as::<_, DirectMessageRow>(&format!(
                    "{SELECT_DM_MESSAGE_WITH_AUTHOR} \
                     WHERE m.conversation_id = $1 \
                     ORDER BY m.id DESC LIMIT $2"
                ))
                .bind(conversation_id)
                .bind(fetch_limit)
                .fetch_all(&self.pool)
                .await?
            }
        };
        let has_more = rows.len() > options.limit as usize;
        if has_more {
            rows.truncate(options.limit as usize);
        }
        let next_before = if has_more {
            rows.last().map(|row| row.id)
        } else {
            None
        };
        Ok(DirectMessagePage {
            messages: rows
                .into_iter()
                .map(DirectMessageRow::into_record)
                .collect(),
            next_before,
        })
    }

    /// Send a direct message, updating conversation `last_message_at` in the
    /// same statement.
    pub async fn create_message(
        &self,
        conversation_id: Uuid,
        author_id: Uuid,
        content: &str,
    ) -> Result<DirectMessageRecord, MessagingError> {
        validation::validate_message_content(content)?;
        let id = Uuid::now_v7();
        let row = sqlx::query_as::<_, DirectMessageRow>(
            "WITH inserted AS ( \
                 INSERT INTO direct_messages (id, conversation_id, author_id, content) \
                 VALUES ($1, $2, $3, $4) \
                 RETURNING id, conversation_id, author_id, content, created_at, edited_at, deleted_at \
             ), touched AS ( \
                 UPDATE direct_conversations c \
                 SET last_message_at = inserted.created_at \
                 FROM inserted \
                 WHERE c.id = inserted.conversation_id \
             ) \
             SELECT m.id, m.conversation_id, m.author_id, m.content, m.created_at, m.edited_at, \
                    m.deleted_at, u.username::text AS author_username, \
                    u.display_name AS author_display_name, u.avatar_url AS author_avatar_url, \
                    u.bio AS author_bio, u.created_at AS author_created_at \
             FROM inserted m JOIN users u ON u.id = m.author_id",
        )
        .bind(id)
        .bind(conversation_id)
        .bind(author_id)
        .bind(content)
        .fetch_one(&self.pool)
        .await?;
        Ok(row.into_record())
    }

    /// Fetch a single direct message (including tombstoned rows) with author.
    pub async fn get_message(
        &self,
        message_id: Uuid,
    ) -> Result<Option<DirectMessageRecord>, MessagingError> {
        let row = sqlx::query_as::<_, DirectMessageRow>(&format!(
            "{SELECT_DM_MESSAGE_WITH_AUTHOR} WHERE m.id = $1"
        ))
        .bind(message_id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(DirectMessageRow::into_record))
    }

    /// Validate and apply an edit to a live direct message.
    pub async fn edit_message(
        &self,
        message_id: Uuid,
        content: &str,
    ) -> Result<DirectMessageRecord, MessagingError> {
        validation::validate_message_content(content)?;
        let updated: Option<Uuid> = sqlx::query_scalar(
            "UPDATE direct_messages SET content = $2, edited_at = now() \
             WHERE id = $1 AND deleted_at IS NULL RETURNING id",
        )
        .bind(message_id)
        .bind(content)
        .fetch_optional(&self.pool)
        .await?;
        if updated.is_some() {
            return self
                .get_message(message_id)
                .await?
                .ok_or_else(|| MessagingError::NotFound("Message not found".to_owned()));
        }
        let deleted: Option<bool> =
            sqlx::query_scalar("SELECT deleted_at IS NOT NULL FROM direct_messages WHERE id = $1")
                .bind(message_id)
                .fetch_optional(&self.pool)
                .await?;
        match deleted {
            Some(true) => Err(MessagingError::Conflict(
                "Message has been deleted".to_owned(),
            )),
            _ => Err(MessagingError::NotFound("Message not found".to_owned())),
        }
    }

    /// Tombstone a direct message idempotently.
    pub async fn delete_message(
        &self,
        message_id: Uuid,
    ) -> Result<DirectDeleteOutcome, MessagingError> {
        let updated: Option<Uuid> = sqlx::query_scalar(
            "UPDATE direct_messages SET deleted_at = now(), content = '' \
             WHERE id = $1 AND deleted_at IS NULL RETURNING id",
        )
        .bind(message_id)
        .fetch_optional(&self.pool)
        .await?;
        let message = self
            .get_message(message_id)
            .await?
            .ok_or_else(|| MessagingError::NotFound("Message not found".to_owned()))?;
        Ok(DirectDeleteOutcome {
            message,
            newly_deleted: updated.is_some(),
        })
    }

    /// Mark a direct conversation read (forward-only).
    pub async fn mark_read(
        &self,
        user_id: Uuid,
        conversation_id: Uuid,
        last_read_message_id: Uuid,
    ) -> Result<DirectReadRecord, MessagingError> {
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM direct_messages WHERE id = $1 AND conversation_id = $2)",
        )
        .bind(last_read_message_id)
        .bind(conversation_id)
        .fetch_one(&self.pool)
        .await?;
        if !exists {
            return Err(MessagingError::InvalidInput(
                "Message does not belong to this conversation".to_owned(),
            ));
        }
        let upserted = sqlx::query_as::<_, DirectReadRow>(
            "INSERT INTO direct_reads (user_id, conversation_id, last_read_message_id, updated_at) \
             VALUES ($1, $2, $3, now()) \
             ON CONFLICT (user_id, conversation_id) DO UPDATE \
             SET last_read_message_id = EXCLUDED.last_read_message_id, updated_at = now() \
             WHERE EXCLUDED.last_read_message_id > direct_reads.last_read_message_id \
             RETURNING conversation_id, last_read_message_id, updated_at",
        )
        .bind(user_id)
        .bind(conversation_id)
        .bind(last_read_message_id)
        .fetch_optional(&self.pool)
        .await?;
        if let Some(row) = upserted {
            return Ok(row.into_record());
        }
        let existing = sqlx::query_as::<_, DirectReadRow>(
            "SELECT conversation_id, last_read_message_id, updated_at \
             FROM direct_reads WHERE user_id = $1 AND conversation_id = $2",
        )
        .bind(user_id)
        .bind(conversation_id)
        .fetch_optional(&self.pool)
        .await?
        .ok_or_else(|| {
            MessagingError::Internal("direct read row missing after conflict".to_owned())
        })?;
        Ok(existing.into_record())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_pair_and_lock_key_are_order_independent() {
        let lower = Uuid::from_u128(1);
        let upper = Uuid::from_u128(2);
        assert_eq!(canonical_dm_pair(lower, upper), (lower, upper));
        assert_eq!(canonical_dm_pair(upper, lower), (lower, upper));
        assert_eq!(
            dm_pair_lock_key(lower, upper),
            dm_pair_lock_key(upper, lower)
        );
        assert_eq!(dm_pair_lock_key(lower, upper), format!("{lower}:{upper}"));
    }

    #[test]
    fn dm_validation_and_read_advance_helpers() {
        assert!(matches!(
            validation::validate_message_content(""),
            Err(MessagingError::InvalidInput(_))
        ));
        assert!(matches!(
            validation::validate_message_content("   "),
            Err(MessagingError::InvalidInput(_))
        ));
        assert!(validation::validate_message_content(&"x".repeat(4000)).is_ok());
        assert!(validation::validate_message_content(&"x".repeat(4001)).is_err());
        let older = Uuid::from_u128(1);
        let newer = Uuid::from_u128(2);
        assert!(validation::should_advance_read(None, older));
        assert!(validation::should_advance_read(Some(older), newer));
        assert!(!validation::should_advance_read(Some(newer), older));
        assert!(!validation::should_advance_read(Some(newer), newer));
    }
}
