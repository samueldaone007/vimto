//! Argon2id password hashing and verification.
//!
//! Hashing and verification are CPU- and memory-intensive, so the async
//! helpers run them on Tokio's blocking thread pool via `spawn_blocking`.

use std::sync::OnceLock;

use argon2::{
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier,
    password_hash::{SaltString, rand_core::OsRng},
};
use tokio::task;

use crate::error::AuthError;

/// Hash a password with Argon2id (default params: m=19456 KiB, t=2, p=1).
///
/// Runs on the blocking thread pool.
pub async fn hash_password(password: &str) -> Result<String, AuthError> {
    let password = password.to_owned();
    task::spawn_blocking(move || hash_password_sync(&password))
        .await
        .map_err(|error| AuthError::Internal(format!("password hashing task failed: {error}")))?
}

/// Verify a password against an Argon2id PHC hash string.
///
/// Runs on the blocking thread pool. Returns `false` for malformed hashes and
/// mismatches.
pub async fn verify_password(password: &str, password_hash: &str) -> bool {
    let password = password.to_owned();
    let password_hash = password_hash.to_owned();
    task::spawn_blocking(move || verify_password_sync(&password, &password_hash))
        .await
        .unwrap_or(false)
}

/// Synchronous Argon2id hashing helper.
pub fn hash_password_sync(password: &str) -> Result<String, AuthError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|error| AuthError::Internal(format!("password hashing failed: {error}")))
}

/// Synchronous Argon2id verification helper.
pub fn verify_password_sync(password: &str, password_hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(password_hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

/// A valid Argon2id hash used to equalize login timing when the username does
/// not exist. Initialized lazily once per process.
pub fn dummy_password_hash() -> &'static str {
    static DUMMY_HASH: OnceLock<String> = OnceLock::new();
    DUMMY_HASH.get_or_init(|| {
        hash_password_sync("vimto-dummy-password-for-timing")
            .expect("generating a dummy Argon2id hash must succeed")
    })
}

/// Perform a dummy Argon2id verification for an unknown username.
///
/// The dummy hash is generated (on first use) and verified inside
/// `spawn_blocking`, so no Argon2 work ever runs synchronously on a Tokio
/// worker thread. The result is ignored by callers.
pub async fn verify_dummy_password(password: &str) -> bool {
    let password = password.to_owned();
    task::spawn_blocking(move || verify_password_sync(&password, dummy_password_hash()))
        .await
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn hash_and_verify_roundtrip() {
        let hash = hash_password("correct horse battery staple")
            .await
            .expect("hashing should succeed");
        assert!(hash.starts_with("$argon2id$"));
        assert!(hash.contains("m=19456,t=2,p=1"));
        assert!(verify_password("correct horse battery staple", &hash).await);
        assert!(!verify_password("wrong password", &hash).await);
    }

    #[test]
    fn hashes_use_fresh_salts_and_verify_synchronously() {
        let first = hash_password_sync("password-123").expect("hash");
        let second = hash_password_sync("password-123").expect("hash");
        assert_ne!(first, second);
        assert!(first.starts_with("$argon2id$"));
        assert!(verify_password_sync("password-123", &first));
        assert!(verify_password_sync("password-123", &second));
        assert!(!verify_password_sync("password-124", &first));
        assert!(!verify_password_sync("password-123", "not-a-phc-hash"));
        assert!(!verify_password_sync("password-123", ""));
    }

    #[test]
    fn dummy_hash_is_valid_and_not_usable_unless_password_matches() {
        let dummy = dummy_password_hash();
        assert!(dummy.starts_with("$argon2id$"));
        assert!(std::ptr::eq(dummy, dummy_password_hash()));
        assert!(!verify_password_sync("some other password", dummy));
    }

    #[tokio::test]
    async fn dummy_verification_runs_off_the_async_worker() {
        assert!(!verify_dummy_password("some other password").await);
        assert!(verify_dummy_password("vimto-dummy-password-for-timing").await);
    }
}
