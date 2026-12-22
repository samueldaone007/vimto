//! Web Push backend integration tests: config, subscription validation/upsert/
//! cap/delete/rate-limit, and call ring push delivery + Gone cleanup.

use std::collections::HashSet;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{HeaderMap, Method, Request, StatusCode, header},
};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::DateTime;
use http_body_util::BodyExt;
use p256::ecdsa::SigningKey;
use serde_json::{Value, json};
use sqlx::{PgPool, postgres::PgPoolOptions};
use tokio::sync::OnceCell;
use tower::ServiceExt;
use uuid::Uuid;
use vimto_api::{
    AppState, build_app,
    config::{Config, WebPushConfig},
    push::{PushFuture, PushOutcome, PushPayload, PushSender, StoredSubscription},
    rate_limit::{RateLimitConfig, RateLimits},
    run_migrations,
};

const TEST_REGISTRATION_CODE: &str = "test-registration-code-123";
const TEST_JWT_SECRET: &str = "test-jwt-secret-that-is-at-least-32-bytes-long";
const TEST_LIVEKIT_URL: &str = "ws://127.0.0.1:7880";
const TEST_LIVEKIT_API_KEY: &str = "devkey";
const TEST_LIVEKIT_API_SECRET: &str = "vimto_dev_livekit_secret_0123456789abcdef";
const TEST_PASSWORD: &str = "correct-horse-battery";

#[derive(Debug, Default)]
struct MockPushSender {
    sent: Mutex<Vec<(StoredSubscription, PushPayload)>>,
    gone_endpoints: Mutex<HashSet<String>>,
}

impl MockPushSender {
    fn sent(&self) -> Vec<(StoredSubscription, PushPayload)> {
        self.sent.lock().expect("sent lock").clone()
    }

    fn clear(&self) {
        self.sent.lock().expect("sent lock").clear();
    }

    fn set_gone(&self, endpoint: &str) {
        self.gone_endpoints
            .lock()
            .expect("gone lock")
            .insert(endpoint.to_owned());
    }
}

impl PushSender for MockPushSender {
    fn send(&self, subscription: StoredSubscription, payload: PushPayload) -> PushFuture<'_> {
        Box::pin(async move {
            let gone = self
                .gone_endpoints
                .lock()
                .expect("gone lock")
                .contains(&subscription.endpoint);
            self.sent
                .lock()
                .expect("sent lock")
                .push((subscription, payload));
            if gone {
                PushOutcome::Gone
            } else {
                PushOutcome::Delivered
            }
        })
    }
}

fn database_url() -> String {
    if let Ok(url) = std::env::var("DATABASE_URL")
        && !url.trim().is_empty()
    {
        return url;
    }
    let env_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.env");
    dotenvy::from_path(&env_path).unwrap_or_else(|error| {
        panic!(
            "DATABASE_URL must be set or loadable from {}: {error}",
            env_path.display()
        )
    });
    std::env::var("DATABASE_URL").expect("DATABASE_URL must be set in the environment or root .env")
}

async fn pool() -> PgPool {
    static MIGRATED: OnceCell<()> = OnceCell::const_new();
    let url = database_url();
    MIGRATED
        .get_or_init(|| async {
            let _ = tracing_subscriber::fmt()
                .with_env_filter(
                    tracing_subscriber::EnvFilter::try_from_default_env()
                        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("error")),
                )
                .with_test_writer()
                .try_init();
            let admin = PgPoolOptions::new()
                .max_connections(1)
                .acquire_timeout(Duration::from_secs(5))
                .connect(&url)
                .await
                .expect("test database should be reachable (start dev Postgres first)");
            run_migrations(&admin)
                .await
                .expect("embedded migrations should apply cleanly");
            admin.close().await;
        })
        .await;
    PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(10))
        .connect(&url)
        .await
        .expect("test database should be reachable (start dev Postgres first)")
}

fn test_config(tweak: impl FnOnce(&mut Config)) -> Config {
    let mut config = Config::from_lookup(|key| match key {
        "DATABASE_URL" => Some(database_url()),
        "VIMTO_REGISTRATION_CODE" => Some(TEST_REGISTRATION_CODE.to_owned()),
        "VIMTO_JWT_SECRET" => Some(TEST_JWT_SECRET.to_owned()),
        "LIVEKIT_URL" => Some(TEST_LIVEKIT_URL.to_owned()),
        "LIVEKIT_API_KEY" => Some(TEST_LIVEKIT_API_KEY.to_owned()),
        "LIVEKIT_API_SECRET" => Some(TEST_LIVEKIT_API_SECRET.to_owned()),
        _ => None,
    })
    .expect("test configuration should be valid");
    config.rate_limits = RateLimits {
        register_per_ip: RateLimitConfig::new(10_000, 3600),
        login_per_ip: RateLimitConfig::new(10_000, 300),
        login_per_username: RateLimitConfig::new(10_000, 300),
        refresh_per_ip: RateLimitConfig::new(10_000, 300),
        join_per_ip: RateLimitConfig::new(10_000, 300),
        ws_ticket_per_user: RateLimitConfig::new(10_000, 300),
        message_send_per_user: RateLimitConfig::new(10_000, 60),
        friend_request_per_user: RateLimitConfig::new(10_000, 3600),
        user_search_per_user: RateLimitConfig::new(10_000, 60),
        voice_join_per_user: RateLimitConfig::new(10_000, 300),
        call_create_per_user: RateLimitConfig::new(10_000, 300),
        push_subscribe_per_user: RateLimitConfig::new(10_000, 3600),
        dm_open_per_user: RateLimitConfig::new(10_000, 3600),
        dm_send_per_user: RateLimitConfig::new(10_000, 60),
    };
    tweak(&mut config);
    config
}

fn generated_vapid_config() -> WebPushConfig {
    let signing = SigningKey::random(&mut rand::rngs::OsRng);
    let public = signing.verifying_key().to_encoded_point(false);
    WebPushConfig {
        public_key: URL_SAFE_NO_PAD.encode(public.as_bytes()),
        private_key: URL_SAFE_NO_PAD.encode(signing.to_bytes()),
        subject: "mailto:test@vimto.local".to_owned(),
    }
}

struct PushEnv {
    app: Router,
    pool: PgPool,
    mock: Arc<MockPushSender>,
    public_key: Option<String>,
}

async fn start_env(web_push_enabled: bool, tweak: impl FnOnce(&mut Config)) -> PushEnv {
    let pool = pool().await;
    let mut config = test_config(tweak);
    let public_key = if web_push_enabled {
        let vapid = config
            .web_push
            .clone()
            .unwrap_or_else(generated_vapid_config);
        let public_key = vapid.public_key.clone();
        config.web_push = Some(vapid);
        Some(public_key)
    } else {
        config.web_push = None;
        None
    };
    let mock = Arc::new(MockPushSender::default());
    let state = {
        let mut state = AppState::new(pool.clone(), &config);
        let sender: Arc<dyn PushSender> = mock.clone();
        state.push_sender = sender;
        state
    };
    PushEnv {
        app: build_app(state, &config),
        pool,
        mock,
        public_key,
    }
}

fn default_ip() -> SocketAddr {
    SocketAddr::from(([127, 0, 0, 1], 40_000))
}

struct TestResponse {
    status: StatusCode,
    headers: HeaderMap,
    body: Value,
    raw: Vec<u8>,
}

impl TestResponse {
    fn error_code(&self) -> &str {
        self.body["error"]["code"].as_str().unwrap_or_default()
    }

    fn error_message(&self) -> &str {
        self.body["error"]["message"].as_str().unwrap_or_default()
    }

    fn retry_after(&self) -> u64 {
        self.headers
            .get(header::RETRY_AFTER)
            .expect("Retry-After header should be present")
            .to_str()
            .expect("Retry-After should be ASCII")
            .parse()
            .expect("Retry-After should be whole seconds")
    }

    fn cache_control(&self) -> Option<&str> {
        self.headers
            .get(header::CACHE_CONTROL)
            .and_then(|value| value.to_str().ok())
    }
}

fn build_request(
    method: Method,
    uri: &str,
    body: Option<Value>,
    bearer: Option<&str>,
    extra_headers: &[(&str, &str)],
) -> Request<Body> {
    let mut builder = Request::builder().method(method).uri(uri);
    if body.is_some() {
        builder = builder.header(header::CONTENT_TYPE, "application/json");
    }
    if let Some(token) = bearer {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    for (name, value) in extra_headers {
        builder = builder.header(*name, *value);
    }
    let body = match body {
        Some(value) => Body::from(serde_json::to_vec(&value).expect("body serializes")),
        None => Body::empty(),
    };
    let mut request = builder.body(body).expect("request should build");
    request.extensions_mut().insert(ConnectInfo(default_ip()));
    request
}

async fn send_with(app: &Router, request: Request<Body>) -> TestResponse {
    let response = app
        .clone()
        .oneshot(request)
        .await
        .expect("router should respond without a service error");
    let status = response.status();
    let headers = response.headers().clone();
    let raw = response
        .into_body()
        .collect()
        .await
        .expect("response body should be readable")
        .to_bytes()
        .to_vec();
    let body = if raw.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&raw).unwrap_or_else(|error| {
            panic!(
                "response body should be JSON ({error}): {}",
                String::from_utf8_lossy(&raw)
            )
        })
    };
    TestResponse {
        status,
        headers,
        body,
        raw,
    }
}

async fn post_json(app: &Router, uri: &str, body: Value) -> TestResponse {
    send_with(app, build_request(Method::POST, uri, Some(body), None, &[])).await
}

async fn post_auth(
    app: &Router,
    uri: &str,
    body: Option<Value>,
    token: Option<&str>,
    extra_headers: &[(&str, &str)],
) -> TestResponse {
    send_with(
        app,
        build_request(Method::POST, uri, body, token, extra_headers),
    )
    .await
}

async fn delete_auth(
    app: &Router,
    uri: &str,
    body: Option<Value>,
    token: Option<&str>,
) -> TestResponse {
    send_with(app, build_request(Method::DELETE, uri, body, token, &[])).await
}

async fn get_auth(app: &Router, uri: &str, token: Option<&str>) -> TestResponse {
    send_with(app, build_request(Method::GET, uri, None, token, &[])).await
}

async fn put_auth(app: &Router, uri: &str, token: &str) -> TestResponse {
    send_with(app, build_request(Method::PUT, uri, None, Some(token), &[])).await
}

fn sorted_keys(value: &Value) -> Vec<String> {
    let mut keys: Vec<String> = value
        .as_object()
        .expect("expected JSON object")
        .keys()
        .cloned()
        .collect();
    keys.sort();
    keys
}

fn unique_username() -> String {
    format!("u_{}", &Uuid::new_v4().simple().to_string()[..16])
}

struct TestUser {
    id: String,
    access: String,
    display_name: String,
}

async fn new_user(app: &Router, display_name: &str) -> TestUser {
    let username = unique_username();
    let register = post_json(
        app,
        "/v1/auth/register",
        json!({
            "username": &username,
            "display_name": display_name,
            "password": TEST_PASSWORD,
            "registration_code": TEST_REGISTRATION_CODE,
        }),
    )
    .await;
    assert_eq!(
        register.status,
        StatusCode::CREATED,
        "register failed: {}",
        String::from_utf8_lossy(&register.raw)
    );
    let login = post_json(
        app,
        "/v1/auth/login",
        json!({ "username": &username, "password": TEST_PASSWORD }),
    )
    .await;
    assert_eq!(
        login.status,
        StatusCode::OK,
        "login failed: {}",
        String::from_utf8_lossy(&login.raw)
    );
    TestUser {
        id: register.body["user"]["id"]
            .as_str()
            .expect("user id")
            .to_owned(),
        access: login.body["access_token"]
            .as_str()
            .expect("access token")
            .to_owned(),
        display_name: display_name.to_owned(),
    }
}

async fn make_friends(app: &Router, requester: &TestUser, target: &TestUser) {
    let request = post_auth(
        app,
        "/v1/friends/requests",
        Some(json!({ "user_id": target.id })),
        Some(&requester.access),
        &[],
    )
    .await;
    assert_eq!(
        request.status,
        StatusCode::CREATED,
        "friend request failed: {}",
        String::from_utf8_lossy(&request.raw)
    );
    let request_id = request.body["request"]["id"]
        .as_str()
        .expect("request id")
        .to_owned();
    let accept = post_auth(
        app,
        &format!("/v1/friends/requests/{request_id}/accept"),
        None,
        Some(&target.access),
        &[],
    )
    .await;
    assert_eq!(
        accept.status,
        StatusCode::OK,
        "friend accept failed: {}",
        String::from_utf8_lossy(&accept.raw)
    );
}

fn valid_p256dh(tag: u8) -> String {
    let mut bytes = [tag; 65];
    bytes[0] = 0x04;
    URL_SAFE_NO_PAD.encode(bytes)
}

fn valid_auth(tag: u8) -> String {
    URL_SAFE_NO_PAD.encode([tag; 16])
}

fn unique_endpoint(label: &str) -> String {
    format!(
        "https://push.example.test/{label}/{}",
        Uuid::new_v4().simple()
    )
}

fn subscription_payload(endpoint: &str, p256dh: &str, auth: &str) -> Value {
    json!({
        "endpoint": endpoint,
        "keys": { "p256dh": p256dh, "auth": auth },
        "expirationTime": null
    })
}

async fn subscribe(app: &Router, user: &TestUser, endpoint: &str, tag: u8) -> TestResponse {
    post_auth(
        app,
        "/v1/push/subscriptions",
        Some(subscription_payload(
            endpoint,
            &valid_p256dh(tag),
            &valid_auth(tag),
        )),
        Some(&user.access),
        &[],
    )
    .await
}

async fn count_rows_for_user(pool: &PgPool, user_id: &str) -> i64 {
    let user_uuid = Uuid::parse_str(user_id).expect("user uuid");
    sqlx::query_scalar("SELECT count(*) FROM web_push_subscriptions WHERE user_id = $1")
        .bind(user_uuid)
        .fetch_one(pool)
        .await
        .expect("count subscriptions")
}

async fn wait_until<F>(mut condition: F, label: &str)
where
    F: FnMut() -> bool,
{
    let deadline = tokio::time::Instant::now() + Duration::from_secs(3);
    loop {
        if condition() {
            return;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "timed out waiting for {label}"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

async fn wait_for_subscription_gone(pool: &PgPool, endpoint: &str) {
    use sha2::Digest;
    let hash = sha2::Sha256::digest(endpoint.as_bytes()).to_vec();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(3);
    loop {
        let count: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM web_push_subscriptions WHERE endpoint_hash = $1",
        )
        .bind(&hash)
        .fetch_one(pool)
        .await
        .expect("count endpoint");
        if count == 0 {
            return;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "timed out waiting for Gone subscription cleanup"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

async fn subscription_row_owner(
    pool: &PgPool,
    endpoint: &str,
) -> Option<(Uuid, String, String, Option<String>)> {
    use sha2::Digest;
    let hash = sha2::Sha256::digest(endpoint.as_bytes()).to_vec();
    sqlx::query_as(
        "SELECT user_id, p256dh, auth, user_agent FROM web_push_subscriptions WHERE endpoint_hash = $1",
    )
    .bind(&hash)
    .fetch_optional(pool)
    .await
    .expect("lookup subscription")
}

async fn start_call(
    app: &Router,
    caller: &TestUser,
    callee: &TestUser,
    video: bool,
) -> TestResponse {
    post_auth(
        app,
        "/v1/calls",
        Some(json!({ "callee_id": callee.id, "video": video })),
        Some(&caller.access),
        &[],
    )
    .await
}

async fn cancel_call(app: &Router, caller: &TestUser, call_id: &str) -> TestResponse {
    post_auth(
        app,
        &format!("/v1/calls/{call_id}/cancel"),
        None,
        Some(&caller.access),
        &[],
    )
    .await
}

fn assert_ring_payload(payload: &PushPayload, call_id: &str, caller: &TestUser, video: bool) {
    assert_eq!(payload.event_type, "call.ring");
    assert_eq!(payload.call_id.expect("call_id").to_string(), call_id);
    assert_eq!(payload.caller_id.expect("caller_id").to_string(), caller.id);
    assert_eq!(
        payload.caller_name.as_deref(),
        Some(caller.display_name.as_str())
    );
    assert_eq!(payload.video, Some(video));
    assert_eq!(
        payload.url,
        format!(
            "/?call={call_id}&from={}&video={}",
            caller.id,
            if video { 1 } else { 0 }
        )
    );
    assert_eq!(payload.ttl(), 60);
    assert_eq!(payload.urgency(), "high");
    let value = serde_json::to_value(payload).expect("serialize payload");
    assert_eq!(
        sorted_keys(&value),
        vec![
            "call_id",
            "caller_id",
            "caller_name",
            "type",
            "url",
            "video"
        ]
    );
}

// ---------------------------------------------------------------------------
// 1-2. Disabled/enabled config + auth
// ---------------------------------------------------------------------------

#[tokio::test]
async fn disabled_config_returns_false_503_and_creates_call_without_push() {
    let env = start_env(false, |_| {}).await;
    let a = new_user(&env.app, "Disabled Caller").await;
    let b = new_user(&env.app, "Disabled Callee").await;
    make_friends(&env.app, &a, &b).await;

    let config = get_auth(&env.app, "/v1/push/config", Some(&a.access)).await;
    assert_eq!(config.status, StatusCode::OK);
    assert_eq!(config.cache_control(), Some("no-store"));
    assert_eq!(sorted_keys(&config.body), vec!["enabled", "public_key"]);
    assert_eq!(config.body, json!({ "enabled": false, "public_key": null }));
    let tokenless_config = get_auth(&env.app, "/v1/push/config", None).await;
    assert_eq!(tokenless_config.status, StatusCode::UNAUTHORIZED);

    let endpoint = unique_endpoint("disabled");
    let body = subscription_payload(&endpoint, &valid_p256dh(1), &valid_auth(1));
    let subscribe_resp = post_auth(
        &env.app,
        "/v1/push/subscriptions",
        Some(body.clone()),
        Some(&a.access),
        &[],
    )
    .await;
    assert_eq!(subscribe_resp.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(subscribe_resp.error_code(), "SERVICE_UNAVAILABLE");
    assert_eq!(subscribe_resp.error_message(), "Web push is not enabled");
    assert_eq!(subscribe_resp.cache_control(), Some("no-store"));

    let delete_resp = delete_auth(
        &env.app,
        "/v1/push/subscriptions",
        Some(json!({ "endpoint": endpoint })),
        Some(&a.access),
    )
    .await;
    assert_eq!(delete_resp.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(delete_resp.error_code(), "SERVICE_UNAVAILABLE");
    assert_eq!(delete_resp.error_message(), "Web push is not enabled");

    // Creating a call still works and triggers zero pushes.
    let call = start_call(&env.app, &a, &b, false).await;
    assert_eq!(
        call.status,
        StatusCode::CREATED,
        "call failed: {}",
        String::from_utf8_lossy(&call.raw)
    );
    let call_id = call.body["call"]["id"].as_str().unwrap().to_owned();
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert!(env.mock.sent().is_empty());
    let cancelled = cancel_call(&env.app, &a, &call_id).await;
    assert_eq!(cancelled.status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn enabled_config_and_tokenless_auth_on_all_push_routes() {
    let env = start_env(true, |_| {}).await;
    let user = new_user(&env.app, "Push Config User").await;
    let expected_key = env.public_key.clone().expect("public key");

    let config = get_auth(&env.app, "/v1/push/config", Some(&user.access)).await;
    assert_eq!(config.status, StatusCode::OK);
    assert_eq!(config.cache_control(), Some("no-store"));
    assert_eq!(sorted_keys(&config.body), vec!["enabled", "public_key"]);
    assert_eq!(
        config.body,
        json!({ "enabled": true, "public_key": expected_key })
    );
    assert_eq!(expected_key.len(), 87);

    let endpoint = unique_endpoint("tokenless");
    let body = subscription_payload(&endpoint, &valid_p256dh(2), &valid_auth(2));
    assert_eq!(
        get_auth(&env.app, "/v1/push/config", None).await.status,
        StatusCode::UNAUTHORIZED
    );
    let post_none = post_auth(&env.app, "/v1/push/subscriptions", Some(body), None, &[]).await;
    assert_eq!(post_none.status, StatusCode::UNAUTHORIZED);
    assert_eq!(post_none.error_code(), "UNAUTHORIZED");
    let delete_none = delete_auth(
        &env.app,
        "/v1/push/subscriptions",
        Some(json!({ "endpoint": endpoint })),
        None,
    )
    .await;
    assert_eq!(delete_none.status, StatusCode::UNAUTHORIZED);
    assert_eq!(delete_none.error_code(), "UNAUTHORIZED");
}

// ---------------------------------------------------------------------------
// 3. Subscribe validation
// ---------------------------------------------------------------------------

#[tokio::test]
async fn subscribe_validation_accepts_good_and_rejects_bad_inputs() {
    let env = start_env(true, |_| {}).await;
    let user = new_user(&env.app, "Validation User").await;

    // Good subscription with extra ignored field `expirationTime`.
    let endpoint = unique_endpoint("good");
    let good = post_auth(
        &env.app,
        "/v1/push/subscriptions",
        Some(subscription_payload(
            &endpoint,
            &valid_p256dh(3),
            &valid_auth(3),
        )),
        Some(&user.access),
        &[],
    )
    .await;
    assert_eq!(
        good.status,
        StatusCode::CREATED,
        "subscribe failed: {}",
        String::from_utf8_lossy(&good.raw)
    );
    assert_eq!(good.cache_control(), Some("no-store"));
    assert_eq!(sorted_keys(&good.body), vec!["subscription"]);
    assert_eq!(
        sorted_keys(&good.body["subscription"]),
        vec!["created_at", "id"]
    );
    assert!(Uuid::parse_str(good.body["subscription"]["id"].as_str().unwrap()).is_ok());
    assert!(
        DateTime::parse_from_rfc3339(good.body["subscription"]["created_at"].as_str().unwrap())
            .is_ok()
    );

    // Padded base64url variants for p256dh/auth are accepted.
    let padded_p256dh = base64::engine::general_purpose::URL_SAFE.encode({
        let mut bytes = [9u8; 65];
        bytes[0] = 0x04;
        bytes
    });
    let padded_auth = base64::engine::general_purpose::URL_SAFE.encode([9u8; 16]);
    assert!(padded_p256dh.ends_with('='));
    assert!(padded_auth.ends_with('='));
    let padded_endpoint = unique_endpoint("padded");
    let padded = post_auth(
        &env.app,
        "/v1/push/subscriptions",
        Some(subscription_payload(
            &padded_endpoint,
            &padded_p256dh,
            &padded_auth,
        )),
        Some(&user.access),
        &[],
    )
    .await;
    assert_eq!(padded.status, StatusCode::CREATED);

    let too_long_endpoint = format!("https://example.com/{}", "a".repeat(2048));
    let cases: Vec<(String, Value)> = vec![
        (
            "http endpoint".to_owned(),
            subscription_payload(
                "http://push.example.test/x",
                &valid_p256dh(4),
                &valid_auth(4),
            ),
        ),
        (
            "malformed endpoint".to_owned(),
            subscription_payload("not-a-url", &valid_p256dh(4), &valid_auth(4)),
        ),
        (
            "empty endpoint".to_owned(),
            subscription_payload("", &valid_p256dh(4), &valid_auth(4)),
        ),
        (
            "too long endpoint".to_owned(),
            subscription_payload(&too_long_endpoint, &valid_p256dh(4), &valid_auth(4)),
        ),
        (
            "short p256dh".to_owned(),
            subscription_payload(
                &unique_endpoint("bad-p"),
                &URL_SAFE_NO_PAD.encode([0x04u8; 64]),
                &valid_auth(4),
            ),
        ),
        (
            "wrong p256dh prefix".to_owned(),
            subscription_payload(
                &unique_endpoint("bad-prefix"),
                &URL_SAFE_NO_PAD.encode([0x03u8; 65]),
                &valid_auth(4),
            ),
        ),
        (
            "invalid p256dh base64".to_owned(),
            subscription_payload(
                &unique_endpoint("bad-b64"),
                "!!!not-base64!!!",
                &valid_auth(4),
            ),
        ),
        (
            "short auth".to_owned(),
            subscription_payload(
                &unique_endpoint("bad-auth"),
                &valid_p256dh(4),
                &URL_SAFE_NO_PAD.encode([4u8; 15]),
            ),
        ),
        (
            "invalid auth base64".to_owned(),
            subscription_payload(&unique_endpoint("bad-auth-b64"), &valid_p256dh(4), "!!!"),
        ),
        (
            "missing keys".to_owned(),
            json!({ "endpoint": unique_endpoint("missing-keys") }),
        ),
        (
            "missing auth".to_owned(),
            json!({
                "endpoint": unique_endpoint("missing-auth"),
                "keys": { "p256dh": valid_p256dh(4) }
            }),
        ),
        (
            "missing endpoint".to_owned(),
            json!({ "keys": { "p256dh": valid_p256dh(4), "auth": valid_auth(4) } }),
        ),
    ];
    for (label, body) in cases {
        let response = post_auth(
            &env.app,
            "/v1/push/subscriptions",
            Some(body),
            Some(&user.access),
            &[],
        )
        .await;
        assert_eq!(response.status, StatusCode::BAD_REQUEST, "{label}");
        assert_eq!(response.error_code(), "BAD_REQUEST", "{label}");
        assert!(!response.error_message().is_empty(), "{label}");
    }

    // Generic validation messages do not echo supplied key material.
    let invalid_p256 = URL_SAFE_NO_PAD.encode([0x03u8; 65]);
    let no_echo = post_auth(
        &env.app,
        "/v1/push/subscriptions",
        Some(subscription_payload(
            &unique_endpoint("no-echo"),
            &invalid_p256,
            &valid_auth(4),
        )),
        Some(&user.access),
        &[],
    )
    .await;
    assert_eq!(no_echo.status, StatusCode::BAD_REQUEST);
    assert!(!no_echo.error_message().contains(&invalid_p256));

    // Malformed JSON body -> 400 envelope.
    let malformed = send_with(
        &env.app,
        Request::builder()
            .method(Method::POST)
            .uri("/v1/push/subscriptions")
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::AUTHORIZATION, format!("Bearer {}", user.access))
            .body(Body::from("{"))
            .expect("request builds"),
    )
    .await;
    assert_eq!(malformed.status, StatusCode::BAD_REQUEST);
    assert_eq!(malformed.error_code(), "BAD_REQUEST");

    // DELETE validation: invalid/empty endpoint -> 400.
    for endpoint in [
        String::new(),
        "http://push.example.test/x".to_owned(),
        "bad".to_owned(),
    ] {
        let response = delete_auth(
            &env.app,
            "/v1/push/subscriptions",
            Some(json!({ "endpoint": endpoint })),
            Some(&user.access),
        )
        .await;
        assert_eq!(response.status, StatusCode::BAD_REQUEST);
        assert_eq!(response.error_code(), "BAD_REQUEST");
    }
}

// ---------------------------------------------------------------------------
// 4. Upsert / reassignment / delete rules
// ---------------------------------------------------------------------------

#[tokio::test]
async fn upsert_reassignment_and_delete_semantics() {
    let env = start_env(true, |_| {}).await;
    let a = new_user(&env.app, "Upsert A").await;
    let b = new_user(&env.app, "Upsert B").await;
    let endpoint = unique_endpoint("upsert");
    let keys1 = (valid_p256dh(1), valid_auth(1));
    let keys2 = (valid_p256dh(2), valid_auth(2));
    let keys3 = (valid_p256dh(3), valid_auth(3));

    let first = post_auth(
        &env.app,
        "/v1/push/subscriptions",
        Some(subscription_payload(&endpoint, &keys1.0, &keys1.1)),
        Some(&a.access),
        &[],
    )
    .await;
    assert_eq!(first.status, StatusCode::CREATED);
    let id = first.body["subscription"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let created_at = first.body["subscription"]["created_at"]
        .as_str()
        .unwrap()
        .to_owned();
    let a_uuid = Uuid::parse_str(&a.id).unwrap();
    let row = subscription_row_owner(&env.pool, &endpoint)
        .await
        .expect("row exists");
    assert_eq!(row.0, a_uuid);
    assert_eq!(row.1, keys1.0);
    assert_eq!(row.2, keys1.1);
    assert_eq!(row.3, None);
    assert_eq!(count_rows_for_user(&env.pool, &a.id).await, 1);

    // Same user + same endpoint: same id/created_at, keys/UA updated, 1 row.
    let second = post_auth(
        &env.app,
        "/v1/push/subscriptions",
        Some(subscription_payload(&endpoint, &keys2.0, &keys2.1)),
        Some(&a.access),
        &[("user-agent", "push-agent/2.0")],
    )
    .await;
    assert_eq!(second.status, StatusCode::CREATED);
    assert_eq!(second.body["subscription"]["id"], id.as_str());
    assert_eq!(
        second.body["subscription"]["created_at"],
        created_at.as_str()
    );
    let row = subscription_row_owner(&env.pool, &endpoint)
        .await
        .expect("row exists");
    assert_eq!(row.0, a_uuid);
    assert_eq!(row.1, keys2.0);
    assert_eq!(row.2, keys2.1);
    assert_eq!(row.3.as_deref(), Some("push-agent/2.0"));
    assert_eq!(count_rows_for_user(&env.pool, &a.id).await, 1);

    // Same endpoint under B reassigns the row (keeping original id/created_at).
    let reassigned = post_auth(
        &env.app,
        "/v1/push/subscriptions",
        Some(subscription_payload(&endpoint, &keys3.0, &keys3.1)),
        Some(&b.access),
        &[("user-agent", "push-agent/3.0")],
    )
    .await;
    assert_eq!(reassigned.status, StatusCode::CREATED);
    assert_eq!(reassigned.body["subscription"]["id"], id.as_str());
    assert_eq!(
        reassigned.body["subscription"]["created_at"],
        created_at.as_str()
    );
    let b_uuid = Uuid::parse_str(&b.id).unwrap();
    let row = subscription_row_owner(&env.pool, &endpoint)
        .await
        .expect("row exists");
    assert_eq!(row.0, b_uuid);
    assert_eq!(row.1, keys3.0);
    assert_eq!(row.2, keys3.1);
    assert_eq!(row.3.as_deref(), Some("push-agent/3.0"));
    assert_eq!(count_rows_for_user(&env.pool, &a.id).await, 0);
    assert_eq!(count_rows_for_user(&env.pool, &b.id).await, 1);

    // Delete by A (former owner) is a 204 no-op; row remains for B.
    let delete_a = delete_auth(
        &env.app,
        "/v1/push/subscriptions",
        Some(json!({ "endpoint": endpoint })),
        Some(&a.access),
    )
    .await;
    assert_eq!(delete_a.status, StatusCode::NO_CONTENT);
    assert!(delete_a.raw.is_empty());
    assert!(subscription_row_owner(&env.pool, &endpoint).await.is_some());

    // Delete by B removes it; repeats/unknown -> 204 idempotent.
    for _ in 0..2 {
        let delete_b = delete_auth(
            &env.app,
            "/v1/push/subscriptions",
            Some(json!({ "endpoint": endpoint })),
            Some(&b.access),
        )
        .await;
        assert_eq!(delete_b.status, StatusCode::NO_CONTENT);
    }
    assert!(subscription_row_owner(&env.pool, &endpoint).await.is_none());
    let unknown = delete_auth(
        &env.app,
        "/v1/push/subscriptions",
        Some(json!({ "endpoint": unique_endpoint("unknown") })),
        Some(&b.access),
    )
    .await;
    assert_eq!(unknown.status, StatusCode::NO_CONTENT);
}

// ---------------------------------------------------------------------------
// 5. Per-user cap
// ---------------------------------------------------------------------------

#[tokio::test]
async fn per_user_cap_evicts_oldest_and_leaves_other_user_untouched() {
    let env = start_env(true, |_| {}).await;
    let a = new_user(&env.app, "Cap A").await;
    let b = new_user(&env.app, "Cap B").await;

    let b_endpoint = unique_endpoint("cap-b");
    assert_eq!(
        subscribe(&env.app, &b, &b_endpoint, 9).await.status,
        StatusCode::CREATED
    );

    let mut endpoints = Vec::new();
    for index in 0..11u8 {
        let endpoint = unique_endpoint(&format!("cap-a-{index}"));
        endpoints.push(endpoint.clone());
        let response = subscribe(&env.app, &a, &endpoint, index).await;
        assert_eq!(
            response.status,
            StatusCode::CREATED,
            "subscribe {index} failed: {}",
            String::from_utf8_lossy(&response.raw)
        );
        tokio::time::sleep(Duration::from_millis(2)).await;
    }

    assert_eq!(count_rows_for_user(&env.pool, &a.id).await, 10);
    assert_eq!(count_rows_for_user(&env.pool, &b.id).await, 1);
    assert!(
        subscription_row_owner(&env.pool, &endpoints[0])
            .await
            .is_none(),
        "oldest endpoint should have been evicted"
    );
    for endpoint in &endpoints[1..] {
        assert!(
            subscription_row_owner(&env.pool, endpoint).await.is_some(),
            "newer endpoint {endpoint} should remain"
        );
    }
    assert!(
        subscription_row_owner(&env.pool, &b_endpoint)
            .await
            .is_some(),
        "other user's subscription must be untouched"
    );
}

// ---------------------------------------------------------------------------
// 6. Rate limit
// ---------------------------------------------------------------------------

#[tokio::test]
async fn push_subscribe_rate_limit_returns_429_with_retry_after() {
    let env = start_env(true, |config| {
        config.rate_limits.push_subscribe_per_user = RateLimitConfig::new(2, 3600);
    })
    .await;
    let user = new_user(&env.app, "Rate Limited").await;
    assert_eq!(
        subscribe(&env.app, &user, &unique_endpoint("rl-1"), 1)
            .await
            .status,
        StatusCode::CREATED
    );
    assert_eq!(
        subscribe(&env.app, &user, &unique_endpoint("rl-2"), 2)
            .await
            .status,
        StatusCode::CREATED
    );
    let limited = subscribe(&env.app, &user, &unique_endpoint("rl-3"), 3).await;
    assert_eq!(limited.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(limited.error_code(), "TOO_MANY_REQUESTS");
    let retry_after = limited.retry_after();
    assert!(
        (1..=3600).contains(&retry_after),
        "Retry-After should be within window, got {retry_after}"
    );
    assert_eq!(limited.cache_control(), Some("no-store"));
    assert_eq!(count_rows_for_user(&env.pool, &user.id).await, 2);
}

// ---------------------------------------------------------------------------
// 7. Call ring pushes
// ---------------------------------------------------------------------------

#[tokio::test]
async fn call_ring_sends_pushes_for_callee_only_with_payloads_and_gone_cleanup() {
    let env = start_env(true, |_| {}).await;
    let caller = new_user(&env.app, "Alice Caller").await;
    let callee = new_user(&env.app, "Bob Callee").await;
    make_friends(&env.app, &caller, &callee).await;

    // B has 2 subscriptions; A has 1 (must not be targeted). No WS connections.
    let b_endpoint_1 = unique_endpoint("call-b1");
    let b_endpoint_2 = unique_endpoint("call-b2");
    let a_endpoint = unique_endpoint("call-a");
    assert_eq!(
        subscribe(&env.app, &callee, &b_endpoint_1, 1).await.status,
        StatusCode::CREATED
    );
    assert_eq!(
        subscribe(&env.app, &callee, &b_endpoint_2, 2).await.status,
        StatusCode::CREATED
    );
    assert_eq!(
        subscribe(&env.app, &caller, &a_endpoint, 3).await.status,
        StatusCode::CREATED
    );

    // Voice call: exactly 2 pushes, only B's endpoints.
    let first = start_call(&env.app, &caller, &callee, false).await;
    assert_eq!(
        first.status,
        StatusCode::CREATED,
        "call failed: {}",
        String::from_utf8_lossy(&first.raw)
    );
    let call_id_1 = first.body["call"]["id"].as_str().unwrap().to_owned();
    wait_until(|| env.mock.sent().len() == 2, "first call pushes").await;
    let sent = env.mock.sent();
    assert_eq!(sent.len(), 2);
    let endpoints: HashSet<String> = sent
        .iter()
        .map(|(subscription, _)| subscription.endpoint.clone())
        .collect();
    assert_eq!(
        endpoints,
        HashSet::from([b_endpoint_1.clone(), b_endpoint_2.clone()])
    );
    for (subscription, payload) in &sent {
        assert_eq!(subscription.user_id.to_string(), callee.id);
        assert_ne!(subscription.endpoint, a_endpoint);
        assert_ring_payload(payload, &call_id_1, &caller, false);
    }
    assert_eq!(
        cancel_call(&env.app, &caller, &call_id_1).await.status,
        StatusCode::NO_CONTENT
    );
    env.mock.clear();

    // Video call: url/video true.
    let second = start_call(&env.app, &caller, &callee, true).await;
    assert_eq!(second.status, StatusCode::CREATED);
    let call_id_2 = second.body["call"]["id"].as_str().unwrap().to_owned();
    wait_until(|| env.mock.sent().len() == 2, "second call pushes").await;
    let sent = env.mock.sent();
    let endpoints: HashSet<String> = sent
        .iter()
        .map(|(subscription, _)| subscription.endpoint.clone())
        .collect();
    assert_eq!(
        endpoints,
        HashSet::from([b_endpoint_1.clone(), b_endpoint_2.clone()])
    );
    for (_, payload) in &sent {
        assert_ring_payload(payload, &call_id_2, &caller, true);
    }
    assert_eq!(
        cancel_call(&env.app, &caller, &call_id_2).await.status,
        StatusCode::NO_CONTENT
    );
    env.mock.clear();

    // Gone for one endpoint: row deleted, other remains, REST still 201.
    env.mock.set_gone(&b_endpoint_1);
    let third = start_call(&env.app, &caller, &callee, false).await;
    assert_eq!(third.status, StatusCode::CREATED);
    let call_id_3 = third.body["call"]["id"].as_str().unwrap().to_owned();
    wait_until(|| env.mock.sent().len() == 2, "third call pushes").await;
    wait_for_subscription_gone(&env.pool, &b_endpoint_1).await;
    assert!(
        subscription_row_owner(&env.pool, &b_endpoint_2)
            .await
            .is_some(),
        "non-Gone subscription should remain"
    );
    assert_eq!(
        cancel_call(&env.app, &caller, &call_id_3).await.status,
        StatusCode::NO_CONTENT
    );
}

#[tokio::test]
async fn no_pushes_for_nonfriend_blocked_or_no_subscription_callee() {
    let env = start_env(true, |_| {}).await;
    let a = new_user(&env.app, "Push A").await;
    let blocked_friend = new_user(&env.app, "Blocked Friend").await;
    let nonfriend = new_user(&env.app, "Nonfriend").await;
    let no_subs_friend = new_user(&env.app, "No Subs Friend").await;

    make_friends(&env.app, &a, &blocked_friend).await;
    make_friends(&env.app, &a, &no_subs_friend).await;
    // Give blocked_friend and nonfriend subscriptions; no_subs_friend none.
    let blocked_endpoint = unique_endpoint("blocked");
    let nonfriend_endpoint = unique_endpoint("nonfriend");
    assert_eq!(
        subscribe(&env.app, &blocked_friend, &blocked_endpoint, 1)
            .await
            .status,
        StatusCode::CREATED
    );
    assert_eq!(
        subscribe(&env.app, &nonfriend, &nonfriend_endpoint, 2)
            .await
            .status,
        StatusCode::CREATED
    );

    // Non-friend callee -> 403 and zero pushes.
    let nonfriend_call = start_call(&env.app, &a, &nonfriend, false).await;
    assert_eq!(nonfriend_call.status, StatusCode::FORBIDDEN);
    assert_eq!(nonfriend_call.error_message(), "You can only call friends");
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert!(env.mock.sent().is_empty());

    // Friend callee with no subscriptions -> 201 and zero pushes.
    let no_subs_call = start_call(&env.app, &a, &no_subs_friend, false).await;
    assert_eq!(no_subs_call.status, StatusCode::CREATED);
    let call_id = no_subs_call.body["call"]["id"].as_str().unwrap().to_owned();
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert!(env.mock.sent().is_empty());
    assert_eq!(
        cancel_call(&env.app, &a, &call_id).await.status,
        StatusCode::NO_CONTENT
    );

    // Blocked either direction -> 403 and zero pushes even with subscription.
    let blocked = put_auth(
        &env.app,
        &format!("/v1/blocks/{}", a.id),
        &blocked_friend.access,
    )
    .await;
    assert_eq!(blocked.status, StatusCode::NO_CONTENT);
    let blocked_call = start_call(&env.app, &a, &blocked_friend, false).await;
    assert_eq!(blocked_call.status, StatusCode::FORBIDDEN);
    assert_eq!(blocked_call.error_message(), "You can only call friends");
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert!(env.mock.sent().is_empty());
}
