//! Direct message integration tests: open/list/send/history/edit/delete/read,
//! WS events + typing, and DM Web Push notifications.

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
use futures_util::{SinkExt, StreamExt};
use http_body_util::BodyExt;
use p256::ecdsa::SigningKey;
use serde_json::{Value, json};
use sqlx::{PgPool, postgres::PgPoolOptions};
use tokio::net::TcpListener;
use tokio::sync::OnceCell;
use tokio::task::JoinHandle;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message as WsMessage;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};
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

type ClientWs = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;

#[derive(Debug, Default)]
struct MockPushSender {
    sent: Mutex<Vec<(StoredSubscription, PushPayload)>>,
    gone: Mutex<HashSet<String>>,
    failed: Mutex<HashSet<String>>,
}

impl MockPushSender {
    fn sent(&self) -> Vec<(StoredSubscription, PushPayload)> {
        self.sent.lock().expect("sent lock").clone()
    }

    fn clear(&self) {
        self.sent.lock().expect("sent lock").clear();
    }

    fn set_gone(&self, endpoint: &str) {
        self.gone
            .lock()
            .expect("gone lock")
            .insert(endpoint.to_owned());
    }

    fn set_failed(&self, endpoint: &str) {
        self.failed
            .lock()
            .expect("failed lock")
            .insert(endpoint.to_owned());
    }
}

impl PushSender for MockPushSender {
    fn send(&self, subscription: StoredSubscription, payload: PushPayload) -> PushFuture<'_> {
        Box::pin(async move {
            let gone = self
                .gone
                .lock()
                .expect("gone lock")
                .contains(&subscription.endpoint);
            let failed = self
                .failed
                .lock()
                .expect("failed lock")
                .contains(&subscription.endpoint);
            self.sent
                .lock()
                .expect("sent lock")
                .push((subscription, payload));
            if gone {
                PushOutcome::Gone
            } else if failed {
                PushOutcome::Failed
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

struct DmEnv {
    app: Router,
    addr: SocketAddr,
    server_task: JoinHandle<()>,
    pool: PgPool,
    mock: Arc<MockPushSender>,
}

impl Drop for DmEnv {
    fn drop(&mut self) {
        self.server_task.abort();
    }
}

impl DmEnv {
    fn ws_url(&self, ticket: &str) -> String {
        format!("ws://{}/v1/ws?ticket={ticket}", self.addr)
    }
}

async fn start_env(push_enabled: bool, tweak: impl FnOnce(&mut Config)) -> DmEnv {
    let pool = pool().await;
    let mut config = test_config(tweak);
    config.web_push = if push_enabled {
        Some(
            config
                .web_push
                .clone()
                .unwrap_or_else(generated_vapid_config),
        )
    } else {
        None
    };
    let mock = Arc::new(MockPushSender::default());
    let state = {
        let mut state = AppState::new(pool.clone(), &config);
        let sender: Arc<dyn PushSender> = mock.clone();
        state.push_sender = sender;
        state
    };
    let app = build_app(state, &config);
    let listener = TcpListener::bind(("127.0.0.1", 0))
        .await
        .expect("bind ephemeral listener");
    let addr = listener.local_addr().expect("local addr");
    let server_app = app.clone();
    let server_task = tokio::spawn(async move {
        let _ = axum::serve(
            listener,
            server_app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await;
    });
    DmEnv {
        app,
        addr,
        server_task,
        pool,
        mock,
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
) -> Request<Body> {
    let mut builder = Request::builder().method(method).uri(uri);
    if body.is_some() {
        builder = builder.header(header::CONTENT_TYPE, "application/json");
    }
    if let Some(token) = bearer {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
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
    send_with(app, build_request(Method::POST, uri, Some(body), None)).await
}

async fn post_auth(
    app: &Router,
    uri: &str,
    body: Option<Value>,
    token: Option<&str>,
) -> TestResponse {
    send_with(app, build_request(Method::POST, uri, body, token)).await
}

async fn patch_auth(app: &Router, uri: &str, body: Value, token: &str) -> TestResponse {
    send_with(
        app,
        build_request(Method::PATCH, uri, Some(body), Some(token)),
    )
    .await
}

async fn delete_auth(app: &Router, uri: &str, token: Option<&str>) -> TestResponse {
    send_with(app, build_request(Method::DELETE, uri, None, token)).await
}

async fn get_auth(app: &Router, uri: &str, token: Option<&str>) -> TestResponse {
    send_with(app, build_request(Method::GET, uri, None, token)).await
}

async fn put_auth(app: &Router, uri: &str, token: &str) -> TestResponse {
    send_with(app, build_request(Method::PUT, uri, None, Some(token))).await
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
    )
    .await;
    assert_eq!(accept.status, StatusCode::OK);
}

async fn open_dm(app: &Router, token: Option<&str>, user_id: &str) -> TestResponse {
    post_auth(app, "/v1/dms", Some(json!({ "user_id": user_id })), token).await
}

async fn open_dm_ok(app: &Router, caller: &TestUser, peer: &TestUser) -> String {
    let response = open_dm(app, Some(&caller.access), &peer.id).await;
    assert_eq!(
        response.status,
        StatusCode::CREATED,
        "open DM failed: {}",
        String::from_utf8_lossy(&response.raw)
    );
    response.body["conversation"]["id"]
        .as_str()
        .expect("conversation id")
        .to_owned()
}

async fn list_dms(app: &Router, token: &str) -> Vec<Value> {
    let response = get_auth(app, "/v1/dms", Some(token)).await;
    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(sorted_keys(&response.body), vec!["conversations"]);
    response.body["conversations"]
        .as_array()
        .expect("conversations array")
        .clone()
}

async fn send_dm(app: &Router, token: &str, conversation_id: &str, content: &str) -> TestResponse {
    post_auth(
        app,
        &format!("/v1/dms/{conversation_id}/messages"),
        Some(json!({ "content": content })),
        Some(token),
    )
    .await
}

async fn send_dm_ok(app: &Router, user: &TestUser, conversation_id: &str, content: &str) -> Value {
    let response = send_dm(app, &user.access, conversation_id, content).await;
    assert_eq!(
        response.status,
        StatusCode::CREATED,
        "send DM failed: {}",
        String::from_utf8_lossy(&response.raw)
    );
    assert_eq!(response.cache_control(), Some("no-store"));
    assert_eq!(sorted_keys(&response.body), vec!["message"]);
    response.body["message"].clone()
}

async fn list_dm_messages(
    app: &Router,
    token: &str,
    conversation_id: &str,
    query: &str,
) -> TestResponse {
    get_auth(
        app,
        &format!("/v1/dms/{conversation_id}/messages{query}"),
        Some(token),
    )
    .await
}

async fn edit_dm(app: &Router, token: &str, message_id: &str, content: &str) -> TestResponse {
    patch_auth(
        app,
        &format!("/v1/dms/messages/{message_id}"),
        json!({ "content": content }),
        token,
    )
    .await
}

async fn delete_dm(app: &Router, token: &str, message_id: &str) -> TestResponse {
    delete_auth(app, &format!("/v1/dms/messages/{message_id}"), Some(token)).await
}

async fn mark_dm_read(
    app: &Router,
    token: &str,
    conversation_id: &str,
    message_id: &str,
) -> TestResponse {
    post_auth(
        app,
        &format!("/v1/dms/{conversation_id}/read"),
        Some(json!({ "last_read_message_id": message_id })),
        Some(token),
    )
    .await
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

async fn subscribe_push(app: &Router, user: &TestUser, endpoint: &str, tag: u8) -> TestResponse {
    post_auth(
        app,
        "/v1/push/subscriptions",
        Some(json!({
            "endpoint": endpoint,
            "keys": { "p256dh": valid_p256dh(tag), "auth": valid_auth(tag) }
        })),
        Some(&user.access),
    )
    .await
}

async fn count_subscription_rows(pool: &PgPool, endpoint: &str) -> i64 {
    use sha2::Digest;
    let hash = sha2::Sha256::digest(endpoint.as_bytes()).to_vec();
    sqlx::query_scalar("SELECT count(*) FROM web_push_subscriptions WHERE endpoint_hash = $1")
        .bind(&hash)
        .fetch_one(pool)
        .await
        .expect("count subscription")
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

async fn wait_until_async<F, Fut>(mut condition: F, label: &str)
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = bool>,
{
    let deadline = tokio::time::Instant::now() + Duration::from_secs(3);
    loop {
        if condition().await {
            return;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "timed out waiting for {label}"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

fn assert_public_user_shape(user: &Value) {
    assert_eq!(
        sorted_keys(user),
        vec![
            "avatar_url",
            "bio",
            "created_at",
            "display_name",
            "id",
            "username"
        ]
    );
}

fn assert_dm_message_shape(message: &Value) {
    assert_eq!(
        sorted_keys(message),
        vec![
            "author",
            "author_id",
            "content",
            "conversation_id",
            "created_at",
            "deleted_at",
            "edited_at",
            "id"
        ]
    );
    assert_public_user_shape(&message["author"]);
}

fn assert_conversation_shape(conversation: &Value) {
    assert_eq!(
        sorted_keys(conversation),
        vec![
            "created_at",
            "id",
            "last_message",
            "last_message_at",
            "last_read_message_id",
            "peer",
            "unread_count"
        ]
    );
    assert_public_user_shape(&conversation["peer"]);
    if let Some(last_message) = conversation["last_message"].as_object() {
        assert_eq!(
            sorted_keys(&Value::Object(last_message.clone())),
            vec![
                "author",
                "author_id",
                "content",
                "conversation_id",
                "created_at",
                "deleted_at",
                "edited_at",
                "id"
            ]
        );
    } else {
        assert!(conversation["last_message"].is_null());
    }
}

// ---------------------------------------------------------------------------
// WS helpers
// ---------------------------------------------------------------------------

async fn issue_ticket(env: &DmEnv, access: &str) -> String {
    let response = post_auth(&env.app, "/v1/auth/ws-ticket", None, Some(access)).await;
    assert_eq!(response.status, StatusCode::OK);
    response.body["ticket"].as_str().expect("ticket").to_owned()
}

async fn connect_and_ready(env: &DmEnv, access: &str) -> ClientWs {
    let ticket = issue_ticket(env, access).await;
    let url = env.ws_url(&ticket);
    let (mut ws, _) = connect_async(url.as_str()).await.expect("ws connect");
    let ready = recv_json_within(&mut ws, Duration::from_secs(3))
        .await
        .expect("ready frame");
    assert_eq!(ready["v"], 1);
    assert_eq!(ready["type"], "ready");
    ws
}

async fn recv_json_within(ws: &mut ClientWs, wait: Duration) -> Option<Value> {
    let future = async {
        loop {
            match ws.next().await {
                Some(Ok(WsMessage::Text(text))) => {
                    return Some(serde_json::from_str::<Value>(text.as_str()).unwrap_or_else(
                        |error| panic!("WS text frame was not JSON ({error}): {text}"),
                    ));
                }
                Some(Ok(
                    WsMessage::Ping(_)
                    | WsMessage::Pong(_)
                    | WsMessage::Binary(_)
                    | WsMessage::Frame(_),
                )) => continue,
                Some(Ok(WsMessage::Close(_))) | None => return None,
                Some(Err(error)) => panic!("WS receive error: {error}"),
            }
        }
    };
    timeout(wait, future).await.ok().flatten()
}

async fn expect_event(ws: &mut ClientWs, kind: &str) -> Value {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(3);
    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        assert!(!remaining.is_zero(), "expected WS event {kind:?} within 3s");
        let event = recv_json_within(ws, remaining)
            .await
            .unwrap_or_else(|| panic!("expected WS event {kind:?} within 3s"));
        if event["type"] == kind {
            assert_eq!(sorted_keys(&event), vec!["payload", "type", "v"]);
            assert_eq!(event["v"], 1);
            return event;
        }
    }
}

async fn expect_no_event(ws: &mut ClientWs, kind: &str, wait: Duration) {
    let deadline = tokio::time::Instant::now() + wait;
    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            return;
        }
        let Some(event) = recv_json_within(ws, remaining).await else {
            return;
        };
        if event["type"] == kind {
            panic!("unexpected WS event {kind:?}: {event}");
        }
    }
}

async fn send_ws_event(ws: &mut ClientWs, kind: &str, payload: Value) {
    let frame = json!({ "v": 1, "type": kind, "payload": payload });
    ws.send(WsMessage::Text(frame.to_string().into()))
        .await
        .expect("send ws frame");
}

// ---------------------------------------------------------------------------
// 1. Open conversation
// ---------------------------------------------------------------------------

#[tokio::test]
async fn open_conversation_rules_and_concurrent_open() {
    let env = start_env(false, |_| {}).await;
    let a = new_user(&env.app, "Open A").await;
    let b = new_user(&env.app, "Open B").await;
    let c = new_user(&env.app, "Open C").await;
    make_friends(&env.app, &a, &b).await;

    // Tokenless -> 401 on list/open.
    assert_eq!(
        get_auth(&env.app, "/v1/dms", None).await.status,
        StatusCode::UNAUTHORIZED
    );
    let tokenless = open_dm(&env.app, None, &b.id).await;
    assert_eq!(tokenless.status, StatusCode::UNAUTHORIZED);
    assert_eq!(tokenless.error_code(), "UNAUTHORIZED");

    // Invalid user_id / missing field -> 400.
    let invalid = open_dm(&env.app, Some(&a.access), "not-a-uuid").await;
    assert_eq!(invalid.status, StatusCode::BAD_REQUEST);
    assert_eq!(invalid.error_code(), "BAD_REQUEST");
    let missing = post_auth(&env.app, "/v1/dms", Some(json!({})), Some(&a.access)).await;
    assert_eq!(missing.status, StatusCode::BAD_REQUEST);

    // Self -> 400.
    let self_open = open_dm(&env.app, Some(&a.access), &a.id).await;
    assert_eq!(self_open.status, StatusCode::BAD_REQUEST);
    assert_eq!(self_open.error_code(), "BAD_REQUEST");
    assert_eq!(self_open.error_message(), "Cannot message yourself");

    // Unknown target -> 404 "User not found".
    let unknown = open_dm(&env.app, Some(&a.access), &Uuid::now_v7().to_string()).await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
    assert_eq!(unknown.error_code(), "NOT_FOUND");
    assert_eq!(unknown.error_message(), "User not found");

    // Non-friend -> 403.
    let nonfriend = open_dm(&env.app, Some(&a.access), &c.id).await;
    assert_eq!(nonfriend.status, StatusCode::FORBIDDEN);
    assert_eq!(nonfriend.error_code(), "FORBIDDEN");
    assert_eq!(nonfriend.error_message(), "You can only message friends");

    // A blocks B -> 403; unblock + re-friend, then B blocks A -> 403.
    assert_eq!(
        put_auth(&env.app, &format!("/v1/blocks/{}", b.id), &a.access)
            .await
            .status,
        StatusCode::NO_CONTENT
    );
    let blocked_ab = open_dm(&env.app, Some(&a.access), &b.id).await;
    assert_eq!(blocked_ab.status, StatusCode::FORBIDDEN);
    assert_eq!(blocked_ab.error_message(), "You can only message friends");
    assert_eq!(
        delete_auth(&env.app, &format!("/v1/blocks/{}", b.id), Some(&a.access))
            .await
            .status,
        StatusCode::NO_CONTENT
    );
    make_friends(&env.app, &a, &b).await;
    assert_eq!(
        put_auth(&env.app, &format!("/v1/blocks/{}", a.id), &b.access)
            .await
            .status,
        StatusCode::NO_CONTENT
    );
    let blocked_ba = open_dm(&env.app, Some(&a.access), &b.id).await;
    assert_eq!(blocked_ba.status, StatusCode::FORBIDDEN);
    assert_eq!(blocked_ba.error_message(), "You can only message friends");

    // Restore friendship and open: 201 new, repeat (reverse direction) 200 same id.
    assert_eq!(
        delete_auth(&env.app, &format!("/v1/blocks/{}", a.id), Some(&b.access))
            .await
            .status,
        StatusCode::NO_CONTENT
    );
    make_friends(&env.app, &a, &b).await;
    let opened = open_dm(&env.app, Some(&a.access), &b.id).await;
    assert_eq!(opened.status, StatusCode::CREATED);
    assert_eq!(opened.cache_control(), Some("no-store"));
    assert_eq!(sorted_keys(&opened.body), vec!["conversation"]);
    let conversation = &opened.body["conversation"];
    assert_conversation_shape(conversation);
    let conversation_id = conversation["id"].as_str().unwrap().to_owned();
    assert!(Uuid::parse_str(&conversation_id).is_ok());
    assert_eq!(conversation["peer"]["id"], b.id);
    assert!(conversation["last_message_at"].is_null());
    assert!(conversation["last_message"].is_null());
    assert!(conversation["last_read_message_id"].is_null());
    assert_eq!(conversation["unread_count"], 0);

    let reopened = open_dm(&env.app, Some(&b.access), &a.id).await;
    assert_eq!(reopened.status, StatusCode::OK);
    assert_eq!(reopened.body["conversation"]["id"], conversation_id);
    assert_eq!(reopened.body["conversation"]["peer"]["id"], a.id);

    // Two simultaneous opens in opposite directions -> one conversation.
    let d = new_user(&env.app, "Open D").await;
    let e = new_user(&env.app, "Open E").await;
    make_friends(&env.app, &d, &e).await;
    let (first, second) = tokio::join!(
        open_dm(&env.app, Some(&d.access), &e.id),
        open_dm(&env.app, Some(&e.access), &d.id)
    );
    let mut statuses = vec![first.status, second.status];
    statuses.sort_by_key(|status| status.as_u16());
    assert_eq!(statuses, vec![StatusCode::OK, StatusCode::CREATED]);
    let id1 = first.body["conversation"]["id"].as_str().unwrap();
    let id2 = second.body["conversation"]["id"].as_str().unwrap();
    assert_eq!(id1, id2);
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM direct_conversations \
         WHERE (user_a = LEAST($1::uuid, $2::uuid) AND user_b = GREATEST($1::uuid, $2::uuid))",
    )
    .bind(Uuid::parse_str(&d.id).unwrap())
    .bind(Uuid::parse_str(&e.id).unwrap())
    .fetch_one(&env.pool)
    .await
    .expect("count conversations");
    assert_eq!(count, 1);
}

// ---------------------------------------------------------------------------
// 2. List conversations: ordering, unread, isolation
// ---------------------------------------------------------------------------

#[tokio::test]
async fn list_conversations_ordering_unread_tombstone_preview_and_isolation() {
    let env = start_env(false, |_| {}).await;
    let a = new_user(&env.app, "List A").await;
    let b = new_user(&env.app, "List B").await;
    let c = new_user(&env.app, "List C").await;
    make_friends(&env.app, &a, &b).await;
    make_friends(&env.app, &a, &c).await;

    let conv_ab = open_dm_ok(&env.app, &a, &b).await;
    let empty_after_open = list_dms(&env.app, &a.access).await;
    assert_eq!(empty_after_open.len(), 1);
    assert_conversation_shape(&empty_after_open[0]);
    assert_eq!(empty_after_open[0]["id"], conv_ab);
    assert_eq!(empty_after_open[0]["peer"]["id"], b.id);
    assert!(empty_after_open[0]["last_message"].is_null());
    assert_eq!(empty_after_open[0]["unread_count"], 0);

    tokio::time::sleep(Duration::from_millis(5)).await;
    let conv_ac = open_dm_ok(&env.app, &a, &c).await;
    // Empty conversations included and ordered by created_at DESC.
    let list = list_dms(&env.app, &a.access).await;
    assert_eq!(
        list.iter()
            .map(|c| c["id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec![conv_ac.as_str(), conv_ab.as_str()]
    );

    // B sends -> A unread 1; conversation AB moves to top.
    tokio::time::sleep(Duration::from_millis(5)).await;
    let msg_b = send_dm_ok(&env.app, &b, &conv_ab, "from B").await;
    assert_dm_message_shape(&msg_b);
    let list_a = list_dms(&env.app, &a.access).await;
    assert_eq!(
        list_a
            .iter()
            .map(|c| c["id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec![conv_ab.as_str(), conv_ac.as_str()]
    );
    let conv = &list_a[0];
    assert_eq!(conv["last_message"], msg_b);
    assert_eq!(conv["last_message_at"], msg_b["created_at"]);
    assert_eq!(conv["unread_count"], 1);
    assert!(conv["last_read_message_id"].is_null());
    assert_eq!(conv["peer"]["id"], b.id);

    // A sends -> A's own message not counted; B's unread is 1.
    let msg_a = send_dm_ok(&env.app, &a, &conv_ab, "from A").await;
    let list_a = list_dms(&env.app, &a.access).await;
    assert_eq!(list_a[0]["unread_count"], 1);
    assert_eq!(list_a[0]["last_message"], msg_a);
    let list_b = list_dms(&env.app, &b.access).await;
    assert_eq!(list_b.len(), 1);
    assert_eq!(list_b[0]["unread_count"], 1);
    assert_eq!(list_b[0]["last_message"], msg_a);

    // A reads msg_a; unread drops to 0; older read does not regress.
    let read = mark_dm_read(&env.app, &a.access, &conv_ab, msg_a["id"].as_str().unwrap()).await;
    assert_eq!(read.status, StatusCode::OK);
    assert_eq!(read.body["read"]["last_read_message_id"], msg_a["id"]);
    let list_a = list_dms(&env.app, &a.access).await;
    assert_eq!(list_a[0]["unread_count"], 0);
    assert_eq!(list_a[0]["last_read_message_id"], msg_a["id"]);

    // B sends then deletes a message: tombstoned peer message doesn't count
    // as unread and appears as tombstone preview.
    let msg_tomb = send_dm_ok(&env.app, &b, &conv_ab, "delete me").await;
    let list_a_before = list_dms(&env.app, &a.access).await;
    assert_eq!(list_a_before[0]["unread_count"], 1);
    let deleted = delete_dm(&env.app, &b.access, msg_tomb["id"].as_str().unwrap()).await;
    assert_eq!(deleted.status, StatusCode::OK);
    let list_a_after = list_dms(&env.app, &a.access).await;
    assert_eq!(list_a_after[0]["unread_count"], 0);
    assert_eq!(list_a_after[0]["last_message"]["id"], msg_tomb["id"]);
    assert!(list_a_after[0]["last_message"]["content"].is_null());
    assert!(list_a_after[0]["last_message"]["deleted_at"].is_string());

    // C sees only its own AC conversation, never AB.
    send_dm_ok(&env.app, &c, &conv_ac, "hello A from C").await;
    let list_c = list_dms(&env.app, &c.access).await;
    assert_eq!(list_c.len(), 1);
    assert_eq!(list_c[0]["id"], conv_ac);
    assert_eq!(list_c[0]["peer"]["id"], a.id);
    assert_eq!(list_c[0]["unread_count"], 0);

    // Outsider with no conversations gets an empty list.
    let outsider = new_user(&env.app, "List Outsider").await;
    assert!(list_dms(&env.app, &outsider.access).await.is_empty());
}

// ---------------------------------------------------------------------------
// 3. Send: WS fanout, validation, friendship gate, rate limits
// ---------------------------------------------------------------------------

#[tokio::test]
async fn send_messages_ws_fanout_validation_and_friend_gate() {
    let env = start_env(false, |_| {}).await;
    let a = new_user(&env.app, "Send A").await;
    let b = new_user(&env.app, "Send B").await;
    let c = new_user(&env.app, "Send C").await;
    make_friends(&env.app, &a, &b).await;
    let conv = open_dm_ok(&env.app, &a, &b).await;

    // Two A connections (verify sender's other socket gets events) + B + outsider.
    let mut ws_a1 = connect_and_ready(&env, &a.access).await;
    let mut ws_a2 = connect_and_ready(&env, &a.access).await;
    let mut ws_b = connect_and_ready(&env, &b.access).await;
    let mut ws_c = connect_and_ready(&env, &c.access).await;

    let message = send_dm_ok(&env.app, &a, &conv, "hello dm").await;
    assert_dm_message_shape(&message);
    assert_eq!(message["conversation_id"], conv);
    assert_eq!(message["author_id"], a.id);
    assert_eq!(message["author"]["display_name"], a.display_name);
    assert_eq!(message["content"], "hello dm");
    assert!(message["edited_at"].is_null());
    assert!(message["deleted_at"].is_null());

    for ws in [&mut ws_a1, &mut ws_a2, &mut ws_b] {
        let event = expect_event(ws, "dm.message.created").await;
        assert_eq!(sorted_keys(&event["payload"]), vec!["message"]);
        assert_eq!(event["payload"]["message"], message);
    }
    expect_no_event(&mut ws_c, "dm.message.created", Duration::from_millis(200)).await;

    // last_message_at updated on the conversation.
    let list_a = list_dms(&env.app, &a.access).await;
    assert_eq!(list_a[0]["last_message_at"], message["created_at"]);

    // Validation: empty/whitespace/>4000 -> 400.
    for bad in [String::new(), "   ".to_owned(), "x".repeat(4001)] {
        let response = send_dm(&env.app, &a.access, &conv, &bad).await;
        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "bad len {}",
            bad.len()
        );
        assert_eq!(response.error_code(), "BAD_REQUEST");
    }
    // Boundary 4000 accepted.
    let boundary = send_dm(&env.app, &a.access, &conv, &"x".repeat(4000)).await;
    assert_eq!(boundary.status, StatusCode::CREATED);
    let _ = expect_event(&mut ws_a1, "dm.message.created").await;
    let _ = expect_event(&mut ws_a2, "dm.message.created").await;
    let _ = expect_event(&mut ws_b, "dm.message.created").await;

    // Non-participant -> 404 hiding existence.
    let outsider = send_dm(&env.app, &c.access, &conv, "nope").await;
    assert_eq!(outsider.status, StatusCode::NOT_FOUND);
    assert_eq!(outsider.error_code(), "NOT_FOUND");
    assert_eq!(outsider.error_message(), "Conversation not found");

    // Unfriended -> 403 for both participants.
    let removed = delete_auth(&env.app, &format!("/v1/friends/{}", b.id), Some(&a.access)).await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT);
    let unfriended_a = send_dm(&env.app, &a.access, &conv, "unfriended").await;
    assert_eq!(unfriended_a.status, StatusCode::FORBIDDEN);
    assert_eq!(unfriended_a.error_message(), "You can only message friends");
    let unfriended_b = send_dm(&env.app, &b.access, &conv, "unfriended").await;
    assert_eq!(unfriended_b.status, StatusCode::FORBIDDEN);

    // Re-friend then block either direction -> 403.
    make_friends(&env.app, &a, &b).await;
    assert_eq!(
        put_auth(&env.app, &format!("/v1/blocks/{}", a.id), &b.access)
            .await
            .status,
        StatusCode::NO_CONTENT
    );
    let blocked_a = send_dm(&env.app, &a.access, &conv, "blocked").await;
    assert_eq!(blocked_a.status, StatusCode::FORBIDDEN);
    assert_eq!(blocked_a.error_message(), "You can only message friends");
    let blocked_b = send_dm(&env.app, &b.access, &conv, "blocked").await;
    assert_eq!(blocked_b.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn dm_open_and_send_rate_limits_return_429() {
    let env = start_env(false, |config| {
        config.rate_limits.dm_open_per_user = RateLimitConfig::new(1, 3600);
        config.rate_limits.dm_send_per_user = RateLimitConfig::new(2, 60);
    })
    .await;
    let a = new_user(&env.app, "Rate A").await;
    let b = new_user(&env.app, "Rate B").await;
    make_friends(&env.app, &a, &b).await;

    let opened = open_dm(&env.app, Some(&a.access), &b.id).await;
    assert_eq!(opened.status, StatusCode::CREATED);
    let conv = opened.body["conversation"]["id"]
        .as_str()
        .unwrap()
        .to_owned();

    // dm_open limit 1 -> repeat open is 429.
    let opened_limited = open_dm(&env.app, Some(&a.access), &b.id).await;
    assert_eq!(opened_limited.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(opened_limited.error_code(), "TOO_MANY_REQUESTS");
    let retry = opened_limited.retry_after();
    assert!((1..=3600).contains(&retry));
    assert_eq!(opened_limited.cache_control(), Some("no-store"));

    // dm_send limit 2 -> third send is 429.
    assert_eq!(
        send_dm(&env.app, &a.access, &conv, "one").await.status,
        StatusCode::CREATED
    );
    assert_eq!(
        send_dm(&env.app, &a.access, &conv, "two").await.status,
        StatusCode::CREATED
    );
    let limited = send_dm(&env.app, &a.access, &conv, "three").await;
    assert_eq!(limited.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(limited.error_code(), "TOO_MANY_REQUESTS");
    let retry = limited.retry_after();
    assert!((1..=60).contains(&retry));
    assert_eq!(limited.cache_control(), Some("no-store"));
}

// ---------------------------------------------------------------------------
// 4. History pagination / tombstones / validation
// ---------------------------------------------------------------------------

#[tokio::test]
async fn history_pagination_tombstones_and_validation() {
    let env = start_env(false, |_| {}).await;
    let a = new_user(&env.app, "History A").await;
    let b = new_user(&env.app, "History B").await;
    let c = new_user(&env.app, "History C").await;
    make_friends(&env.app, &a, &b).await;
    let conv = open_dm_ok(&env.app, &a, &b).await;

    let mut ids = Vec::new();
    for index in 0..5 {
        let message = send_dm_ok(&env.app, &a, &conv, &format!("m{index}")).await;
        ids.push(message["id"].as_str().unwrap().to_owned());
    }

    // Tombstone m4 (index 3) included in history with content null.
    let deleted = delete_dm(&env.app, &a.access, &ids[3]).await;
    assert_eq!(deleted.status, StatusCode::OK);
    assert!(deleted.body["message"]["content"].is_null());
    assert!(deleted.body["message"]["deleted_at"].is_string());

    // Page 1: newest two [m5, m4 tombstone], next_before = m4.
    let page1 = list_dm_messages(&env.app, &a.access, &conv, "?limit=2").await;
    assert_eq!(page1.status, StatusCode::OK);
    assert_eq!(sorted_keys(&page1.body), vec!["messages", "next_before"]);
    let messages1 = page1.body["messages"].as_array().unwrap();
    assert_eq!(messages1.len(), 2);
    assert_eq!(messages1[0]["id"], ids[4]);
    assert_eq!(messages1[1]["id"], ids[3]);
    assert!(messages1[1]["content"].is_null());
    assert!(messages1[1]["deleted_at"].is_string());
    assert_dm_message_shape(&messages1[0]);
    assert_dm_message_shape(&messages1[1]);
    let cursor1 = page1.body["next_before"].as_str().unwrap().to_owned();
    assert_eq!(cursor1, ids[3]);

    // Page 2 older than m4 -> [m3, m2].
    let page2 = list_dm_messages(
        &env.app,
        &a.access,
        &conv,
        &format!("?limit=2&before={cursor1}"),
    )
    .await;
    let messages2 = page2.body["messages"].as_array().unwrap();
    assert_eq!(messages2.len(), 2);
    assert_eq!(messages2[0]["id"], ids[2]);
    assert_eq!(messages2[1]["id"], ids[1]);
    let cursor2 = page2.body["next_before"].as_str().unwrap().to_owned();
    assert_eq!(cursor2, ids[1]);

    // Final page -> [m1], next_before null.
    let page3 = list_dm_messages(
        &env.app,
        &a.access,
        &conv,
        &format!("?limit=2&before={cursor2}"),
    )
    .await;
    let messages3 = page3.body["messages"].as_array().unwrap();
    assert_eq!(messages3.len(), 1);
    assert_eq!(messages3[0]["id"], ids[0]);
    assert!(page3.body["next_before"].is_null());

    // Invalid UUID / before / limit -> 400; non-participant -> 404.
    for query in [
        "?before=not-a-uuid",
        "?before=",
        "?limit=0",
        "?limit=101",
        "?limit=abc",
        "?before=nope&limit=2",
    ] {
        let response = list_dm_messages(&env.app, &a.access, &conv, query).await;
        assert_eq!(response.status, StatusCode::BAD_REQUEST, "query {query}");
        assert_eq!(response.error_code(), "BAD_REQUEST");
    }
    let bad_id = list_dm_messages(&env.app, &a.access, "not-a-uuid", "").await;
    assert_eq!(bad_id.status, StatusCode::BAD_REQUEST);
    let outsider = list_dm_messages(&env.app, &c.access, &conv, "").await;
    assert_eq!(outsider.status, StatusCode::NOT_FOUND);
    assert_eq!(outsider.error_message(), "Conversation not found");
    let unknown_conv = list_dm_messages(&env.app, &a.access, &Uuid::now_v7().to_string(), "").await;
    assert_eq!(unknown_conv.status, StatusCode::NOT_FOUND);
    assert_eq!(unknown_conv.error_message(), "Conversation not found");
}

// ---------------------------------------------------------------------------
// 5. Edit / delete rules, events, author after block
// ---------------------------------------------------------------------------

#[tokio::test]
async fn edit_delete_rules_events_and_blocked_author_still_edits_own() {
    let env = start_env(false, |_| {}).await;
    let a = new_user(&env.app, "Edit A").await;
    let b = new_user(&env.app, "Edit B").await;
    let c = new_user(&env.app, "Edit C").await;
    make_friends(&env.app, &a, &b).await;
    let conv = open_dm_ok(&env.app, &a, &b).await;
    let mut ws_a = connect_and_ready(&env, &a.access).await;
    let mut ws_b = connect_and_ready(&env, &b.access).await;
    let mut ws_c = connect_and_ready(&env, &c.access).await;

    let m1 = send_dm_ok(&env.app, &a, &conv, "original").await;
    let m1_id = m1["id"].as_str().unwrap().to_owned();
    let _ = expect_event(&mut ws_a, "dm.message.created").await;
    let _ = expect_event(&mut ws_b, "dm.message.created").await;

    // Participant non-author edit -> 403.
    let b_edit = edit_dm(&env.app, &b.access, &m1_id, "hack").await;
    assert_eq!(b_edit.status, StatusCode::FORBIDDEN);
    assert_eq!(b_edit.error_code(), "FORBIDDEN");
    assert_eq!(
        b_edit.error_message(),
        "Only the author can edit this message"
    );

    // Non-participant / unknown / malformed -> 404/400.
    let c_edit = edit_dm(&env.app, &c.access, &m1_id, "hack").await;
    assert_eq!(c_edit.status, StatusCode::NOT_FOUND);
    assert_eq!(c_edit.error_message(), "Message not found");
    let unknown_edit = edit_dm(&env.app, &a.access, &Uuid::now_v7().to_string(), "x").await;
    assert_eq!(unknown_edit.status, StatusCode::NOT_FOUND);
    assert_eq!(unknown_edit.error_message(), "Message not found");
    let malformed_edit = edit_dm(&env.app, &a.access, "not-a-uuid", "x").await;
    assert_eq!(malformed_edit.status, StatusCode::BAD_REQUEST);

    // Author edit -> 200 + event to both; C none.
    let edited = edit_dm(&env.app, &a.access, &m1_id, "edited").await;
    assert_eq!(edited.status, StatusCode::OK);
    assert_dm_message_shape(&edited.body["message"]);
    assert_eq!(edited.body["message"]["content"], "edited");
    assert!(edited.body["message"]["edited_at"].is_string());
    assert_eq!(edited.body["message"]["created_at"], m1["created_at"]);
    for ws in [&mut ws_a, &mut ws_b] {
        let event = expect_event(ws, "dm.message.updated").await;
        assert_eq!(sorted_keys(&event["payload"]), vec!["message"]);
        assert_eq!(event["payload"]["message"], edited.body["message"]);
    }
    expect_no_event(&mut ws_c, "dm.message.updated", Duration::from_millis(200)).await;

    // Invalid edit content -> 400.
    let empty_edit = edit_dm(&env.app, &a.access, &m1_id, "   ").await;
    assert_eq!(empty_edit.status, StatusCode::BAD_REQUEST);

    // Non-author delete -> 403; non-participant/unknown -> 404.
    let b_delete = delete_dm(&env.app, &b.access, &m1_id).await;
    assert_eq!(b_delete.status, StatusCode::FORBIDDEN);
    assert_eq!(
        b_delete.error_message(),
        "Only the author can delete this message"
    );
    let c_delete = delete_dm(&env.app, &c.access, &m1_id).await;
    assert_eq!(c_delete.status, StatusCode::NOT_FOUND);
    assert_eq!(c_delete.error_message(), "Message not found");
    let unknown_delete = delete_dm(&env.app, &a.access, &Uuid::now_v7().to_string()).await;
    assert_eq!(unknown_delete.status, StatusCode::NOT_FOUND);

    // Author delete -> 200 tombstone + dm.message.deleted to both, C none.
    let deleted = delete_dm(&env.app, &a.access, &m1_id).await;
    assert_eq!(deleted.status, StatusCode::OK);
    assert_dm_message_shape(&deleted.body["message"]);
    assert!(deleted.body["message"]["content"].is_null());
    let deleted_at = deleted.body["message"]["deleted_at"]
        .as_str()
        .unwrap()
        .to_owned();
    let expected_payload = json!({
        "id": m1_id,
        "conversation_id": conv,
        "deleted_at": deleted_at
    });
    for ws in [&mut ws_a, &mut ws_b] {
        let event = expect_event(ws, "dm.message.deleted").await;
        assert_eq!(
            sorted_keys(&event["payload"]),
            vec!["conversation_id", "deleted_at", "id"]
        );
        assert_eq!(event["payload"], expected_payload);
    }
    expect_no_event(&mut ws_c, "dm.message.deleted", Duration::from_millis(200)).await;

    // Repeated delete -> 200 same tombstone, no second event.
    let delete_again = delete_dm(&env.app, &a.access, &m1_id).await;
    assert_eq!(delete_again.status, StatusCode::OK);
    assert_eq!(delete_again.body["message"]["id"], m1_id);
    assert_eq!(delete_again.body["message"]["deleted_at"], deleted_at);
    for ws in [&mut ws_a, &mut ws_b] {
        expect_no_event(ws, "dm.message.deleted", Duration::from_millis(200)).await;
    }

    // Tombstoned edit -> 409.
    let edit_tombstone = edit_dm(&env.app, &a.access, &m1_id, "revive").await;
    assert_eq!(edit_tombstone.status, StatusCode::CONFLICT);
    assert_eq!(edit_tombstone.error_code(), "CONFLICT");
    assert_eq!(edit_tombstone.error_message(), "Message has been deleted");

    // Author can still edit/delete own messages after block/friendship removal.
    // (Create m2/m3 while still friends, then block and act on own messages.)
    let m2 = send_dm_ok(&env.app, &a, &conv, "A second").await;
    let m3 = send_dm_ok(&env.app, &b, &conv, "B third").await;
    let m2_id = m2["id"].as_str().unwrap().to_owned();
    let m3_id = m3["id"].as_str().unwrap().to_owned();
    assert_eq!(
        put_auth(&env.app, &format!("/v1/blocks/{}", b.id), &a.access)
            .await
            .status,
        StatusCode::NO_CONTENT
    );
    // Conversation still listed after block.
    let list_a = list_dms(&env.app, &a.access).await;
    assert_eq!(list_a.len(), 1);
    assert_eq!(list_a[0]["id"], conv);

    // Sending a new DM after block is forbidden.
    let blocked_send = send_dm(&env.app, &a.access, &conv, "blocked new").await;
    assert_eq!(blocked_send.status, StatusCode::FORBIDDEN);

    let b_edit_after_block = edit_dm(&env.app, &b.access, &m3_id, "B edited after block").await;
    assert_eq!(b_edit_after_block.status, StatusCode::OK);
    assert_eq!(
        b_edit_after_block.body["message"]["content"],
        "B edited after block"
    );
    for ws in [&mut ws_a, &mut ws_b] {
        let event = expect_event(ws, "dm.message.updated").await;
        assert_eq!(event["payload"]["message"]["id"], m3_id);
    }
    let a_edit_after_block = edit_dm(&env.app, &a.access, &m2_id, "A edited after block").await;
    assert_eq!(a_edit_after_block.status, StatusCode::OK);
    for ws in [&mut ws_a, &mut ws_b] {
        let event = expect_event(ws, "dm.message.updated").await;
        assert_eq!(event["payload"]["message"]["id"], m2_id);
    }
    let b_delete_after_block = delete_dm(&env.app, &b.access, &m3_id).await;
    assert_eq!(b_delete_after_block.status, StatusCode::OK);
    let a_delete_after_block = delete_dm(&env.app, &a.access, &m2_id).await;
    assert_eq!(a_delete_after_block.status, StatusCode::OK);
    for ws in [&mut ws_a, &mut ws_b] {
        let _ = expect_event(ws, "dm.message.deleted").await;
        let _ = expect_event(ws, "dm.message.deleted").await;
    }
}

// ---------------------------------------------------------------------------
// 6. Read markers
// ---------------------------------------------------------------------------

#[tokio::test]
async fn read_markers_advance_no_regress_wrong_conversation_and_unread() {
    let env = start_env(false, |_| {}).await;
    let a = new_user(&env.app, "Read A").await;
    let b = new_user(&env.app, "Read B").await;
    let c = new_user(&env.app, "Read C").await;
    make_friends(&env.app, &a, &b).await;
    make_friends(&env.app, &a, &c).await;
    let conv_ab = open_dm_ok(&env.app, &a, &b).await;
    let conv_ac = open_dm_ok(&env.app, &a, &c).await;

    let m1 = send_dm_ok(&env.app, &b, &conv_ab, "one").await;
    let m2 = send_dm_ok(&env.app, &b, &conv_ab, "two").await;
    let m3 = send_dm_ok(&env.app, &b, &conv_ab, "three").await;
    let c_msg = send_dm_ok(&env.app, &c, &conv_ac, "other conv").await;

    let m1_id = m1["id"].as_str().unwrap();
    let m2_id = m2["id"].as_str().unwrap();
    let m3_id = m3["id"].as_str().unwrap();
    let c_msg_id = c_msg["id"].as_str().unwrap();

    // Before read: A has 3 unread in AB.
    let list = list_dms(&env.app, &a.access).await;
    let ab = list
        .iter()
        .find(|c| c["id"] == conv_ab)
        .expect("AB in list");
    assert_eq!(ab["unread_count"], 3);

    // Advance to m1.
    let read1 = mark_dm_read(&env.app, &a.access, &conv_ab, m1_id).await;
    assert_eq!(read1.status, StatusCode::OK);
    assert_eq!(sorted_keys(&read1.body), vec!["read"]);
    assert_eq!(
        sorted_keys(&read1.body["read"]),
        vec!["conversation_id", "last_read_message_id", "updated_at"]
    );
    assert_eq!(read1.body["read"]["conversation_id"], conv_ab);
    assert_eq!(read1.body["read"]["last_read_message_id"], m1_id);
    let updated1 = read1.body["read"]["updated_at"]
        .as_str()
        .unwrap()
        .to_owned();
    let list = list_dms(&env.app, &a.access).await;
    let ab = list.iter().find(|c| c["id"] == conv_ab).unwrap();
    assert_eq!(ab["unread_count"], 2);
    assert_eq!(ab["last_read_message_id"], m1_id);

    // Advance to m3, then sending older m2 returns stored m3 unchanged.
    let read3 = mark_dm_read(&env.app, &a.access, &conv_ab, m3_id).await;
    assert_eq!(read3.status, StatusCode::OK);
    assert_eq!(read3.body["read"]["last_read_message_id"], m3_id);
    let list = list_dms(&env.app, &a.access).await;
    let ab = list.iter().find(|c| c["id"] == conv_ab).unwrap();
    assert_eq!(ab["unread_count"], 0);
    let older = mark_dm_read(&env.app, &a.access, &conv_ab, m2_id).await;
    assert_eq!(older.status, StatusCode::OK);
    assert_eq!(older.body["read"]["last_read_message_id"], m3_id);
    assert_eq!(
        older.body["read"]["updated_at"].as_str().unwrap(),
        read3.body["read"]["updated_at"].as_str().unwrap()
    );
    assert_ne!(updated1, read3.body["read"]["updated_at"].as_str().unwrap());

    // Message from another conversation -> 400 exact message.
    let wrong_conv = mark_dm_read(&env.app, &a.access, &conv_ab, c_msg_id).await;
    assert_eq!(wrong_conv.status, StatusCode::BAD_REQUEST);
    assert_eq!(wrong_conv.error_code(), "BAD_REQUEST");
    assert_eq!(
        wrong_conv.error_message(),
        "Message does not belong to this conversation"
    );
    let unknown_msg =
        mark_dm_read(&env.app, &a.access, &conv_ab, &Uuid::now_v7().to_string()).await;
    assert_eq!(unknown_msg.status, StatusCode::BAD_REQUEST);
    assert_eq!(
        unknown_msg.error_message(),
        "Message does not belong to this conversation"
    );

    // Unknown conversation / non-participant / malformed -> 404/400.
    let unknown_conv = mark_dm_read(&env.app, &a.access, &Uuid::now_v7().to_string(), m3_id).await;
    assert_eq!(unknown_conv.status, StatusCode::NOT_FOUND);
    assert_eq!(unknown_conv.error_message(), "Conversation not found");
    let nonparticipant = mark_dm_read(&env.app, &c.access, &conv_ab, m3_id).await;
    assert_eq!(nonparticipant.status, StatusCode::NOT_FOUND);
    assert_eq!(nonparticipant.error_message(), "Conversation not found");
    let malformed = mark_dm_read(&env.app, &a.access, "not-a-uuid", m3_id).await;
    assert_eq!(malformed.status, StatusCode::BAD_REQUEST);
    let malformed_body = post_auth(
        &env.app,
        &format!("/v1/dms/{conv_ab}/read"),
        Some(json!({ "last_read_message_id": "nope" })),
        Some(&a.access),
    )
    .await;
    assert_eq!(malformed_body.status, StatusCode::BAD_REQUEST);

    // Read in AC advances only AC; B's unread marker for B reading AB is separate.
    let ac_read = mark_dm_read(&env.app, &a.access, &conv_ac, c_msg_id).await;
    assert_eq!(ac_read.status, StatusCode::OK);
    let list = list_dms(&env.app, &a.access).await;
    let ac = list.iter().find(|c| c["id"] == conv_ac).unwrap();
    assert_eq!(ac["unread_count"], 0);
    let ac_conv = list.iter().find(|c| c["id"] == conv_ac).unwrap();
    assert_eq!(ac_conv["last_read_message_id"], c_msg_id);

    // B's own read marker on AB is independent (still unread for A's messages? A sent none; 0).
    let list_b = list_dms(&env.app, &b.access).await;
    assert_eq!(list_b.len(), 1);
    assert_eq!(list_b[0]["unread_count"], 0);
}

// ---------------------------------------------------------------------------
// 7. DM typing WS command + channel typing unchanged
// ---------------------------------------------------------------------------

async fn setup_text_channel(app: &Router, owner: &TestUser, member: &TestUser) -> String {
    let community = post_auth(
        app,
        "/v1/communities",
        Some(json!({ "name": format!("DM Typing {}", Uuid::new_v4().simple()) })),
        Some(&owner.access),
    )
    .await;
    assert_eq!(community.status, StatusCode::CREATED);
    let community_id = community.body["community"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let invite = community.body["community"]["invite_code"]
        .as_str()
        .unwrap()
        .to_owned();
    let joined = post_auth(
        app,
        "/v1/communities/join",
        Some(json!({ "invite_code": invite })),
        Some(&member.access),
    )
    .await;
    assert_eq!(joined.status, StatusCode::OK);
    let channels = get_auth(
        app,
        &format!("/v1/communities/{community_id}/channels"),
        Some(&member.access),
    )
    .await;
    assert_eq!(channels.status, StatusCode::OK);
    channels.body["channels"]
        .as_array()
        .unwrap()
        .iter()
        .find(|channel| channel["kind"] == "text")
        .expect("text channel")["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[tokio::test]
async fn dm_typing_broadcast_coalesce_gates_and_channel_typing_unaffected() {
    let env = start_env(false, |config| {
        config.typing_coalesce_window = Duration::from_millis(1000);
    })
    .await;
    let a = new_user(&env.app, "Typing A").await;
    let b = new_user(&env.app, "Typing B").await;
    let c = new_user(&env.app, "Typing C").await;
    make_friends(&env.app, &a, &b).await;
    let conv = open_dm_ok(&env.app, &a, &b).await;
    let text_channel = setup_text_channel(&env.app, &a, &b).await;

    let mut ws_a1 = connect_and_ready(&env, &a.access).await;
    let mut ws_a2 = connect_and_ready(&env, &a.access).await;
    let mut ws_b = connect_and_ready(&env, &b.access).await;
    let mut ws_c = connect_and_ready(&env, &c.access).await;

    // A types in DM -> B only; A's own connections get nothing.
    send_ws_event(
        &mut ws_a1,
        "dm.typing.start",
        json!({ "conversation_id": conv }),
    )
    .await;
    let event = expect_event(&mut ws_b, "dm.typing.started").await;
    assert_eq!(
        sorted_keys(&event["payload"]),
        vec!["conversation_id", "user_id"]
    );
    assert_eq!(
        event["payload"],
        json!({ "conversation_id": conv, "user_id": a.id })
    );
    for ws in [&mut ws_a1, &mut ws_a2, &mut ws_c] {
        expect_no_event(ws, "dm.typing.started", Duration::from_millis(150)).await;
    }

    // Immediate second command is coalesced (within window).
    send_ws_event(
        &mut ws_a2,
        "dm.typing.start",
        json!({ "conversation_id": conv }),
    )
    .await;
    expect_no_event(&mut ws_b, "dm.typing.started", Duration::from_millis(150)).await;

    // Non-participant -> ignored.
    send_ws_event(
        &mut ws_c,
        "dm.typing.start",
        json!({ "conversation_id": conv }),
    )
    .await;
    expect_no_event(&mut ws_b, "dm.typing.started", Duration::from_millis(150)).await;

    // Malformed command ignored without closing WS; channel typing still works.
    send_ws_event(
        &mut ws_a1,
        "dm.typing.start",
        json!({ "conversation_id": "not-a-uuid" }),
    )
    .await;
    send_ws_event(
        &mut ws_a1,
        "typing.start",
        json!({ "channel_id": text_channel }),
    )
    .await;
    let channel_event = expect_event(&mut ws_b, "typing.started").await;
    assert_eq!(
        channel_event["payload"],
        json!({ "channel_id": text_channel, "user_id": a.id })
    );
    expect_no_event(&mut ws_a1, "typing.started", Duration::from_millis(150)).await;

    // After window elapses, DM typing works again (then block gate tested).
    tokio::time::sleep(Duration::from_millis(1100)).await;
    send_ws_event(
        &mut ws_a1,
        "dm.typing.start",
        json!({ "conversation_id": conv }),
    )
    .await;
    let _ = expect_event(&mut ws_b, "dm.typing.started").await;

    // Blocking removes friendship: A's DM typing is silently ignored.
    assert_eq!(
        put_auth(&env.app, &format!("/v1/blocks/{}", b.id), &a.access)
            .await
            .status,
        StatusCode::NO_CONTENT
    );
    tokio::time::sleep(Duration::from_millis(1100)).await;
    send_ws_event(
        &mut ws_a1,
        "dm.typing.start",
        json!({ "conversation_id": conv }),
    )
    .await;
    expect_no_event(&mut ws_b, "dm.typing.started", Duration::from_millis(200)).await;
}

// ---------------------------------------------------------------------------
// 8. DM Web Push
// ---------------------------------------------------------------------------

fn assert_dm_push_payload(
    payload: &PushPayload,
    conversation_id: &str,
    message_id: &str,
    sender: &TestUser,
) {
    assert_eq!(payload.event_type, "dm.message");
    assert_eq!(
        payload
            .conversation_id
            .expect("conversation_id")
            .to_string(),
        conversation_id
    );
    assert_eq!(
        payload.message_id.expect("message_id").to_string(),
        message_id
    );
    assert_eq!(payload.sender_id.expect("sender_id").to_string(), sender.id);
    assert_eq!(
        payload.sender_name.as_deref(),
        Some(sender.display_name.as_str())
    );
    assert_eq!(payload.url, format!("/?dm={conversation_id}"));
    assert_eq!(payload.ttl(), 3600);
    assert_eq!(payload.urgency(), "normal");
    assert!(payload.call_id.is_none());
    assert!(payload.caller_id.is_none());
    assert!(payload.caller_name.is_none());
    assert!(payload.video.is_none());
    let value = serde_json::to_value(payload).expect("serialize payload");
    assert_eq!(
        sorted_keys(&value),
        vec![
            "conversation_id",
            "message_id",
            "sender_id",
            "sender_name",
            "type",
            "url"
        ]
    );
    assert!(value.get("content").is_none());
}

#[tokio::test]
async fn dm_push_delivers_peer_only_with_payload_gone_cleanup_and_no_content() {
    let env = start_env(true, |_| {}).await;
    let a = new_user(&env.app, "Alice DM").await;
    let b = new_user(&env.app, "Bob DM").await;
    make_friends(&env.app, &a, &b).await;

    let b_endpoint_1 = unique_endpoint("dm-b1");
    let b_endpoint_2 = unique_endpoint("dm-b2");
    let a_endpoint = unique_endpoint("dm-a");
    for (user, endpoint, tag) in [
        (&b, &b_endpoint_1, 1u8),
        (&b, &b_endpoint_2, 2),
        (&a, &a_endpoint, 3),
    ] {
        assert_eq!(
            subscribe_push(&env.app, user, endpoint, tag).await.status,
            StatusCode::CREATED
        );
    }

    let conv = open_dm_ok(&env.app, &a, &b).await;
    let message = send_dm_ok(&env.app, &a, &conv, "private content").await;
    let message_id = message["id"].as_str().unwrap().to_owned();
    wait_until(|| env.mock.sent().len() == 2, "first DM pushes").await;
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
        assert_eq!(subscription.user_id.to_string(), b.id);
        assert_ne!(subscription.endpoint, a_endpoint);
        assert_dm_push_payload(payload, &conv, &message_id, &a);
        let serialized = serde_json::to_string(payload).unwrap();
        assert!(!serialized.contains("private content"));
    }

    // Edits and deletes send no additional pushes.
    env.mock.clear();
    let edited = edit_dm(&env.app, &a.access, &message_id, "edited content").await;
    assert_eq!(edited.status, StatusCode::OK);
    let deleted = delete_dm(&env.app, &a.access, &message_id).await;
    assert_eq!(deleted.status, StatusCode::OK);
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert!(env.mock.sent().is_empty());

    // Gone endpoint: row deleted, other remains; REST still 201.
    env.mock.set_gone(&b_endpoint_1);
    env.mock.set_failed(&b_endpoint_2);
    let second = send_dm_ok(&env.app, &a, &conv, "second").await;
    wait_until(|| env.mock.sent().len() == 2, "second DM pushes").await;
    // Failed push never fails REST and does not delete the row.
    wait_until_async(
        || async { count_subscription_rows(&env.pool, &b_endpoint_1).await == 0 },
        "Gone subscription cleanup",
    )
    .await;
    assert_eq!(count_subscription_rows(&env.pool, &b_endpoint_2).await, 1);
    let _ = second;
    // Sender's subscription row is untouched.
    assert_eq!(count_subscription_rows(&env.pool, &a_endpoint).await, 1);
}

#[tokio::test]
async fn dm_push_disabled_or_no_subscriptions_does_nothing() {
    let disabled = start_env(false, |_| {}).await;
    let a = new_user(&disabled.app, "Push Off A").await;
    let b = new_user(&disabled.app, "Push Off B").await;
    make_friends(&disabled.app, &a, &b).await;
    let conv = open_dm_ok(&disabled.app, &a, &b).await;
    let sent = send_dm(&disabled.app, &a.access, &conv, "no push").await;
    assert_eq!(sent.status, StatusCode::CREATED);
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert!(disabled.mock.sent().is_empty());

    let enabled = start_env(true, |_| {}).await;
    let a = new_user(&enabled.app, "Push Empty A").await;
    let b = new_user(&enabled.app, "Push Empty B").await;
    make_friends(&enabled.app, &a, &b).await;
    let conv = open_dm_ok(&enabled.app, &a, &b).await;
    let sent = send_dm(&enabled.app, &a.access, &conv, "no subs").await;
    assert_eq!(sent.status, StatusCode::CREATED);
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert!(enabled.mock.sent().is_empty());
}
