//! Messaging and channel read-state service backed by PostgreSQL.
//!
//! The service owns message persistence, tombstones, cursor pagination, and
//! forward-only read markers. Community membership/role authorization is
//! orchestrated by `server/api` through the communities service; this crate
//! does not depend on other domain crates.

use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::MessagingError;
use crate::models::{
    ChannelReadRecord, DeleteOutcome, ListOptions, MessageAuthor, MessagePage, MessageRecord,
};
use crate::validation;

const SELECT_MESSAGE_WITH_AUTHOR: &str = "SELECT m.id, m.channel_id, m.author_id, m.content, \
    m.created_at, m.edited_at, m.deleted_at, \
    u.username::text AS author_username, u.display_name AS author_display_name, \
    u.avatar_url AS author_avatar_url, u.bio AS author_bio, \
    u.created_at AS author_created_at \
    FROM messages m JOIN users u ON u.id = m.author_id";

#[derive(Debug, sqlx::FromRow)]
struct MessageRow {
    id: Uuid,
    channel_id: Uuid,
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

impl MessageRow {
    fn into_record(self) -> MessageRecord {
        let content = if self.deleted_at.is_some() {
            None
        } else {
            Some(self.content)
        };
        MessageRecord {
            id: self.id,
            channel_id: self.channel_id,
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
struct ChannelReadRow {
    channel_id: Uuid,
    last_read_message_id: Uuid,
    updated_at: DateTime<Utc>,
}

impl ChannelReadRow {
    fn into_record(self) -> ChannelReadRecord {
        ChannelReadRecord {
            channel_id: self.channel_id,
            last_read_message_id: self.last_read_message_id,
            updated_at: self.updated_at,
        }
    }
}

/// Messages and channel read-state domain service.
#[derive(Debug, Clone)]
pub struct MessagingService {
    pool: PgPool,
}

impl MessagingService {
    /// Create the service from a PostgreSQL pool.
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Validate and insert a new message, returning it with its embedded
    /// author. Ids are UUIDv7 so ordering by `id` is time-ordered.
    pub async fn create_message(
        &self,
        channel_id: Uuid,
        author_id: Uuid,
        content: &str,
    ) -> Result<MessageRecord, MessagingError> {
        validation::validate_message_content(content)?;
        let id = Uuid::now_v7();
        let row = sqlx::query_as::<_, MessageRow>(
            "WITH inserted AS ( \
                 INSERT INTO messages (id, channel_id, author_id, content) \
                 VALUES ($1, $2, $3, $4) \
                 RETURNING id, channel_id, author_id, content, created_at, edited_at, deleted_at \
             ) \
             SELECT m.id, m.channel_id, m.author_id, m.content, m.created_at, m.edited_at, \
                    m.deleted_at, u.username::text AS author_username, \
                    u.display_name AS author_display_name, \
                    u.avatar_url AS author_avatar_url, u.bio AS author_bio, \
                    u.created_at AS author_created_at \
             FROM inserted m JOIN users u ON u.id = m.author_id",
        )
        .bind(id)
        .bind(channel_id)
        .bind(author_id)
        .bind(content)
        .fetch_one(&self.pool)
        .await?;
        Ok(row.into_record())
    }

    /// Fetch a single message (including tombstoned ones) with its author.
    pub async fn get_message(
        &self,
        message_id: Uuid,
    ) -> Result<Option<MessageRecord>, MessagingError> {
        let row = sqlx::query_as::<_, MessageRow>(&format!(
            "{SELECT_MESSAGE_WITH_AUTHOR} WHERE m.id = $1"
        ))
        .bind(message_id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(MessageRow::into_record))
    }

    /// Fetch a page of history newest-first (`id DESC`).
    ///
    /// Uses `(channel_id, id DESC)`; fetches `limit + 1` rows to decide
    /// whether an older page exists. Tombstoned rows are included with
    /// `content: None`.
    pub async fn list_messages(
        &self,
        channel_id: Uuid,
        options: ListOptions,
    ) -> Result<MessagePage, MessagingError> {
        let fetch_limit = i64::from(options.limit) + 1;
        let mut rows = match options.before {
            Some(before) => {
                sqlx::query_as::<_, MessageRow>(&format!(
                    "{SELECT_MESSAGE_WITH_AUTHOR} \
                     WHERE m.channel_id = $1 AND m.id < $2 \
                     ORDER BY m.id DESC LIMIT $3"
                ))
                .bind(channel_id)
                .bind(before)
                .bind(fetch_limit)
                .fetch_all(&self.pool)
                .await?
            }
            None => {
                sqlx::query_as::<_, MessageRow>(&format!(
                    "{SELECT_MESSAGE_WITH_AUTHOR} \
                     WHERE m.channel_id = $1 \
                     ORDER BY m.id DESC LIMIT $2"
                ))
                .bind(channel_id)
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
        Ok(MessagePage {
            messages: rows.into_iter().map(MessageRow::into_record).collect(),
            next_before,
        })
    }

    /// Validate and apply an edit to a live message, setting `edited_at`.
    ///
    /// Editing a tombstoned message returns `Conflict("Message has been
    /// deleted")`; a missing message (e.g. deleted concurrently by channel
    /// cascade) returns `NotFound("Message not found")`.
    pub async fn edit_message(
        &self,
        message_id: Uuid,
        content: &str,
    ) -> Result<MessageRecord, MessagingError> {
        validation::validate_message_content(content)?;
        let updated: Option<Uuid> = sqlx::query_scalar(
            "UPDATE messages SET content = $2, edited_at = now() \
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
            sqlx::query_scalar("SELECT deleted_at IS NOT NULL FROM messages WHERE id = $1")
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

    /// Tombstone a message: sets `deleted_at = now()` and clears the stored
    /// content (`content = ''`). Idempotent: a second delete leaves the
    /// existing tombstone untouched and reports `newly_deleted = false`.
    pub async fn delete_message(&self, message_id: Uuid) -> Result<DeleteOutcome, MessagingError> {
        let updated: Option<Uuid> = sqlx::query_scalar(
            "UPDATE messages SET deleted_at = now(), content = '' \
             WHERE id = $1 AND deleted_at IS NULL RETURNING id",
        )
        .bind(message_id)
        .fetch_optional(&self.pool)
        .await?;

        let message = self
            .get_message(message_id)
            .await?
            .ok_or_else(|| MessagingError::NotFound("Message not found".to_owned()))?;
        Ok(DeleteOutcome {
            message,
            newly_deleted: updated.is_some(),
        })
    }

    /// Mark a channel as read up to `last_read_message_id`.
    ///
    /// The referenced message must exist and belong to `channel_id`
    /// (otherwise `InvalidInput("Invalid message reference")`). Read state
    /// only moves forward (UUIDv7 byte order): an older or equal id keeps the
    /// existing row and returns it unchanged.
    pub async fn mark_read(
        &self,
        user_id: Uuid,
        channel_id: Uuid,
        last_read_message_id: Uuid,
    ) -> Result<ChannelReadRecord, MessagingError> {
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM messages WHERE id = $1 AND channel_id = $2)",
        )
        .bind(last_read_message_id)
        .bind(channel_id)
        .fetch_one(&self.pool)
        .await?;
        if !exists {
            return Err(MessagingError::InvalidInput(
                "Invalid message reference".to_owned(),
            ));
        }

        let upserted = sqlx::query_as::<_, ChannelReadRow>(
            "INSERT INTO channel_reads (user_id, channel_id, last_read_message_id, updated_at) \
             VALUES ($1, $2, $3, now()) \
             ON CONFLICT (user_id, channel_id) DO UPDATE \
             SET last_read_message_id = EXCLUDED.last_read_message_id, \
                 updated_at = now() \
             WHERE EXCLUDED.last_read_message_id > channel_reads.last_read_message_id \
             RETURNING channel_id, last_read_message_id, updated_at",
        )
        .bind(user_id)
        .bind(channel_id)
        .bind(last_read_message_id)
        .fetch_optional(&self.pool)
        .await?;
        if let Some(row) = upserted {
            return Ok(row.into_record());
        }

        // The upsert was skipped because the provided id was not newer; return
        // the existing marker.
        let existing = sqlx::query_as::<_, ChannelReadRow>(
            "SELECT channel_id, last_read_message_id, updated_at \
             FROM channel_reads WHERE user_id = $1 AND channel_id = $2",
        )
        .bind(user_id)
        .bind(channel_id)
        .fetch_optional(&self.pool)
        .await?
        .ok_or_else(|| {
            MessagingError::Internal("channel read row missing after conflict".to_owned())
        })?;
        Ok(existing.into_record())
    }

    /// All channel read markers for a user (used by the WebSocket `ready`
    /// snapshot).
    pub async fn channel_reads_for_user(
        &self,
        user_id: Uuid,
    ) -> Result<Vec<ChannelReadRecord>, MessagingError> {
        let rows = sqlx::query_as::<_, ChannelReadRow>(
            "SELECT channel_id, last_read_message_id, updated_at \
             FROM channel_reads WHERE user_id = $1 ORDER BY channel_id ASC",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(ChannelReadRow::into_record).collect())
    }
}
