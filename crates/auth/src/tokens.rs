//! Access-token (HS256 JWT), opaque refresh-token, and registration-code
//! primitives.

use std::collections::HashSet;
use std::time::Duration;

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use rand::{RngCore, rngs::OsRng};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use uuid::Uuid;

use crate::error::AuthError;

/// JWT issuer claim value.
pub const JWT_ISSUER: &str = "vimto";
/// JWT `typ` claim value for access tokens.
pub const ACCESS_TOKEN_TYPE: &str = "access";
/// Number of random bytes in an opaque refresh token.
pub const REFRESH_TOKEN_BYTES: usize = 32;

/// Claims embedded in an access JWT.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessClaims {
    /// User id (UUID string).
    pub sub: String,
    /// Issued-at time (Unix seconds).
    pub iat: i64,
    /// Expiry time (Unix seconds).
    pub exp: i64,
    /// Issuer (`vimto`).
    pub iss: String,
    /// Unique token id (random UUIDv4).
    pub jti: String,
    /// Token type (`access`).
    pub typ: String,
}

/// Compare a presented registration code against the configured one in
/// constant time.
///
/// Both sides are trimmed and uppercased so the code can be typed in any case
/// (the desktop client uppercases input before submitting). Each normalized
/// side is then hashed with SHA-256 before a constant-time comparison so the
/// comparison time does not depend on the configured code's length or content.
pub fn registration_code_matches(provided: &str, expected: &str) -> bool {
    let provided_normalized = provided.trim().to_uppercase();
    let expected_normalized = expected.trim().to_uppercase();
    let provided_hash = Sha256::digest(provided_normalized.as_bytes());
    let expected_hash = Sha256::digest(expected_normalized.as_bytes());
    bool::from(provided_hash.as_slice().ct_eq(expected_hash.as_slice()))
}

/// Generate an opaque refresh token: 32 random bytes, URL-safe base64 without
/// padding (43 characters).
pub fn generate_refresh_token() -> Result<String, AuthError> {
    let mut bytes = [0u8; REFRESH_TOKEN_BYTES];
    OsRng.fill_bytes(&mut bytes);
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

/// SHA-256 digest of an opaque refresh token.
pub fn hash_refresh_token(token: &str) -> [u8; 32] {
    sha256_digest(token.as_bytes())
}

/// SHA-256 digest of arbitrary bytes.
pub fn sha256_digest(input: &[u8]) -> [u8; 32] {
    Sha256::digest(input).into()
}

/// URL-safe base64 (no padding) SHA-256 digest of a string. Used to build
/// fixed-size rate-limit keys from arbitrary user input.
pub fn sha256_key(input: &str) -> String {
    URL_SAFE_NO_PAD.encode(sha256_digest(input.as_bytes()))
}

/// Encode a signed HS256 access JWT for `user_id`.
///
/// `now` is injected so token lifetime behavior is deterministic in tests.
pub fn encode_access_token(
    user_id: Uuid,
    secret: &str,
    ttl: Duration,
    now: DateTime<Utc>,
) -> Result<String, AuthError> {
    let ttl_secs = i64::try_from(ttl.as_secs())
        .map_err(|_| AuthError::Internal("access token TTL is out of range".to_owned()))?;
    let iat = now.timestamp();
    let exp = iat
        .checked_add(ttl_secs)
        .ok_or_else(|| AuthError::Internal("access token expiry overflow".to_owned()))?;
    let claims = AccessClaims {
        sub: user_id.to_string(),
        iat,
        exp,
        iss: JWT_ISSUER.to_owned(),
        jti: Uuid::new_v4().to_string(),
        typ: ACCESS_TOKEN_TYPE.to_owned(),
    };
    encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|error| AuthError::Internal(format!("access token encoding failed: {error}")))
}

/// Decode and validate an access JWT, returning the authenticated user id.
///
/// Validates the HS256 signature, `iss`, `typ`, `sub` (UUID), `exp`, and basic
/// `iat` sanity against `now`. Any failure maps to [`AuthError::Unauthorized`].
pub fn decode_access_token(
    token: &str,
    secret: &str,
    now: DateTime<Utc>,
) -> Result<Uuid, AuthError> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = false;
    validation.validate_nbf = false;
    validation.leeway = 0;
    validation.required_spec_claims = HashSet::new();
    validation.set_issuer(&[JWT_ISSUER]);

    let data = decode::<AccessClaims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )
    .map_err(|_| AuthError::Unauthorized)?;
    let claims = data.claims;

    if claims.iss != JWT_ISSUER || claims.typ != ACCESS_TOKEN_TYPE {
        return Err(AuthError::Unauthorized);
    }
    let now_ts = now.timestamp();
    if claims.exp <= now_ts || claims.iat > now_ts {
        return Err(AuthError::Unauthorized);
    }
    if claims.jti.is_empty() {
        return Err(AuthError::Unauthorized);
    }
    Uuid::parse_str(&claims.sub).map_err(|_| AuthError::Unauthorized)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "test-secret-that-is-at-least-32-bytes-long";

    #[test]
    fn registration_code_comparison_is_case_insensitive_trimmed_and_strict_on_mismatch() {
        assert!(registration_code_matches("invite-code", "invite-code"));
        // Frontend/UX normalization: any case and surrounding whitespace match.
        assert!(registration_code_matches("INVITE-CODE", "invite-code"));
        assert!(registration_code_matches("  Invite-Code  ", "invite-code"));
        assert!(registration_code_matches("invite-code", "  INVITE-CODE "));
        // Mismatches still fail.
        assert!(!registration_code_matches("invite-cod", "invite-code"));
        assert!(!registration_code_matches(
            "invite-code-extra",
            "invite-code"
        ));
        assert!(!registration_code_matches("wrong", "invite-code"));
        assert!(!registration_code_matches("", "invite-code"));
        assert!(!registration_code_matches("   ", "invite-code"));
        assert!(!registration_code_matches("invite-code", ""));
        assert!(registration_code_matches("", ""));
        // Hash inputs of different lengths still compare in constant time.
        assert!(!registration_code_matches(&"x".repeat(10_000), "x"));
    }

    #[test]
    fn refresh_tokens_are_32_random_urlsafe_bytes() {
        let first = generate_refresh_token().expect("generate");
        let second = generate_refresh_token().expect("generate");
        assert_ne!(first, second);
        assert_eq!(first.len(), 43);
        assert!(
            first
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
        );
        let decoded = URL_SAFE_NO_PAD.decode(first.as_bytes()).expect("base64url");
        assert_eq!(decoded.len(), REFRESH_TOKEN_BYTES);
        // No padding characters.
        assert!(!first.contains('='));
    }

    #[test]
    fn refresh_token_hash_is_sha256_and_not_the_plaintext() {
        let token = generate_refresh_token().expect("generate");
        let hash = hash_refresh_token(&token);
        assert_eq!(hash.len(), 32);
        assert_eq!(hash.as_slice(), Sha256::digest(token.as_bytes()).as_slice());
        assert_ne!(hash.as_slice(), token.as_bytes());
        assert_ne!(
            hash_refresh_token(&token),
            hash_refresh_token("other-token")
        );
        assert_eq!(sha256_key(&token).len(), 43);
    }

    #[test]
    fn jwt_roundtrip_returns_subject() {
        let user_id = Uuid::now_v7();
        let now = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        let token =
            encode_access_token(user_id, SECRET, Duration::from_secs(900), now).expect("encode");
        assert_eq!(decode_access_token(&token, SECRET, now).unwrap(), user_id);
        assert_eq!(
            decode_access_token(&token, SECRET, now + chrono::Duration::seconds(899)).unwrap(),
            user_id
        );
    }

    #[test]
    fn jwt_rejects_expired_token() {
        let user_id = Uuid::now_v7();
        let now = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        let token =
            encode_access_token(user_id, SECRET, Duration::from_secs(900), now).expect("encode");
        // Expiry is exclusive: exp = now + 900, so at exp it is rejected.
        assert!(matches!(
            decode_access_token(&token, SECRET, now + chrono::Duration::seconds(900)),
            Err(AuthError::Unauthorized)
        ));
        assert!(matches!(
            decode_access_token(&token, SECRET, now + chrono::Duration::seconds(901)),
            Err(AuthError::Unauthorized)
        ));
    }

    #[test]
    fn jwt_rejects_wrong_secret_and_tampering() {
        let user_id = Uuid::now_v7();
        let now = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        let token =
            encode_access_token(user_id, SECRET, Duration::from_secs(900), now).expect("encode");
        assert!(matches!(
            decode_access_token(&token, "another-secret-that-is-at-least-32-bytes", now),
            Err(AuthError::Unauthorized)
        ));
        assert!(matches!(
            decode_access_token("not-a-jwt", SECRET, now),
            Err(AuthError::Unauthorized)
        ));
        let mut tampered = token.clone();
        tampered.push('x');
        assert!(matches!(
            decode_access_token(&tampered, SECRET, now),
            Err(AuthError::Unauthorized)
        ));
    }

    fn encode_custom(claims: &AccessClaims) -> String {
        encode(
            &Header::new(Algorithm::HS256),
            claims,
            &EncodingKey::from_secret(SECRET.as_bytes()),
        )
        .expect("encode")
    }

    #[test]
    fn jwt_rejects_wrong_issuer_and_wrong_typ() {
        let user_id = Uuid::now_v7();
        let now = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        let base = AccessClaims {
            sub: user_id.to_string(),
            iat: now.timestamp(),
            exp: now.timestamp() + 900,
            iss: JWT_ISSUER.to_owned(),
            jti: Uuid::new_v4().to_string(),
            typ: ACCESS_TOKEN_TYPE.to_owned(),
        };

        let mut wrong_issuer = base.clone();
        wrong_issuer.iss = "somebody-else".to_owned();
        assert!(matches!(
            decode_access_token(&encode_custom(&wrong_issuer), SECRET, now),
            Err(AuthError::Unauthorized)
        ));

        let mut wrong_typ = base.clone();
        wrong_typ.typ = "refresh".to_owned();
        assert!(matches!(
            decode_access_token(&encode_custom(&wrong_typ), SECRET, now),
            Err(AuthError::Unauthorized)
        ));

        let mut bad_sub = base.clone();
        bad_sub.sub = "not-a-uuid".to_owned();
        assert!(matches!(
            decode_access_token(&encode_custom(&bad_sub), SECRET, now),
            Err(AuthError::Unauthorized)
        ));

        let mut future_iat = base;
        future_iat.iat = now.timestamp() + 60;
        future_iat.exp = now.timestamp() + 960;
        assert!(matches!(
            decode_access_token(&encode_custom(&future_iat), SECRET, now),
            Err(AuthError::Unauthorized)
        ));
    }

    #[test]
    fn jwt_rejects_alg_none_and_wrong_algorithm() {
        let user_id = Uuid::now_v7();
        let now = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");

        // Unsigned `alg: none` token with otherwise valid claims.
        let header = URL_SAFE_NO_PAD.encode(r#"{"alg":"none","typ":"JWT"}"#);
        let payload = URL_SAFE_NO_PAD.encode(
            serde_json::json!({
                "sub": user_id.to_string(),
                "iat": now.timestamp(),
                "exp": now.timestamp() + 900,
                "iss": JWT_ISSUER,
                "jti": Uuid::new_v4().to_string(),
                "typ": ACCESS_TOKEN_TYPE,
            })
            .to_string(),
        );
        let none_token = format!("{header}.{payload}.");
        assert!(matches!(
            decode_access_token(&none_token, SECRET, now),
            Err(AuthError::Unauthorized)
        ));

        // Same claims signed with HS384 instead of the required HS256.
        let claims = AccessClaims {
            sub: user_id.to_string(),
            iat: now.timestamp(),
            exp: now.timestamp() + 900,
            iss: JWT_ISSUER.to_owned(),
            jti: Uuid::new_v4().to_string(),
            typ: ACCESS_TOKEN_TYPE.to_owned(),
        };
        let hs384_token = encode(
            &Header::new(Algorithm::HS384),
            &claims,
            &EncodingKey::from_secret(SECRET.as_bytes()),
        )
        .expect("encode");
        assert!(matches!(
            decode_access_token(&hs384_token, SECRET, now),
            Err(AuthError::Unauthorized)
        ));
    }

    #[test]
    fn jwt_rejects_missing_exp_typ_jti_and_empty_jti() {
        let user_id = Uuid::now_v7();
        let now = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        let base = serde_json::json!({
            "sub": user_id.to_string(),
            "iat": now.timestamp(),
            "exp": now.timestamp() + 900,
            "iss": JWT_ISSUER,
            "jti": Uuid::new_v4().to_string(),
            "typ": ACCESS_TOKEN_TYPE,
        });
        let signing_key = EncodingKey::from_secret(SECRET.as_bytes());

        for field in ["exp", "typ", "jti"] {
            let mut claims = base.clone();
            claims
                .as_object_mut()
                .expect("object")
                .remove(field)
                .expect("field exists");
            let token =
                encode(&Header::new(Algorithm::HS256), &claims, &signing_key).expect("encode");
            assert!(
                matches!(
                    decode_access_token(&token, SECRET, now),
                    Err(AuthError::Unauthorized)
                ),
                "token missing {field} must be rejected"
            );
        }

        let mut empty_jti = base;
        empty_jti["jti"] = serde_json::Value::String(String::new());
        let token =
            encode(&Header::new(Algorithm::HS256), &empty_jti, &signing_key).expect("encode");
        assert!(matches!(
            decode_access_token(&token, SECRET, now),
            Err(AuthError::Unauthorized)
        ));
    }
}
