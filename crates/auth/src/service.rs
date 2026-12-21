//! Authentication and user-profile service backed by PostgreSQL.

use std::fmt;
use std::time::Duration;

use chrono::{DateTime, Utc};
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::error::AuthError;
use crate::password;
use crate::tokens::{self, decode_access_token, encode_access_token};
use crate::validation;

/// Configuration required by [`AuthService`].
#[derive(Clone)]
pub struct AuthConfig {
    /// Platform invite code required for registration.
    pub registration_code: String,
    /// HS256 signing secret for access tokens (at least 32 bytes).
    pub jwt_secret: String,
    /// Access-token lifetime.
    pub access_token_ttl: Duration,
    /// Refresh-token lifetime.
    pub refresh_token_ttl: Duration,
}

impl fmt::Debug for AuthConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuthConfig")
            .field("registration_code", &"[redacted]")
            .field("jwt_secret", &"[redacted]")
            .field("access_token_ttl", &self.access_token_ttl)
            .field("refresh_token_ttl", &self.refresh_token_ttl)
            .finish()
    }
}

/// Input for account registration.
#[derive(Clone)]
pub struct RegisterInput {
    pub username: String,
    pub display_name: String,
    pub password: String,
    pub registration_code: Option<String>,
}

impl fmt::Debug for RegisterInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RegisterInput")
            .field("username", &self.username)
            .field("display_name", &self.display_name)
            .field("password", &"[redacted]")
            .field(
                "registration_code",
                &self.registration_code.as_ref().map(|_| "[redacted]"),
            )
            .finish()
    }
}

/// Input for updating the current user's profile.
///
/// `None` leaves a field unchanged. For `avatar_url` and `bio`, outer `Some`
/// with inner `None` clears the stored value.
#[derive(Debug, Clone, Default)]
pub struct ProfileUpdate {
    pub display_name: Option<String>,
    pub avatar_url: Option<Option<String>>,
    pub bio: Option<Option<String>>,
}

/// Public profile projection of a user (never includes `password_hash`).
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct UserProfile {
    pub id: Uuid,
    pub username: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
    pub bio: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Result of a successful login or refresh: a fresh token pair and the user.
#[derive(Clone)]
pub struct TokenBundle {
    pub user: UserProfile,
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: u64,
}

impl fmt::Debug for TokenBundle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TokenBundle")
            .field("user", &self.user)
            .field("access_token", &"[redacted]")
            .field("refresh_token", &"[redacted]")
            .field("expires_in", &self.expires_in)
            .finish()
    }
}

#[derive(Clone, sqlx::FromRow)]
struct UserWithPassword {
    id: Uuid,
    username: String,
    display_name: String,
    password_hash: String,
    avatar_url: Option<String>,
    bio: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl fmt::Debug for UserWithPassword {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UserWithPassword")
            .field("id", &self.id)
            .field("username", &self.username)
            .field("display_name", &self.display_name)
            .field("password_hash", &"[redacted]")
            .field("avatar_url", &self.avatar_url)
            .field("bio", &self.bio)
            .field("created_at", &self.created_at)
            .field("updated_at", &self.updated_at)
            .finish()
    }
}

impl UserWithPassword {
    fn into_profile(self) -> UserProfile {
        UserProfile {
            id: self.id,
            username: self.username,
            display_name: self.display_name,
            avatar_url: self.avatar_url,
            bio: self.bio,
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}

#[derive(Debug, sqlx::FromRow)]
struct RefreshTokenRow {
    id: Uuid,
    user_id: Uuid,
    family_id: Uuid,
    expires_at: DateTime<Utc>,
    revoked_at: Option<DateTime<Utc>>,
    user_agent: Option<String>,
}

const SELECT_PROFILE: &str = "SELECT id, username::text AS username, display_name, avatar_url, bio, created_at, updated_at FROM users";

const SELECT_USER_WITH_PASSWORD: &str = "SELECT id, username::text AS username, display_name, password_hash, avatar_url, bio, created_at, updated_at FROM users";

/// Advisory-lock namespace for refresh-token family mutations.
const REFRESH_FAMILY_LOCK_NAMESPACE: &str = "vimto:refresh_family";

/// Authentication and users domain service.
#[derive(Clone)]
pub struct AuthService {
    pool: PgPool,
    config: AuthConfig,
}

impl fmt::Debug for AuthService {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuthService").finish_non_exhaustive()
    }
}

impl AuthService {
    /// Create the service from a PostgreSQL pool and auth configuration.
    pub fn new(pool: PgPool, config: AuthConfig) -> Self {
        Self { pool, config }
    }

    /// Access-token lifetime in seconds, as reported by `expires_in`.
    pub fn access_token_ttl_secs(&self) -> u64 {
        self.config.access_token_ttl.as_secs()
    }

    /// Validate an access token and return the user id it belongs to.
    pub fn verify_access_token(&self, token: &str) -> Result<Uuid, AuthError> {
        decode_access_token(token, &self.config.jwt_secret, Utc::now())
    }

    /// Register a new account after validating fields and the platform invite
    /// code, hashing the password with Argon2id, and enforcing username
    /// uniqueness (`citext`).
    pub async fn register(&self, input: RegisterInput) -> Result<UserProfile, AuthError> {
        let username = validation::normalize_username(&input.username)?;
        let display_name = validation::normalize_display_name(&input.display_name)?;
        validation::validate_password(&input.password)?;

        let code_ok = input.registration_code.as_deref().is_some_and(|code| {
            tokens::registration_code_matches(code, &self.config.registration_code)
        });
        if !code_ok {
            return Err(AuthError::InvalidRegistrationCode);
        }

        let existing: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM users WHERE username = $1::text::citext")
                .bind(username.as_str())
                .fetch_optional(&self.pool)
                .await?;
        if existing.is_some() {
            return Err(AuthError::UsernameTaken);
        }

        let password_hash = password::hash_password(&input.password).await?;
        let id = Uuid::now_v7();

        let result = sqlx::query_as::<_, UserProfile>(
            "INSERT INTO users (id, username, display_name, password_hash) \
             VALUES ($1, $2::text::citext, $3, $4) \
             RETURNING id, username::text AS username, display_name, avatar_url, bio, created_at, updated_at",
        )
        .bind(id)
        .bind(username.as_str())
        .bind(display_name.as_str())
        .bind(password_hash.as_str())
        .fetch_one(&self.pool)
        .await;

        match result {
            Ok(user) => Ok(user),
            Err(error) if is_unique_violation(&error) => Err(AuthError::UsernameTaken),
            Err(error) => Err(AuthError::Database(error)),
        }
    }

    /// Authenticate with username/password and start a new refresh-token
    /// family. Unknown usernames still run a dummy Argon2 verification to
    /// reduce timing-based username enumeration.
    ///
    /// Oversized username/password inputs are rejected with the same generic
    /// invalid-credentials error before any database or Argon2 work.
    pub async fn login(
        &self,
        username: &str,
        password: &str,
        user_agent: Option<&str>,
    ) -> Result<TokenBundle, AuthError> {
        let normalized = validation::normalize_username_for_login(username);
        if normalized.len() > validation::USERNAME_MAX_CHARS
            || password.chars().count() > validation::PASSWORD_MAX_CHARS
        {
            return Err(AuthError::InvalidCredentials);
        }

        let record = if normalized.is_empty() {
            None
        } else {
            sqlx::query_as::<_, UserWithPassword>(&format!(
                "{SELECT_USER_WITH_PASSWORD} WHERE username = $1::text::citext"
            ))
            .bind(normalized.as_str())
            .fetch_optional(&self.pool)
            .await?
        };

        let Some(record) = record else {
            let _ = password::verify_dummy_password(password).await;
            return Err(AuthError::InvalidCredentials);
        };

        if !password::verify_password(password, &record.password_hash).await {
            return Err(AuthError::InvalidCredentials);
        }

        let user = record.into_profile();
        let now = Utc::now();
        let refresh_token = tokens::generate_refresh_token()?;
        let token_hash = tokens::hash_refresh_token(&refresh_token);
        let family_id = Uuid::now_v7();
        let refresh_id = Uuid::now_v7();
        let expires_at = self.refresh_expiry(now)?;

        sqlx::query(
            "INSERT INTO refresh_tokens (id, user_id, family_id, token_hash, expires_at, user_agent) \
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(refresh_id)
        .bind(user.id)
        .bind(family_id)
        .bind(token_hash.to_vec())
        .bind(expires_at)
        .bind(user_agent)
        .execute(&self.pool)
        .await?;

        let access_token = self.issue_access_token(user.id, now)?;
        Ok(TokenBundle {
            user,
            access_token,
            refresh_token,
            expires_in: self.access_token_ttl_secs(),
        })
    }

    /// Rotate a refresh token.
    ///
    /// All mutations of a refresh-token family are serialized by a
    /// transaction-scoped advisory lock on `family_id` (taken after an
    /// unlocked lookup of the presented token, then followed by a locked
    /// re-select and re-evaluation). The presented row is atomically replaced:
    /// a new row in the same family is inserted (inheriting `user_agent`), and
    /// the old row is marked revoked with `replaced_by` pointing at the new
    /// row. If the presented token is already revoked (reuse of a
    /// rotated/revoked token), every active row in that family is revoked and
    /// `Unauthorized` is returned. Expired or unknown tokens also return
    /// `Unauthorized`.
    pub async fn refresh(&self, refresh_token: &str) -> Result<TokenBundle, AuthError> {
        let token_hash = tokens::hash_refresh_token(refresh_token);
        let now = Utc::now();
        let mut tx = self.pool.begin().await?;

        // Learn the family id without locking so we can serialize the whole
        // family before making any state decision.
        let family_id: Option<Uuid> =
            sqlx::query_scalar("SELECT family_id FROM refresh_tokens WHERE token_hash = $1")
                .bind(token_hash.to_vec())
                .fetch_optional(&mut *tx)
                .await?;
        let Some(family_id) = family_id else {
            tx.rollback().await?;
            return Err(AuthError::Unauthorized);
        };

        lock_family(&mut tx, family_id).await?;

        // Re-select under the family lock; this statement takes a fresh READ
        // COMMITTED snapshot, so any rotation/revocation committed by a
        // previous lock holder is visible here.
        let row = sqlx::query_as::<_, RefreshTokenRow>(
            "SELECT id, user_id, family_id, expires_at, revoked_at, user_agent \
             FROM refresh_tokens WHERE token_hash = $1 FOR UPDATE",
        )
        .bind(token_hash.to_vec())
        .fetch_optional(&mut *tx)
        .await?;

        let Some(row) = row else {
            tx.rollback().await?;
            return Err(AuthError::Unauthorized);
        };

        if row.revoked_at.is_some() {
            // Reuse of a rotated or revoked token: kill the whole family.
            // No token material is logged.
            tracing::warn!(
                user_id = %row.user_id,
                family_id = %row.family_id,
                "refresh token reuse detected; revoking token family"
            );
            revoke_family_in_tx(&mut tx, row.family_id).await?;
            tx.commit().await?;
            return Err(AuthError::Unauthorized);
        }

        if row.expires_at <= now {
            tx.rollback().await?;
            return Err(AuthError::Unauthorized);
        }

        let user = sqlx::query_as::<_, UserProfile>(&format!("{SELECT_PROFILE} WHERE id = $1"))
            .bind(row.user_id)
            .fetch_optional(&mut *tx)
            .await?;
        let Some(user) = user else {
            tx.rollback().await?;
            return Err(AuthError::Unauthorized);
        };

        let new_id = Uuid::now_v7();
        let new_token = tokens::generate_refresh_token()?;
        let new_hash = tokens::hash_refresh_token(&new_token);
        let expires_at = self.refresh_expiry(now)?;

        // Insert the replacement first so the old row's `replaced_by` FK is
        // satisfied when it is updated in the same transaction.
        sqlx::query(
            "INSERT INTO refresh_tokens (id, user_id, family_id, token_hash, expires_at, user_agent) \
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(new_id)
        .bind(row.user_id)
        .bind(row.family_id)
        .bind(new_hash.to_vec())
        .bind(expires_at)
        .bind(row.user_agent.as_deref())
        .execute(&mut *tx)
        .await?;

        let updated = sqlx::query(
            "UPDATE refresh_tokens \
             SET revoked_at = now(), last_used_at = now(), replaced_by = $1 \
             WHERE id = $2 AND revoked_at IS NULL",
        )
        .bind(new_id)
        .bind(row.id)
        .execute(&mut *tx)
        .await?;

        if updated.rows_affected() != 1 {
            // Defensive: should be impossible while holding the family lock.
            tx.rollback().await?;
            self.revoke_family(row.family_id).await?;
            return Err(AuthError::Unauthorized);
        }

        tx.commit().await?;

        let access_token = self.issue_access_token(row.user_id, now)?;
        Ok(TokenBundle {
            user,
            access_token,
            refresh_token: new_token,
            expires_in: self.access_token_ttl_secs(),
        })
    }

    /// Revoke the presented refresh token if it belongs to `user_id`.
    ///
    /// Unknown, foreign, or already-revoked tokens are a no-op so callers see
    /// an idempotent success without learning about other users' tokens. The
    /// revocation takes the same per-family advisory lock as rotation, so it
    /// is serialized with concurrent refreshes of the same family.
    pub async fn logout(&self, user_id: Uuid, refresh_token: &str) -> Result<(), AuthError> {
        let token_hash = tokens::hash_refresh_token(refresh_token);
        let mut tx = self.pool.begin().await?;

        let owner_family: Option<(Uuid, Uuid)> =
            sqlx::query_as("SELECT user_id, family_id FROM refresh_tokens WHERE token_hash = $1")
                .bind(token_hash.to_vec())
                .fetch_optional(&mut *tx)
                .await?;

        let Some((owner_id, family_id)) = owner_family else {
            tx.commit().await?;
            return Ok(());
        };
        if owner_id != user_id {
            tx.commit().await?;
            return Ok(());
        }

        lock_family(&mut tx, family_id).await?;
        sqlx::query(
            "UPDATE refresh_tokens SET revoked_at = now() \
             WHERE token_hash = $1 AND user_id = $2 AND revoked_at IS NULL",
        )
        .bind(token_hash.to_vec())
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Fetch a public user profile by id.
    pub async fn get_user(&self, user_id: Uuid) -> Result<UserProfile, AuthError> {
        sqlx::query_as::<_, UserProfile>(&format!("{SELECT_PROFILE} WHERE id = $1"))
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await?
            .ok_or(AuthError::NotFound)
    }

    /// Validate and apply a partial profile update, returning the updated
    /// profile.
    pub async fn update_profile(
        &self,
        user_id: Uuid,
        update: ProfileUpdate,
    ) -> Result<UserProfile, AuthError> {
        let display_name = match update.display_name {
            Some(raw) => Some(validation::normalize_display_name(&raw)?),
            None => None,
        };
        let avatar_url = match update.avatar_url {
            Some(inner) => Some(match inner {
                Some(raw) => Some(validation::validate_avatar_url(&raw)?),
                None => None,
            }),
            None => None,
        };
        let bio = match update.bio {
            Some(inner) => Some(match inner {
                Some(raw) => Some(validation::validate_bio(&raw)?),
                None => None,
            }),
            None => None,
        };

        let mut tx = self.pool.begin().await?;
        let current =
            sqlx::query_as::<_, UserProfile>(&format!("{SELECT_PROFILE} WHERE id = $1 FOR UPDATE"))
                .bind(user_id)
                .fetch_optional(&mut *tx)
                .await?;
        let Some(current) = current else {
            tx.rollback().await?;
            return Err(AuthError::NotFound);
        };

        let new_display_name = display_name.unwrap_or(current.display_name);
        let new_avatar_url = match avatar_url {
            Some(value) => value,
            None => current.avatar_url,
        };
        let new_bio = match bio {
            Some(value) => value,
            None => current.bio,
        };

        let updated = sqlx::query_as::<_, UserProfile>(
            "UPDATE users \
             SET display_name = $2, avatar_url = $3, bio = $4, updated_at = now() \
             WHERE id = $1 \
             RETURNING id, username::text AS username, display_name, avatar_url, bio, created_at, updated_at",
        )
        .bind(user_id)
        .bind(new_display_name.as_str())
        .bind(new_avatar_url.as_deref())
        .bind(new_bio.as_deref())
        .fetch_one(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(updated)
    }

    fn issue_access_token(&self, user_id: Uuid, now: DateTime<Utc>) -> Result<String, AuthError> {
        encode_access_token(
            user_id,
            &self.config.jwt_secret,
            self.config.access_token_ttl,
            now,
        )
    }

    fn refresh_expiry(&self, now: DateTime<Utc>) -> Result<DateTime<Utc>, AuthError> {
        let seconds = i64::try_from(self.config.refresh_token_ttl.as_secs())
            .map_err(|_| AuthError::Internal("refresh token TTL is out of range".to_owned()))?;
        let delta = chrono::Duration::try_seconds(seconds)
            .ok_or_else(|| AuthError::Internal("refresh token TTL is out of range".to_owned()))?;
        now.checked_add_signed(delta)
            .ok_or_else(|| AuthError::Internal("refresh token expiry overflow".to_owned()))
    }

    async fn revoke_family(&self, family_id: Uuid) -> Result<(), AuthError> {
        sqlx::query(
            "UPDATE refresh_tokens SET revoked_at = now() \
             WHERE family_id = $1 AND revoked_at IS NULL",
        )
        .bind(family_id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}

/// Acquire the transaction-scoped advisory lock that serializes all
/// mutations of a refresh-token family.
async fn lock_family(tx: &mut Transaction<'_, Postgres>, family_id: Uuid) -> Result<(), AuthError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1), hashtext($2))")
        .bind(REFRESH_FAMILY_LOCK_NAMESPACE)
        .bind(family_id.to_string())
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn revoke_family_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    family_id: Uuid,
) -> Result<(), AuthError> {
    sqlx::query(
        "UPDATE refresh_tokens SET revoked_at = now() \
         WHERE family_id = $1 AND revoked_at IS NULL",
    )
    .bind(family_id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

fn is_unique_violation(error: &sqlx::Error) -> bool {
    matches!(error, sqlx::Error::Database(db) if db.is_unique_violation())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_profile() -> UserProfile {
        let now = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        UserProfile {
            id: Uuid::nil(),
            username: "ada".to_owned(),
            display_name: "Ada".to_owned(),
            avatar_url: None,
            bio: None,
            created_at: now,
            updated_at: now,
        }
    }

    #[test]
    fn debug_output_redacts_passwords_hashes_and_tokens() {
        let input = RegisterInput {
            username: "ada".to_owned(),
            display_name: "Ada".to_owned(),
            password: "super-secret-password".to_owned(),
            registration_code: Some("super-secret-code".to_owned()),
        };
        let debug = format!("{input:?}");
        assert!(!debug.contains("super-secret-password"));
        assert!(!debug.contains("super-secret-code"));
        assert!(debug.contains("ada"));
        assert!(debug.contains("Ada"));
        assert!(debug.contains("[redacted]"));

        let bundle = TokenBundle {
            user: sample_profile(),
            access_token: "secret-access-jwt".to_owned(),
            refresh_token: "secret-refresh-token".to_owned(),
            expires_in: 900,
        };
        let debug = format!("{bundle:?}");
        assert!(!debug.contains("secret-access-jwt"));
        assert!(!debug.contains("secret-refresh-token"));
        assert!(debug.contains("ada"));
        assert!(debug.contains("900"));
        assert!(debug.contains("[redacted]"));

        let now = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        let record = UserWithPassword {
            id: Uuid::nil(),
            username: "ada".to_owned(),
            display_name: "Ada".to_owned(),
            password_hash: "$argon2id$secret-hash-value".to_owned(),
            avatar_url: None,
            bio: None,
            created_at: now,
            updated_at: now,
        };
        let debug = format!("{record:?}");
        assert!(!debug.contains("secret-hash-value"));
        assert!(!debug.contains("$argon2id$"));
        assert!(debug.contains("ada"));
        assert!(debug.contains("[redacted]"));
    }
}
