//! Web Push protocol support: VAPID JWT signing, RFC 8291 aes128gcm payload
//! encryption, subscription validation/storage helpers, and the injectable
//! sender abstraction.

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use aes_gcm::{
    Aes128Gcm, Nonce,
    aead::{Aead, KeyInit},
};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, Utc};
use hkdf::Hkdf;
use p256::ecdsa::{Signature, SigningKey, signature::Signer};
use p256::elliptic_curve::sec1::ToEncodedPoint;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use url::Url;
use uuid::Uuid;

use crate::AppState;
use crate::config::WebPushConfig;

/// Maximum subscriptions retained per user.
pub const MAX_PUSH_SUBSCRIPTIONS_PER_USER: usize = 10;
/// VAPID JWT lifetime (12 hours, well under the 24-hour RFC 8292 maximum).
pub const VAPID_TOKEN_TTL_SECS: i64 = 12 * 60 * 60;
/// P-256 uncompressed public key length in bytes.
pub const P256_PUBLIC_KEY_BYTES: usize = 65;
/// Web Push auth secret length in bytes.
pub const AUTH_SECRET_BYTES: usize = 16;
/// aes128gcm record size header value (single-record payloads fit easily).
pub const AES128GCM_RECORD_SIZE: u32 = 4096;

fn base64url_encode(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

/// Decode base64url with optional padding; accepts URL-safe (`-_`) and
/// leniently standard (`+/`) alphabets, requiring exact byte lengths at the
/// call sites.
pub fn decode_base64url(input: &str) -> Result<Vec<u8>, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("empty base64url value".to_owned());
    }
    // Reject whitespace/control characters inside the value.
    if trimmed
        .chars()
        .any(|ch| ch.is_whitespace() || ch.is_control())
    {
        return Err("invalid base64url value".to_owned());
    }
    let unpadded = trimmed.trim_end_matches('=');
    if unpadded.is_empty() {
        return Err("invalid base64url value".to_owned());
    }
    let normalized = unpadded.replace('+', "-").replace('/', "_");
    URL_SAFE_NO_PAD
        .decode(normalized)
        .map_err(|_| "invalid base64url value".to_owned())
}

/// Validate an endpoint URL: absolute `https://` with host, 1..=2048 bytes.
pub fn validate_endpoint(endpoint: &str) -> Result<(), String> {
    let len = endpoint.len();
    if len == 0 || len > 2048 {
        return Err("Invalid endpoint URL".to_owned());
    }
    if endpoint
        .chars()
        .any(|ch| ch.is_whitespace() || ch.is_control())
    {
        return Err("Invalid endpoint URL".to_owned());
    }
    let parsed = Url::parse(endpoint).map_err(|_| "Invalid endpoint URL".to_owned())?;
    if parsed.scheme() != "https" || parsed.host_str().is_none() {
        return Err("Endpoint must be an https URL".to_owned());
    }
    Ok(())
}

/// Endpoint origin (`scheme://host[:port]`) used as the VAPID JWT `aud`.
pub fn endpoint_origin(endpoint: &str) -> Result<String, String> {
    validate_endpoint(endpoint)?;
    let parsed = Url::parse(endpoint).map_err(|_| "Invalid endpoint URL".to_owned())?;
    let origin = parsed.origin().ascii_serialization();
    if origin == "null" || origin.is_empty() {
        return Err("Invalid endpoint URL".to_owned());
    }
    Ok(origin)
}

/// Validate subscription `p256dh`: base64url decoding to exactly 65 bytes
/// starting with the uncompressed-point prefix `0x04`.
pub fn validate_p256dh(value: &str) -> Result<(), String> {
    let bytes = decode_base64url(value).map_err(|_| "Invalid p256dh key".to_owned())?;
    if bytes.len() != P256_PUBLIC_KEY_BYTES || bytes.first() != Some(&0x04) {
        return Err("Invalid p256dh key".to_owned());
    }
    Ok(())
}

/// Validate subscription `auth`: base64url decoding to exactly 16 bytes.
pub fn validate_auth_secret(value: &str) -> Result<(), String> {
    let bytes = decode_base64url(value).map_err(|_| "Invalid auth secret".to_owned())?;
    if bytes.len() != AUTH_SECRET_BYTES {
        return Err("Invalid auth secret".to_owned());
    }
    Ok(())
}

/// SHA-256 of the endpoint UTF-8 bytes (lookup/uniqueness key).
pub fn endpoint_hash(endpoint: &str) -> Vec<u8> {
    Sha256::digest(endpoint.as_bytes()).to_vec()
}

/// Validate VAPID keys and return normalized unpadded base64url strings:
/// public key 65-byte uncompressed P-256 point (87 chars) and 32-byte
/// private scalar (43 chars), checking that the keypair matches.
pub fn normalize_vapid_keypair(
    public_raw: &str,
    private_raw: &str,
) -> Result<(String, String), String> {
    let public_bytes = decode_base64url(public_raw)?;
    if public_bytes.len() != P256_PUBLIC_KEY_BYTES || public_bytes.first() != Some(&0x04) {
        return Err("invalid VAPID public key".to_owned());
    }
    p256::PublicKey::from_sec1_bytes(&public_bytes)
        .map_err(|_| "invalid VAPID public key".to_owned())?;
    let private_bytes = decode_base64url(private_raw)?;
    if private_bytes.len() != 32 {
        return Err("invalid VAPID private key".to_owned());
    }
    let signing_key = SigningKey::from_slice(&private_bytes)
        .map_err(|_| "invalid VAPID private key".to_owned())?;
    let derived_public = signing_key.verifying_key().to_encoded_point(false);
    if derived_public.as_bytes() != public_bytes.as_slice() {
        return Err("VAPID public and private keys do not match".to_owned());
    }
    Ok((
        base64url_encode(&public_bytes),
        base64url_encode(&private_bytes),
    ))
}

/// Return ids of rows to delete so at most `max` remain, deleting the oldest
/// by `(updated_at ASC, id ASC)`.
pub fn evict_oldest_subscription_ids(rows: &[(Uuid, DateTime<Utc>)], max: usize) -> Vec<Uuid> {
    let mut sorted = rows.to_vec();
    sorted.sort_by(|left, right| left.1.cmp(&right.1).then_with(|| left.0.cmp(&right.0)));
    let excess = sorted.len().saturating_sub(max);
    sorted.into_iter().take(excess).map(|(id, _)| id).collect()
}

/// Subscription row as handed to the sender.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredSubscription {
    pub id: Uuid,
    pub user_id: Uuid,
    pub endpoint: String,
    pub p256dh: String,
    pub auth: String,
}

/// Outcome of a Web Push send attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PushOutcome {
    Delivered,
    Gone,
    Failed,
}

/// Plaintext JSON payload encrypted for Web Push. Supports `call.ring` and
/// `dm.message`; variant-specific fields are omitted from JSON when absent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PushPayload {
    #[serde(rename = "type")]
    pub event_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub call_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caller_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caller_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversation_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_name: Option<String>,
    pub url: String,
}

impl PushPayload {
    /// Build the `call.ring` payload and deep-link URL.
    pub fn call_ring(
        call_id: Uuid,
        caller_id: Uuid,
        caller_name: impl Into<String>,
        video: bool,
    ) -> Self {
        Self {
            event_type: "call.ring".to_owned(),
            call_id: Some(call_id),
            caller_id: Some(caller_id),
            caller_name: Some(caller_name.into()),
            video: Some(video),
            conversation_id: None,
            message_id: None,
            sender_id: None,
            sender_name: None,
            url: format!(
                "/?call={call_id}&from={caller_id}&video={}",
                if video { 1 } else { 0 }
            ),
        }
    }

    /// Build the `dm.message` payload (no message content).
    pub fn dm_message(
        conversation_id: Uuid,
        message_id: Uuid,
        sender_id: Uuid,
        sender_name: impl Into<String>,
    ) -> Self {
        Self {
            event_type: "dm.message".to_owned(),
            call_id: None,
            caller_id: None,
            caller_name: None,
            video: None,
            conversation_id: Some(conversation_id),
            message_id: Some(message_id),
            sender_id: Some(sender_id),
            sender_name: Some(sender_name.into()),
            url: format!("/?dm={conversation_id}"),
        }
    }

    /// Push-service TTL header value: 60s for call rings, 3600s for DMs.
    pub fn ttl(&self) -> u32 {
        if self.event_type == "dm.message" {
            3600
        } else {
            60
        }
    }

    /// Push-service Urgency header value: high for call rings, normal for DMs.
    pub fn urgency(&self) -> &'static str {
        if self.event_type == "dm.message" {
            "normal"
        } else {
            "high"
        }
    }
}

/// Boxed future for the object-safe [`PushSender`] trait.
pub type PushFuture<'a> = Pin<Box<dyn Future<Output = PushOutcome> + Send + 'a>>;

/// Injectable Web Push delivery abstraction (mockable in tests).
pub trait PushSender: fmt::Debug + Send + Sync {
    fn send(&self, subscription: StoredSubscription, payload: PushPayload) -> PushFuture<'_>;
}

/// No-op sender used when Web Push is disabled.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoopPushSender;

impl PushSender for NoopPushSender {
    fn send(&self, _subscription: StoredSubscription, _payload: PushPayload) -> PushFuture<'_> {
        Box::pin(async { PushOutcome::Failed })
    }
}

/// Real Web Push sender over HTTPS (reqwest + rustls/ring).
#[derive(Clone)]
pub struct HttpPushSender {
    client: reqwest::Client,
    config: WebPushConfig,
}

impl fmt::Debug for HttpPushSender {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpPushSender")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

#[allow(deprecated)]
fn ring_tls_provider() -> Arc<rustls::crypto::CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

impl HttpPushSender {
    /// Build the HTTPS client with a ring-backed rustls configuration (avoids
    /// OpenSSL and reqwest's aws-lc default on the production image).
    pub fn new(config: WebPushConfig) -> Result<Self, String> {
        let provider = ring_tls_provider();
        let mut roots = rustls::RootCertStore::empty();
        roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        let tls = rustls::ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|error| error.to_string())?
            .with_root_certificates(roots)
            .with_no_client_auth();
        let client = reqwest::Client::builder()
            .tls_backend_preconfigured(tls)
            .timeout(Duration::from_secs(10))
            .build()
            .map_err(|error| error.to_string())?;
        Ok(Self { client, config })
    }
}

async fn send_http_push(
    client: &reqwest::Client,
    config: &WebPushConfig,
    subscription: &StoredSubscription,
    payload: &PushPayload,
) -> PushOutcome {
    let Ok(origin) = endpoint_origin(&subscription.endpoint) else {
        return PushOutcome::Failed;
    };
    let Ok(plaintext) = serde_json::to_vec(payload) else {
        return PushOutcome::Failed;
    };
    let Ok(encrypted) =
        encrypt_web_push_payload(&subscription.p256dh, &subscription.auth, &plaintext)
    else {
        return PushOutcome::Failed;
    };
    let Ok(authorization) = build_vapid_authorization(config, &origin, Utc::now()) else {
        return PushOutcome::Failed;
    };
    let result = client
        .post(&subscription.endpoint)
        .header("TTL", payload.ttl().to_string())
        .header("Urgency", payload.urgency())
        .header("Content-Encoding", "aes128gcm")
        .header("Content-Type", "application/octet-stream")
        .header("Authorization", authorization)
        .body(encrypted)
        .send()
        .await;
    match result {
        Ok(response) if response.status().is_success() => PushOutcome::Delivered,
        Ok(response) if matches!(response.status().as_u16(), 404 | 410) => PushOutcome::Gone,
        _ => PushOutcome::Failed,
    }
}

impl PushSender for HttpPushSender {
    fn send(&self, subscription: StoredSubscription, payload: PushPayload) -> PushFuture<'_> {
        Box::pin(async move {
            send_http_push(&self.client, &self.config, &subscription, &payload).await
        })
    }
}

/// Build the `Authorization: vapid t=<ES256 JWT>, k=<public key>` header value.
pub fn build_vapid_authorization(
    config: &WebPushConfig,
    audience: &str,
    now: DateTime<Utc>,
) -> Result<String, String> {
    let private_bytes = decode_base64url(&config.private_key)?;
    if private_bytes.len() != 32 {
        return Err("invalid VAPID private key".to_owned());
    }
    let signing_key = SigningKey::from_slice(&private_bytes)
        .map_err(|_| "invalid VAPID private key".to_owned())?;
    let exp = now
        .timestamp()
        .checked_add(VAPID_TOKEN_TTL_SECS)
        .ok_or_else(|| "VAPID token expiry overflow".to_owned())?;
    let header = serde_json::to_vec(&serde_json::json!({
        "typ": "JWT",
        "alg": "ES256"
    }))
    .map_err(|error| error.to_string())?;
    let claims = serde_json::to_vec(&serde_json::json!({
        "aud": audience,
        "exp": exp,
        "sub": config.subject
    }))
    .map_err(|error| error.to_string())?;
    let signing_input = format!(
        "{}.{}",
        base64url_encode(&header),
        base64url_encode(&claims)
    );
    let signature: Signature = signing_key.sign(signing_input.as_bytes());
    let signature_b64 = base64url_encode(signature.to_bytes().as_slice());
    let token = format!("{signing_input}.{signature_b64}");
    Ok(format!("vapid t={token}, k={}", config.public_key))
}

/// Encrypt plaintext using Web Push RFC 8291 `aes128gcm` (single record).
pub fn encrypt_web_push_payload(
    p256dh: &str,
    auth: &str,
    plaintext: &[u8],
) -> Result<Vec<u8>, String> {
    let ua_public_bytes = decode_base64url(p256dh)?;
    if ua_public_bytes.len() != P256_PUBLIC_KEY_BYTES || ua_public_bytes.first() != Some(&0x04) {
        return Err("invalid p256dh key".to_owned());
    }
    let ua_public = p256::PublicKey::from_sec1_bytes(&ua_public_bytes)
        .map_err(|_| "invalid p256dh key".to_owned())?;
    let auth_secret = decode_base64url(auth)?;
    if auth_secret.len() != AUTH_SECRET_BYTES {
        return Err("invalid auth secret".to_owned());
    }

    let ephemeral_secret = p256::SecretKey::random(&mut rand::rngs::OsRng);
    let ephemeral_public = ephemeral_secret.public_key();
    let ephemeral_public_bytes = ephemeral_public.to_encoded_point(false);
    let as_public_bytes = ephemeral_public_bytes.as_bytes();
    let shared =
        p256::ecdh::diffie_hellman(ephemeral_secret.to_nonzero_scalar(), ua_public.as_affine());
    let shared_secret = shared.raw_secret_bytes();

    // IKM = HKDF(salt=auth_secret, IKM=ecdh_secret, info="WebPush: info\0" || ua_pub || as_pub)
    let mut ikm_info = Vec::with_capacity("WebPush: info\0".len() + P256_PUBLIC_KEY_BYTES * 2);
    ikm_info.extend_from_slice(b"WebPush: info\0");
    ikm_info.extend_from_slice(&ua_public_bytes);
    ikm_info.extend_from_slice(as_public_bytes);
    let mut ikm = [0u8; 32];
    Hkdf::<Sha256>::new(Some(auth_secret.as_slice()), shared_secret.as_slice())
        .expand(&ikm_info, &mut ikm)
        .map_err(|_| "HKDF IKM derivation failed".to_owned())?;

    let mut salt = [0u8; 16];
    let mut rng = rand::rngs::OsRng;
    rng.fill_bytes(&mut salt);
    let hkdf = Hkdf::<Sha256>::new(Some(&salt), &ikm);
    let mut cek = [0u8; 16];
    hkdf.expand(b"Content-Encoding: aes128gcm\0", &mut cek)
        .map_err(|_| "HKDF CEK derivation failed".to_owned())?;
    let mut nonce = [0u8; 12];
    hkdf.expand(b"Content-Encoding: nonce\0", &mut nonce)
        .map_err(|_| "HKDF nonce derivation failed".to_owned())?;

    let cipher =
        Aes128Gcm::new_from_slice(&cek).map_err(|_| "AES key initialization failed".to_owned())?;
    let mut padded = Vec::with_capacity(plaintext.len() + 1);
    padded.extend_from_slice(plaintext);
    padded.push(0x02); // final-record padding delimiter
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&nonce), padded.as_slice())
        .map_err(|_| "AES-GCM encryption failed".to_owned())?;

    let mut output = Vec::with_capacity(16 + 4 + 1 + P256_PUBLIC_KEY_BYTES + ciphertext.len());
    output.extend_from_slice(&salt);
    output.extend_from_slice(&AES128GCM_RECORD_SIZE.to_be_bytes());
    output.push(P256_PUBLIC_KEY_BYTES as u8);
    output.extend_from_slice(as_public_bytes);
    output.extend_from_slice(&ciphertext);
    Ok(output)
}

/// Load all subscriptions for a user (oldest first).
pub(crate) async fn list_subscriptions_for_user(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<StoredSubscription>, sqlx::Error> {
    let rows: Vec<(Uuid, Uuid, String, String, String)> = sqlx::query_as(
        "SELECT id, user_id, endpoint, p256dh, auth \
         FROM web_push_subscriptions \
         WHERE user_id = $1 \
         ORDER BY created_at ASC, id ASC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, user_id, endpoint, p256dh, auth)| StoredSubscription {
            id,
            user_id,
            endpoint,
            p256dh,
            auth,
        })
        .collect())
}

/// Spawn best-effort Web Push notifications to one user's subscriptions.
///
/// Does nothing when Web Push is disabled. Loads subscriptions in a background
/// task so REST latency is unaffected; failures are logged with ids only and
/// never propagate. `Gone` subscriptions are deleted.
pub(crate) fn spawn_push_to_user(state: &AppState, user_id: Uuid, payload: PushPayload) {
    if state.web_push.is_none() {
        return;
    }
    let state = state.clone();
    tokio::spawn(async move {
        let subscriptions = match list_subscriptions_for_user(&state.pool, user_id).await {
            Ok(subscriptions) => subscriptions,
            Err(error) => {
                tracing::warn!(%error, %user_id, "failed to load web push subscriptions");
                return;
            }
        };
        if subscriptions.is_empty() {
            return;
        }
        for subscription in subscriptions {
            let subscription_id = subscription.id;
            let outcome = state.push_sender.send(subscription, payload.clone()).await;
            match outcome {
                PushOutcome::Delivered => {}
                PushOutcome::Gone => {
                    if let Err(error) = sqlx::query(
                        "DELETE FROM web_push_subscriptions WHERE id = $1 AND user_id = $2",
                    )
                    .bind(subscription_id)
                    .bind(user_id)
                    .execute(&state.pool)
                    .await
                    {
                        tracing::warn!(%error, %subscription_id, %user_id, "failed to delete gone web push subscription");
                    }
                }
                PushOutcome::Failed => {
                    tracing::warn!(%subscription_id, %user_id, "web push delivery failed");
                }
            }
        }
    });
}

/// Spawn best-effort Web Push notifications for a newly ringing call.
pub(crate) fn spawn_call_ring_push_notifications(
    state: &AppState,
    call_id: Uuid,
    caller_id: Uuid,
    callee_id: Uuid,
    caller_name: String,
    video: bool,
) {
    spawn_push_to_user(
        state,
        callee_id,
        PushPayload::call_ring(call_id, caller_id, caller_name, video),
    );
}

/// Spawn best-effort Web Push notifications for a newly sent direct message.
pub(crate) fn spawn_dm_message_push_notifications(
    state: &AppState,
    peer_id: Uuid,
    conversation_id: Uuid,
    message_id: Uuid,
    sender_id: Uuid,
    sender_name: String,
) {
    spawn_push_to_user(
        state,
        peer_id,
        PushPayload::dm_message(conversation_id, message_id, sender_id, sender_name),
    );
}

#[cfg(test)]
mod tests {
    use base64::engine::general_purpose::URL_SAFE;
    use chrono::TimeZone;
    use p256::ecdsa::VerifyingKey;
    use p256::ecdsa::signature::Verifier as _;
    use serde_json::json;

    use super::*;

    fn test_raw_keypair() -> (Vec<u8>, Vec<u8>, String, String) {
        let signing = SigningKey::random(&mut rand::rngs::OsRng);
        let public = signing
            .verifying_key()
            .to_encoded_point(false)
            .as_bytes()
            .to_vec();
        let private = signing.to_bytes().to_vec();
        let p256dh = base64url_encode(&public);
        let auth = base64url_encode(&[7u8; 16]);
        (public, private, p256dh, auth)
    }

    #[test]
    fn base64url_decodes_url_safe_and_padded_variants() {
        let bytes = (0u8..65).collect::<Vec<_>>();
        let unpadded = URL_SAFE_NO_PAD.encode(&bytes);
        let padded = URL_SAFE.encode(&bytes);
        assert!(padded.ends_with('='));
        assert_eq!(decode_base64url(&unpadded).unwrap(), bytes);
        assert_eq!(decode_base64url(&padded).unwrap(), bytes);
        assert!(decode_base64url("!!!not-base64!!!").is_err());
        assert!(decode_base64url("").is_err());
        assert!(decode_base64url("YWJjZA").is_ok());
        assert!(decode_base64url("YW JjZA").is_err());
    }

    #[test]
    fn subscription_validation_and_endpoint_hashing() {
        assert!(validate_endpoint("https://push.example.com/sub/abc").is_ok());
        assert!(validate_endpoint("https://push.example.com:8443/sub").is_ok());
        assert!(validate_endpoint("http://push.example.com/sub").is_err());
        assert!(validate_endpoint("not-a-url").is_err());
        assert!(validate_endpoint("").is_err());
        assert!(validate_endpoint("https://push.example.com/a b").is_err());
        let too_long = format!("https://example.com/{}", "a".repeat(2048));
        assert!(validate_endpoint(&too_long).is_err());

        let (_, _, p256dh, auth) = test_raw_keypair();
        assert!(validate_p256dh(&p256dh).is_ok());
        assert!(validate_auth_secret(&auth).is_ok());
        assert!(validate_p256dh(&base64url_encode(&[0x04; 64])).is_err());
        let mut wrong_prefix = vec![0x04; 65];
        wrong_prefix[0] = 0x03;
        assert!(validate_p256dh(&base64url_encode(&wrong_prefix)).is_err());
        assert!(validate_auth_secret(&base64url_encode(&[1u8; 15])).is_err());
        assert!(validate_p256dh("!!!").is_err());

        let h1 = endpoint_hash("https://push.example.com/sub/abc");
        let h2 = endpoint_hash("https://push.example.com/sub/abc");
        let h3 = endpoint_hash("https://push.example.com/sub/def");
        assert_eq!(h1, h2);
        assert_ne!(h1, h3);
        assert_eq!(h1.len(), 32);

        assert_eq!(
            endpoint_origin("https://push.example.com:8443/sub").unwrap(),
            "https://push.example.com:8443"
        );
        assert_eq!(
            endpoint_origin("https://push.example.com/sub").unwrap(),
            "https://push.example.com"
        );
    }

    #[test]
    fn payload_json_shape_and_url_encoding() {
        let call_id = Uuid::from_u128(0x1234);
        let caller_id = Uuid::from_u128(0x5678);
        let voice = PushPayload::call_ring(call_id, caller_id, "Alice", false);
        let value = serde_json::to_value(&voice).unwrap();
        assert_eq!(
            value,
            json!({
                "type": "call.ring",
                "call_id": call_id,
                "caller_id": caller_id,
                "caller_name": "Alice",
                "video": false,
                "url": format!("/?call={call_id}&from={caller_id}&video=0")
            })
        );
        let video = PushPayload::call_ring(call_id, caller_id, "Alice", true);
        let value = serde_json::to_value(&video).unwrap();
        assert_eq!(
            value["url"],
            format!("/?call={call_id}&from={caller_id}&video=1")
        );
        assert_eq!(value["video"], true);
        assert_eq!(voice.ttl(), 60);
        assert_eq!(voice.urgency(), "high");

        let conversation_id = Uuid::from_u128(0x9abc);
        let message_id = Uuid::from_u128(0xdef0);
        let dm = PushPayload::dm_message(conversation_id, message_id, caller_id, "Alice");
        let value = serde_json::to_value(&dm).unwrap();
        assert_eq!(
            value,
            json!({
                "type": "dm.message",
                "conversation_id": conversation_id,
                "message_id": message_id,
                "sender_id": caller_id,
                "sender_name": "Alice",
                "url": format!("/?dm={conversation_id}")
            })
        );
        assert!(value.get("content").is_none());
        assert_eq!(dm.ttl(), 3600);
        assert_eq!(dm.urgency(), "normal");
    }

    #[test]
    fn vapid_authorization_es256_verifies_with_public_key() {
        let (public, private, _, _) = test_raw_keypair();
        let config = WebPushConfig {
            public_key: base64url_encode(&public),
            private_key: base64url_encode(&private),
            subject: "mailto:dev@vimto.local".to_owned(),
        };
        let now = Utc.with_ymd_and_hms(2027, 1, 15, 8, 0, 0).unwrap();
        let header = build_vapid_authorization(&config, "https://push.example.com:8443", now)
            .expect("vapid header");
        let rest = header.strip_prefix("vapid ").expect("vapid scheme prefix");
        let (t_part, k_part) = rest.split_once(", k=").expect("vapid k param");
        let token = t_part.strip_prefix("t=").expect("vapid t param");
        assert_eq!(k_part, config.public_key);

        let parts: Vec<&str> = token.split('.').collect();
        assert_eq!(parts.len(), 3);
        let jwt_header: serde_json::Value =
            serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[0]).unwrap()).unwrap();
        assert_eq!(jwt_header, json!({ "typ": "JWT", "alg": "ES256" }));
        let claims: serde_json::Value =
            serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[1]).unwrap()).unwrap();
        assert_eq!(
            claims,
            json!({
                "aud": "https://push.example.com:8443",
                "exp": now.timestamp() + VAPID_TOKEN_TTL_SECS,
                "sub": "mailto:dev@vimto.local"
            })
        );
        assert_eq!(claims["exp"].as_i64().unwrap(), now.timestamp() + 12 * 3600);
        assert!(claims["exp"].as_i64().unwrap() <= now.timestamp() + 24 * 3600);

        let signature_bytes = URL_SAFE_NO_PAD.decode(parts[2]).unwrap();
        assert_eq!(signature_bytes.len(), 64);
        let verifying = VerifyingKey::from_sec1_bytes(&public).unwrap();
        let signature = Signature::from_slice(&signature_bytes).unwrap();
        verifying
            .verify(format!("{}.{}", parts[0], parts[1]).as_bytes(), &signature)
            .expect("ES256 JWT signature verifies with VAPID public key");
    }

    #[test]
    fn aes128gcm_encrypts_to_recipient_decryptable_payload() {
        let (ua_public, ua_private, p256dh, auth_b64) = test_raw_keypair();
        let ua_secret = p256::SecretKey::from_slice(&ua_private).unwrap();
        let auth_secret = decode_base64url(&auth_b64).unwrap();
        let plaintext = br#"{"type":"call.ring","test":true}"#;
        let encrypted = encrypt_web_push_payload(&p256dh, &auth_b64, plaintext).unwrap();

        assert_eq!(&encrypted[0..16].len(), &16);
        assert_eq!(
            u32::from_be_bytes(encrypted[16..20].try_into().unwrap()),
            4096
        );
        assert_eq!(encrypted[20], 65);
        let as_public = &encrypted[21..21 + 65];
        assert_eq!(as_public[0], 0x04);
        let salt = &encrypted[0..16];
        let ciphertext = &encrypted[86..];

        let as_key = p256::PublicKey::from_sec1_bytes(as_public).unwrap();
        let shared = p256::ecdh::diffie_hellman(ua_secret.to_nonzero_scalar(), as_key.as_affine());
        let mut ikm_info = b"WebPush: info\0".to_vec();
        ikm_info.extend_from_slice(&ua_public);
        ikm_info.extend_from_slice(as_public);
        let mut ikm = [0u8; 32];
        Hkdf::<Sha256>::new(Some(&auth_secret), shared.raw_secret_bytes().as_slice())
            .expand(&ikm_info, &mut ikm)
            .unwrap();
        let hkdf = Hkdf::<Sha256>::new(Some(salt), &ikm);
        let mut cek = [0u8; 16];
        hkdf.expand(b"Content-Encoding: aes128gcm\0", &mut cek)
            .unwrap();
        let mut nonce = [0u8; 12];
        hkdf.expand(b"Content-Encoding: nonce\0", &mut nonce)
            .unwrap();
        let cipher = Aes128Gcm::new_from_slice(&cek).unwrap();
        let mut decrypted = cipher
            .decrypt(Nonce::from_slice(&nonce), ciphertext)
            .unwrap();
        assert_eq!(decrypted.pop(), Some(0x02));
        assert_eq!(decrypted, plaintext);
    }

    #[test]
    fn eviction_keeps_newest_and_breaks_ties_by_id() {
        let base = Utc.with_ymd_and_hms(2027, 1, 15, 8, 0, 0).unwrap();
        let id1 = Uuid::from_u128(1);
        let id2 = Uuid::from_u128(2);
        let id3 = Uuid::from_u128(3);
        let id4 = Uuid::from_u128(4);
        let rows = vec![
            (id3, base + chrono::Duration::seconds(30)),
            (id2, base + chrono::Duration::seconds(10)),
            (id1, base + chrono::Duration::seconds(10)),
            (id4, base + chrono::Duration::seconds(40)),
        ];
        assert_eq!(evict_oldest_subscription_ids(&rows, 4), Vec::<Uuid>::new());
        assert_eq!(evict_oldest_subscription_ids(&rows, 2), vec![id1, id2]);
        assert_eq!(evict_oldest_subscription_ids(&rows, 1), vec![id1, id2, id3]);
    }
}
