//! Phase 7 1:1 call integration tests: preconditions, tokens, WS fan-out,
//! accept/decline/cancel/end/timeout flows, rate limiting, and room cleanup.

use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{HeaderMap, Method, Request, StatusCode, header},
};
use chrono::{DateTime, Utc};
use futures_util::StreamExt;
use http_body_util::BodyExt;
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use serde::Deserialize;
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
    config::Config,
    rate_limit::{RateLimitConfig, RateLimits},
    run_migrations,
};
use vimto_voice::{MediaAdmin, MediaFuture};

const TEST_REGISTRATION_CODE: &str = "test-registration-code-123";
const TEST_JWT_SECRET: &str = "test-jwt-secret-that-is-at-least-32-bytes-long";
const TEST_LIVEKIT_URL: &str = "ws://127.0.0.1:7880";
const TEST_LIVEKIT_API_KEY: &str = "devkey";
const TEST_LIVEKIT_API_SECRET: &str = "vimto_dev_livekit_secret_0123456789abcdef";
const TEST_PASSWORD: &str = "correct-horse-battery";

type ClientWs = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;

#[derive(Debug, Default)]
struct MockMediaAdmin {
    calls: Mutex<Vec<String>>,
    fail: AtomicBool,
}

impl MockMediaAdmin {
    fn calls(&self) -> Vec<String> {
        self.calls.lock().expect("calls lock").clone()
    }

    fn set_fail(&self, fail: bool) {
        self.fail.store(fail, Ordering::SeqCst);
    }
}

impl MediaAdmin for MockMediaAdmin {
    fn delete_room<'a>(&'a self, room: &'a str) -> MediaFuture<'a, Result<(), String>> {
        let room = room.to_owned();
        Box::pin(async move {
            self.calls.lock().expect("calls lock").push(room);
            if self.fail.load(Ordering::SeqCst) {
                Err("mock LiveKit delete_room failure".to_owned())
            } else {
                Ok(())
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

struct CallsEnv {
    app: Router,
    addr: SocketAddr,
    server_task: JoinHandle<()>,
    media_admin: Arc<MockMediaAdmin>,
}

impl Drop for CallsEnv {
    fn drop(&mut self) {
        self.server_task.abort();
    }
}

impl CallsEnv {
    fn ws_url(&self, ticket: &str) -> String {
        format!("ws://{}/v1/ws?ticket={ticket}", self.addr)
    }
}

async fn start_env(tweak: impl FnOnce(&mut Config)) -> CallsEnv {
    let pool = pool().await;
    let config = test_config(tweak);
    let media_admin = Arc::new(MockMediaAdmin::default());
    let mut state = AppState::new(pool, &config);
    let admin: Arc<dyn MediaAdmin> = media_admin.clone();
    state.media_admin = admin;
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
    CallsEnv {
        app,
        addr,
        server_task,
        media_admin,
    }
}

fn unique_username() -> String {
    format!("u_{}", &Uuid::new_v4().simple().to_string()[..16])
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

async fn post_auth_json(app: &Router, uri: &str, body: Value, token: &str) -> TestResponse {
    send_with(
        app,
        build_request(Method::POST, uri, Some(body), Some(token)),
    )
    .await
}

async fn post_auth(app: &Router, uri: &str, token: Option<&str>) -> TestResponse {
    send_with(app, build_request(Method::POST, uri, None, token)).await
}

async fn put_auth(app: &Router, uri: &str, token: &str) -> TestResponse {
    send_with(app, build_request(Method::PUT, uri, None, Some(token))).await
}

async fn delete_auth(app: &Router, uri: &str, token: &str) -> TestResponse {
    send_with(app, build_request(Method::DELETE, uri, None, Some(token))).await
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

struct TestUser {
    id: String,
    access: String,
    display_name: String,
}

async fn new_user_with_name(app: &Router, display_name: &str) -> TestUser {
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

async fn new_user(app: &Router) -> TestUser {
    new_user_with_name(app, "Call Tester").await
}

async fn make_friends(app: &Router, requester: &TestUser, target: &TestUser) {
    let request = post_auth_json(
        app,
        "/v1/friends/requests",
        json!({ "user_id": target.id }),
        &requester.access,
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
        Some(&target.access),
    )
    .await;
    assert_eq!(
        accept.status,
        StatusCode::OK,
        "friend accept failed: {}",
        String::from_utf8_lossy(&accept.raw)
    );
}

async fn start_call_rest(
    app: &Router,
    token: Option<&str>,
    callee_id: &str,
    video: bool,
) -> TestResponse {
    post_auth_json(
        app,
        "/v1/calls",
        json!({ "callee_id": callee_id, "video": video }),
        token.unwrap_or_default(),
    )
    .await
}

async fn start_call_tokenless(app: &Router, callee_id: &str, video: bool) -> TestResponse {
    post_json(
        app,
        "/v1/calls",
        json!({ "callee_id": callee_id, "video": video }),
    )
    .await
}

async fn call_action(app: &Router, token: &str, call_id: &str, action: &str) -> TestResponse {
    post_auth(app, &format!("/v1/calls/{call_id}/{action}"), Some(token)).await
}

async fn start_call_ok(
    app: &Router,
    caller: &TestUser,
    callee: &TestUser,
    video: bool,
) -> (String, TestResponse) {
    let response = start_call_rest(app, Some(&caller.access), &callee.id, video).await;
    assert_eq!(
        response.status,
        StatusCode::CREATED,
        "start call failed: {}",
        String::from_utf8_lossy(&response.raw)
    );
    let call_id = response.body["call"]["id"]
        .as_str()
        .expect("call id")
        .to_owned();
    (call_id, response)
}

#[derive(Debug, Deserialize)]
struct DecodedVideoGrants {
    #[serde(rename = "roomJoin")]
    room_join: bool,
    room: String,
    #[serde(rename = "canPublish")]
    can_publish: bool,
    #[serde(rename = "canSubscribe")]
    can_subscribe: bool,
    #[serde(rename = "canPublishData")]
    can_publish_data: bool,
    #[serde(rename = "canPublishSources")]
    can_publish_sources: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct DecodedTokenClaims {
    iss: String,
    sub: String,
    name: String,
    iat: i64,
    nbf: i64,
    exp: i64,
    jti: String,
    metadata: Option<String>,
    video: DecodedVideoGrants,
}

fn decode_call_token(token: &str) -> DecodedTokenClaims {
    let header = jsonwebtoken::decode_header(token).expect("token header");
    assert_eq!(header.alg, Algorithm::HS256);
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = false;
    decode::<DecodedTokenClaims>(
        token,
        &DecodingKey::from_secret(TEST_LIVEKIT_API_SECRET.as_bytes()),
        &validation,
    )
    .expect("call token verifies with LIVEKIT_API_SECRET")
    .claims
}

fn assert_call_shape(call: &Value) {
    assert_eq!(
        sorted_keys(call),
        vec![
            "accepted_at",
            "callee_id",
            "caller_id",
            "created_at",
            "id",
            "state",
            "video"
        ]
    );
    assert!(Uuid::parse_str(call["id"].as_str().expect("call id")).is_ok());
    assert!(DateTime::parse_from_rfc3339(call["created_at"].as_str().expect("created_at")).is_ok());
}

fn assert_media_shape(media: &Value, call_id: &str) {
    assert_eq!(
        sorted_keys(media),
        vec!["expires_at", "expires_in", "room_name", "token", "url"]
    );
    assert_eq!(media["url"], TEST_LIVEKIT_URL);
    assert_eq!(media["room_name"], format!("call:{call_id}"));
    assert!(
        media["token"]
            .as_str()
            .is_some_and(|token| !token.is_empty())
    );
    assert!(
        DateTime::parse_from_rfc3339(media["expires_at"].as_str().expect("expires_at")).is_ok()
    );
}

fn assert_media_token(
    media: &Value,
    call_id: &str,
    user: &TestUser,
    sources: &[&str],
    before: i64,
    after: i64,
) {
    assert_eq!(media["room_name"], format!("call:{call_id}"));
    assert_eq!(media["expires_in"], 600);
    let token = media["token"].as_str().expect("token");
    let claims = decode_call_token(token);
    assert_eq!(claims.iss, TEST_LIVEKIT_API_KEY);
    assert_eq!(claims.sub, user.id);
    assert_eq!(claims.name, user.display_name);
    assert_eq!(claims.nbf, claims.iat);
    assert_eq!(claims.exp - claims.nbf, 600);
    assert!(
        claims.nbf >= before && claims.nbf <= after,
        "token iat should be near request time"
    );
    assert!(!claims.jti.is_empty());
    let metadata: Value =
        serde_json::from_str(claims.metadata.as_deref().expect("metadata")).expect("metadata");
    assert_eq!(metadata, json!({ "call_id": call_id }));
    assert!(claims.video.room_join);
    assert_eq!(claims.video.room, format!("call:{call_id}"));
    assert!(claims.video.can_publish);
    assert!(claims.video.can_subscribe);
    assert!(claims.video.can_publish_data);
    assert_eq!(claims.video.can_publish_sources, sources);
    assert!(
        claims
            .video
            .can_publish_sources
            .iter()
            .any(|s| s == "screen_share"),
        "call tokens must allow screen sharing"
    );
    assert_eq!(
        claims
            .video
            .can_publish_sources
            .iter()
            .any(|s| s == "camera"),
        sources.contains(&"camera"),
        "camera is only granted for video calls"
    );
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = false;
    let wire = decode::<Value>(
        token,
        &DecodingKey::from_secret(TEST_LIVEKIT_API_SECRET.as_bytes()),
        &validation,
    )
    .expect("raw call token decode")
    .claims;
    assert_eq!(wire["video"]["canPublishData"], true);
    assert!(wire["video"].get("roomAdmin").is_none());
    assert!(wire["video"].get("roomRecord").is_none());
    assert!(wire["video"].get("roomCreate").is_none());
    let expires_at =
        DateTime::parse_from_rfc3339(media["expires_at"].as_str().expect("expires_at"))
            .expect("expires_at RFC3339")
            .with_timezone(&Utc);
    assert_eq!(expires_at.timestamp(), claims.exp);
}

async fn issue_ticket(env: &CallsEnv, access: &str) -> String {
    let response = post_auth(&env.app, "/v1/auth/ws-ticket", Some(access)).await;
    assert_eq!(
        response.status,
        StatusCode::OK,
        "ws-ticket failed: {}",
        String::from_utf8_lossy(&response.raw)
    );
    response.body["ticket"].as_str().expect("ticket").to_owned()
}

async fn connect_and_ready(env: &CallsEnv, access: &str) -> ClientWs {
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
            assert_eq!(event["type"], kind);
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

async fn wait_for_media_call(env: &CallsEnv, expected: &str) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
    loop {
        if env.media_admin.calls().iter().any(|room| room == expected) {
            return;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "expected media delete_room({expected:?}), saw {:?}",
            env.media_admin.calls()
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

fn assert_ring_payload(
    event: &Value,
    call_id: &str,
    caller_id: &str,
    callee_id: &str,
    video: bool,
) {
    assert_eq!(
        sorted_keys(&event["payload"]),
        vec!["call_id", "callee_id", "caller_id", "video"]
    );
    assert_eq!(
        event["payload"],
        json!({
            "call_id": call_id,
            "caller_id": caller_id,
            "callee_id": callee_id,
            "video": video,
        })
    );
}

fn assert_call_id_payload(event: &Value, expected_payload: Value) {
    assert_eq!(event["payload"], expected_payload);
}

// ---------------------------------------------------------------------------
// 1. Preconditions and validation
// ---------------------------------------------------------------------------

#[tokio::test]
async fn preconditions_and_validation() {
    let env = start_env(|_| {}).await;
    let a = new_user(&env.app).await;
    let b = new_user(&env.app).await;
    let outsider = new_user(&env.app).await;
    make_friends(&env.app, &a, &b).await;

    // Tokenless -> 401.
    let tokenless = start_call_tokenless(&env.app, &b.id, false).await;
    assert_eq!(tokenless.status, StatusCode::UNAUTHORIZED);
    assert_eq!(tokenless.error_code(), "UNAUTHORIZED");
    let action_tokenless = post_auth(
        &env.app,
        &format!("/v1/calls/{}/accept", Uuid::now_v7()),
        None,
    )
    .await;
    assert_eq!(action_tokenless.status, StatusCode::UNAUTHORIZED);
    assert_eq!(action_tokenless.error_code(), "UNAUTHORIZED");

    // Self call -> 400.
    let self_call = start_call_rest(&env.app, Some(&a.access), &a.id, false).await;
    assert_eq!(self_call.status, StatusCode::BAD_REQUEST);
    assert_eq!(self_call.error_code(), "BAD_REQUEST");
    assert_eq!(self_call.error_message(), "Cannot call yourself");

    // Unknown callee -> 404.
    let unknown = start_call_rest(
        &env.app,
        Some(&a.access),
        &Uuid::now_v7().to_string(),
        false,
    )
    .await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
    assert_eq!(unknown.error_code(), "NOT_FOUND");
    assert_eq!(unknown.error_message(), "User not found");

    // Not accepted friends -> 403.
    let non_friend = start_call_rest(&env.app, Some(&a.access), &outsider.id, false).await;
    assert_eq!(non_friend.status, StatusCode::FORBIDDEN);
    assert_eq!(non_friend.error_code(), "FORBIDDEN");
    assert_eq!(non_friend.error_message(), "You can only call friends");

    // Malformed request body UUID -> 400.
    let malformed_body = post_auth_json(
        &env.app,
        "/v1/calls",
        json!({ "callee_id": "not-a-uuid", "video": false }),
        &a.access,
    )
    .await;
    assert_eq!(malformed_body.status, StatusCode::BAD_REQUEST);
    assert_eq!(malformed_body.error_code(), "BAD_REQUEST");

    // Malformed path call id -> 400.
    for action in ["accept", "decline", "cancel", "end"] {
        let malformed = call_action(&env.app, &a.access, "not-a-uuid", action).await;
        assert_eq!(malformed.status, StatusCode::BAD_REQUEST);
        assert_eq!(malformed.error_code(), "BAD_REQUEST");
    }

    // Blocked: A blocks B -> 403.
    let block_ab = put_auth(&env.app, &format!("/v1/blocks/{}", b.id), &a.access).await;
    assert_eq!(block_ab.status, StatusCode::NO_CONTENT);
    let blocked_ab = start_call_rest(&env.app, Some(&a.access), &b.id, false).await;
    assert_eq!(blocked_ab.status, StatusCode::FORBIDDEN);
    assert_eq!(blocked_ab.error_message(), "You can only call friends");

    // Unblock, restore friendship, then B blocks A -> 403 (reverse direction).
    let unblock_ab = delete_auth(&env.app, &format!("/v1/blocks/{}", b.id), &a.access).await;
    assert_eq!(unblock_ab.status, StatusCode::NO_CONTENT);
    make_friends(&env.app, &a, &b).await;
    let block_ba = put_auth(&env.app, &format!("/v1/blocks/{}", a.id), &b.access).await;
    assert_eq!(block_ba.status, StatusCode::NO_CONTENT);
    let blocked_ba = start_call_rest(&env.app, Some(&a.access), &b.id, false).await;
    assert_eq!(blocked_ba.status, StatusCode::FORBIDDEN);
    assert_eq!(blocked_ba.error_message(), "You can only call friends");

    // No calls were created and no rooms cleaned up.
    assert!(env.media_admin.calls().is_empty());
}

// ---------------------------------------------------------------------------
// 2-3. Create / tokens / ring targeting
// ---------------------------------------------------------------------------

#[tokio::test]
async fn create_voice_call_response_token_and_ring_targeting() {
    let env = start_env(|_| {}).await;
    let caller = new_user_with_name(&env.app, "Caller One").await;
    let callee = new_user_with_name(&env.app, "Callee One").await;
    let outsider = new_user(&env.app).await;
    make_friends(&env.app, &caller, &callee).await;

    let mut ws_b1 = connect_and_ready(&env, &callee.access).await;
    let mut ws_b2 = connect_and_ready(&env, &callee.access).await;
    let mut ws_a1 = connect_and_ready(&env, &caller.access).await;
    let mut ws_a2 = connect_and_ready(&env, &caller.access).await;
    let mut ws_out = connect_and_ready(&env, &outsider.access).await;

    let before = Utc::now().timestamp();
    let (call_id, response) = start_call_ok(&env.app, &caller, &callee, false).await;
    let after = Utc::now().timestamp();

    assert_eq!(response.status, StatusCode::CREATED);
    assert_eq!(response.cache_control(), Some("no-store"));
    assert_eq!(sorted_keys(&response.body), vec!["call", "media"]);
    let call = &response.body["call"];
    assert_call_shape(call);
    assert_eq!(call["caller_id"], caller.id);
    assert_eq!(call["callee_id"], callee.id);
    assert_eq!(call["video"], false);
    assert_eq!(call["state"], "ringing");
    assert!(call["accepted_at"].is_null());
    let media = &response.body["media"];
    assert_media_shape(media, &call_id);
    assert_eq!(media["expires_in"], 600);
    assert_media_token(
        media,
        &call_id,
        &caller,
        &["microphone", "screen_share"],
        before,
        after,
    );
    assert!(
        env.media_admin.calls().is_empty(),
        "create must not delete room"
    );

    // Callee's connections each receive call.ring exactly once.
    for ws in [&mut ws_b1, &mut ws_b2] {
        let event = expect_event(ws, "call.ring").await;
        assert_ring_payload(&event, &call_id, &caller.id, &callee.id, false);
        expect_no_event(ws, "call.ring", Duration::from_millis(200)).await;
    }
    // Caller's connections and outsider receive no ring.
    for ws in [&mut ws_a1, &mut ws_a2, &mut ws_out] {
        expect_no_event(ws, "call.ring", Duration::from_millis(250)).await;
    }
}

#[tokio::test]
async fn create_video_call_ring_and_tokens_include_camera() {
    let env = start_env(|_| {}).await;
    let caller = new_user_with_name(&env.app, "Caller Video").await;
    let callee = new_user_with_name(&env.app, "Callee Video").await;
    make_friends(&env.app, &caller, &callee).await;
    let mut ws_a = connect_and_ready(&env, &caller.access).await;
    let mut ws_b = connect_and_ready(&env, &callee.access).await;

    let before = Utc::now().timestamp();
    let (call_id, response) = start_call_ok(&env.app, &caller, &callee, true).await;
    let after = Utc::now().timestamp();
    assert_eq!(response.body["call"]["video"], true);
    assert_eq!(response.body["call"]["state"], "ringing");
    assert_media_token(
        &response.body["media"],
        &call_id,
        &caller,
        &["microphone", "camera", "screen_share"],
        before,
        after,
    );

    let ring = expect_event(&mut ws_b, "call.ring").await;
    assert_ring_payload(&ring, &call_id, &caller.id, &callee.id, true);
    expect_no_event(&mut ws_a, "call.ring", Duration::from_millis(200)).await;

    let accept_before = Utc::now().timestamp();
    let accepted = call_action(&env.app, &callee.access, &call_id, "accept").await;
    let accept_after = Utc::now().timestamp();
    assert_eq!(accepted.status, StatusCode::OK);
    assert_eq!(accepted.body["call"]["state"], "accepted");
    assert_eq!(accepted.body["call"]["video"], true);
    assert_media_token(
        &accepted.body["media"],
        &call_id,
        &callee,
        &["microphone", "camera", "screen_share"],
        accept_before,
        accept_after,
    );
    assert!(
        env.media_admin.calls().is_empty(),
        "create/accept must not call delete_room"
    );
    assert_call_id_payload(
        &expect_event(&mut ws_a, "call.accepted").await,
        json!({ "call_id": call_id }),
    );
    assert_call_id_payload(
        &expect_event(&mut ws_b, "call.accepted").await,
        json!({ "call_id": call_id }),
    );
}

// ---------------------------------------------------------------------------
// 4. Busy rules
// ---------------------------------------------------------------------------

#[tokio::test]
async fn busy_rules_and_freeing_after_end_decline_cancel() {
    let env = start_env(|_| {}).await;
    let a = new_user(&env.app).await;
    let b = new_user(&env.app).await;
    let c = new_user(&env.app).await;
    make_friends(&env.app, &a, &b).await;
    make_friends(&env.app, &a, &c).await;
    make_friends(&env.app, &b, &c).await;

    let (call_id, _) = start_call_ok(&env.app, &a, &b, false).await;
    // While ringing: caller/callee busy in either role, third sees callee busy.
    let callee_calls_other = start_call_rest(&env.app, Some(&b.access), &c.id, false).await;
    assert_eq!(callee_calls_other.status, StatusCode::CONFLICT);
    assert_eq!(
        callee_calls_other.error_message(),
        "You are already in a call"
    );
    let caller_calls_other = start_call_rest(&env.app, Some(&a.access), &c.id, false).await;
    assert_eq!(caller_calls_other.status, StatusCode::CONFLICT);
    assert_eq!(
        caller_calls_other.error_message(),
        "You are already in a call"
    );
    let third_calls_busy_callee = start_call_rest(&env.app, Some(&c.access), &b.id, false).await;
    assert_eq!(third_calls_busy_callee.status, StatusCode::CONFLICT);
    assert_eq!(third_calls_busy_callee.error_message(), "User is busy");
    let third_calls_busy_caller = start_call_rest(&env.app, Some(&c.access), &a.id, false).await;
    assert_eq!(third_calls_busy_caller.status, StatusCode::CONFLICT);
    assert_eq!(third_calls_busy_caller.error_message(), "User is busy");

    // After accept both still busy.
    let accepted = call_action(&env.app, &b.access, &call_id, "accept").await;
    assert_eq!(accepted.status, StatusCode::OK);
    let _ = accepted;
    let still_busy_caller = start_call_rest(&env.app, Some(&a.access), &c.id, false).await;
    assert_eq!(still_busy_caller.status, StatusCode::CONFLICT);
    assert_eq!(
        still_busy_caller.error_message(),
        "You are already in a call"
    );
    let still_busy_callee = start_call_rest(&env.app, Some(&c.access), &b.id, false).await;
    assert_eq!(still_busy_callee.status, StatusCode::CONFLICT);
    assert_eq!(still_busy_callee.error_message(), "User is busy");

    // End -> both free.
    let ended = call_action(&env.app, &a.access, &call_id, "end").await;
    assert_eq!(ended.status, StatusCode::NO_CONTENT);
    let (call2, _) = start_call_ok(&env.app, &a, &b, false).await;
    // Cancel -> both free (swap caller/callee roles to prove both sides free).
    let cancelled = call_action(&env.app, &a.access, &call2, "cancel").await;
    assert_eq!(cancelled.status, StatusCode::NO_CONTENT);
    let (call3, _) = start_call_ok(&env.app, &b, &a, false).await;
    // Decline -> both free (swap back).
    let declined = call_action(&env.app, &a.access, &call3, "decline").await;
    assert_eq!(declined.status, StatusCode::NO_CONTENT);
    let (call4, _) = start_call_ok(&env.app, &a, &b, false).await;
    let accepted4 = call_action(&env.app, &b.access, &call4, "accept").await;
    assert_eq!(accepted4.status, StatusCode::OK);
    let ended4 = call_action(&env.app, &b.access, &call4, "end").await;
    assert_eq!(ended4.status, StatusCode::NO_CONTENT);
    // Freed again; final busy check across all of A/B/C.
    let (call5, _) = start_call_ok(&env.app, &b, &c, false).await;
    let cancel5 = call_action(&env.app, &b.access, &call5, "cancel").await;
    assert_eq!(cancel5.status, StatusCode::NO_CONTENT);
}

// ---------------------------------------------------------------------------
// 5. Accept / accepted ring timers
// ---------------------------------------------------------------------------

#[tokio::test]
async fn accept_flow_roles_and_accepted_at() {
    let env = start_env(|_| {}).await;
    let caller = new_user_with_name(&env.app, "Caller Accept").await;
    let callee = new_user_with_name(&env.app, "Callee Accept").await;
    let outsider = new_user(&env.app).await;
    make_friends(&env.app, &caller, &callee).await;
    let mut ws_a = connect_and_ready(&env, &caller.access).await;
    let mut ws_b = connect_and_ready(&env, &callee.access).await;

    let (call_id, _) = start_call_ok(&env.app, &caller, &callee, false).await;
    assert_ring_payload(
        &expect_event(&mut ws_b, "call.ring").await,
        &call_id,
        &caller.id,
        &callee.id,
        false,
    );

    // Caller cannot accept; outsider gets 404.
    let caller_accept = call_action(&env.app, &caller.access, &call_id, "accept").await;
    assert_eq!(caller_accept.status, StatusCode::FORBIDDEN);
    assert_eq!(caller_accept.error_code(), "FORBIDDEN");
    assert_eq!(
        caller_accept.error_message(),
        "Only the callee can accept this call"
    );
    let outsider_accept = call_action(&env.app, &outsider.access, &call_id, "accept").await;
    assert_eq!(outsider_accept.status, StatusCode::NOT_FOUND);
    assert_eq!(outsider_accept.error_code(), "NOT_FOUND");
    assert_eq!(outsider_accept.error_message(), "Call not found");

    let before = Utc::now().timestamp();
    let accept = call_action(&env.app, &callee.access, &call_id, "accept").await;
    let after = Utc::now().timestamp();
    assert_eq!(accept.status, StatusCode::OK);
    assert_eq!(accept.cache_control(), Some("no-store"));
    assert_eq!(sorted_keys(&accept.body), vec!["call", "media"]);
    assert_call_shape(&accept.body["call"]);
    assert_eq!(accept.body["call"]["id"], call_id);
    assert_eq!(accept.body["call"]["state"], "accepted");
    assert_eq!(accept.body["call"]["video"], false);
    assert_eq!(accept.body["call"]["caller_id"], caller.id);
    assert_eq!(accept.body["call"]["callee_id"], callee.id);
    let accepted_at = accept.body["call"]["accepted_at"]
        .as_str()
        .expect("accepted_at set");
    assert!(DateTime::parse_from_rfc3339(accepted_at).is_ok());
    assert_media_shape(&accept.body["media"], &call_id);
    assert_media_token(
        &accept.body["media"],
        &call_id,
        &callee,
        &["microphone", "screen_share"],
        before,
        after,
    );

    for ws in [&mut ws_a, &mut ws_b] {
        assert_call_id_payload(
            &expect_event(ws, "call.accepted").await,
            json!({ "call_id": call_id }),
        );
    }
    // Accepting again -> 409.
    let again = call_action(&env.app, &callee.access, &call_id, "accept").await;
    assert_eq!(again.status, StatusCode::CONFLICT);
    assert_eq!(again.error_code(), "CONFLICT");
    assert_eq!(again.error_message(), "Call is no longer ringing");
    assert!(env.media_admin.calls().is_empty());
}

#[tokio::test]
async fn accept_prevents_ring_timeout() {
    let env = start_env(|config| {
        config.call_ring_timeout = Duration::from_millis(250);
    })
    .await;
    let caller = new_user(&env.app).await;
    let callee = new_user(&env.app).await;
    make_friends(&env.app, &caller, &callee).await;
    let mut ws_a = connect_and_ready(&env, &caller.access).await;
    let mut ws_b = connect_and_ready(&env, &callee.access).await;

    let (call_id, _) = start_call_ok(&env.app, &caller, &callee, false).await;
    let _ = expect_event(&mut ws_b, "call.ring").await;
    let accept = call_action(&env.app, &callee.access, &call_id, "accept").await;
    assert_eq!(accept.status, StatusCode::OK);
    let _ = expect_event(&mut ws_a, "call.accepted").await;
    let _ = expect_event(&mut ws_b, "call.accepted").await;

    // Wait well past the ring timeout; no timeout ended event may fire.
    tokio::time::sleep(Duration::from_millis(550)).await;
    for ws in [&mut ws_a, &mut ws_b] {
        expect_no_event(ws, "call.ended", Duration::from_millis(150)).await;
    }
    assert!(
        env.media_admin.calls().is_empty(),
        "accepted call must not be cleaned up by ring timeout"
    );

    // Call is still endable.
    let ended = call_action(&env.app, &caller.access, &call_id, "end").await;
    assert_eq!(ended.status, StatusCode::NO_CONTENT);
    for ws in [&mut ws_a, &mut ws_b] {
        assert_call_id_payload(
            &expect_event(ws, "call.ended").await,
            json!({ "call_id": call_id, "reason": "ended" }),
        );
    }
    assert_eq!(env.media_admin.calls(), vec![format!("call:{call_id}")]);
}

// ---------------------------------------------------------------------------
// 6. Decline
// ---------------------------------------------------------------------------

#[tokio::test]
async fn decline_emits_ordered_events_cleans_room_and_checks_roles() {
    let env = start_env(|_| {}).await;
    let caller = new_user(&env.app).await;
    let callee = new_user(&env.app).await;
    let outsider = new_user(&env.app).await;
    make_friends(&env.app, &caller, &callee).await;
    let mut ws_a = connect_and_ready(&env, &caller.access).await;
    let mut ws_b = connect_and_ready(&env, &callee.access).await;

    let (call_id, _) = start_call_ok(&env.app, &caller, &callee, false).await;
    let _ = expect_event(&mut ws_b, "call.ring").await;

    // Caller decline -> 403; outsider -> 404; nothing recorded yet.
    let caller_decline = call_action(&env.app, &caller.access, &call_id, "decline").await;
    assert_eq!(caller_decline.status, StatusCode::FORBIDDEN);
    assert_eq!(
        caller_decline.error_message(),
        "Only the callee can decline this call"
    );
    let outsider_decline = call_action(&env.app, &outsider.access, &call_id, "decline").await;
    assert_eq!(outsider_decline.status, StatusCode::NOT_FOUND);
    assert_eq!(outsider_decline.error_message(), "Call not found");
    assert!(env.media_admin.calls().is_empty());

    let declined = call_action(&env.app, &callee.access, &call_id, "decline").await;
    assert_eq!(declined.status, StatusCode::NO_CONTENT);
    assert!(declined.raw.is_empty());
    assert_eq!(
        env.media_admin.calls(),
        vec![format!("call:{call_id}")],
        "decline must delete the call room"
    );
    // Both users receive call.declined then call.ended(declined), in order.
    for ws in [&mut ws_a, &mut ws_b] {
        let first = expect_event(ws, "call.declined").await;
        assert_call_id_payload(&first, json!({ "call_id": call_id }));
        let second = expect_event(ws, "call.ended").await;
        assert_call_id_payload(&second, json!({ "call_id": call_id, "reason": "declined" }));
    }

    // Removed: later accept -> 404.
    let accept_after = call_action(&env.app, &callee.access, &call_id, "accept").await;
    assert_eq!(accept_after.status, StatusCode::NOT_FOUND);
    assert_eq!(accept_after.error_code(), "NOT_FOUND");
    assert_eq!(accept_after.error_message(), "Call not found");

    // Busy freed: new call succeeds, then accepting makes decline -> 409.
    let (call2, _) = start_call_ok(&env.app, &caller, &callee, false).await;
    let _ = expect_event(&mut ws_b, "call.ring").await;
    let accept2 = call_action(&env.app, &callee.access, &call2, "accept").await;
    assert_eq!(accept2.status, StatusCode::OK);
    let _ = expect_event(&mut ws_a, "call.accepted").await;
    let _ = expect_event(&mut ws_b, "call.accepted").await;
    let decline_after_accept = call_action(&env.app, &callee.access, &call2, "decline").await;
    assert_eq!(decline_after_accept.status, StatusCode::CONFLICT);
    assert_eq!(decline_after_accept.error_code(), "CONFLICT");
    assert_eq!(
        decline_after_accept.error_message(),
        "Call is no longer ringing"
    );
    let end2 = call_action(&env.app, &caller.access, &call2, "end").await;
    assert_eq!(end2.status, StatusCode::NO_CONTENT);
    let _ = expect_event(&mut ws_a, "call.ended").await;
    let _ = expect_event(&mut ws_b, "call.ended").await;
    assert_eq!(
        env.media_admin.calls(),
        vec![format!("call:{call_id}"), format!("call:{call2}")]
    );
}

// ---------------------------------------------------------------------------
// 7. Cancel
// ---------------------------------------------------------------------------

#[tokio::test]
async fn cancel_emits_ended_cancelled_cleans_room_and_checks_roles() {
    let env = start_env(|_| {}).await;
    let caller = new_user(&env.app).await;
    let callee = new_user(&env.app).await;
    let outsider = new_user(&env.app).await;
    make_friends(&env.app, &caller, &callee).await;
    let mut ws_a = connect_and_ready(&env, &caller.access).await;
    let mut ws_b = connect_and_ready(&env, &callee.access).await;

    let (call_id, _) = start_call_ok(&env.app, &caller, &callee, false).await;
    let _ = expect_event(&mut ws_b, "call.ring").await;

    let callee_cancel = call_action(&env.app, &callee.access, &call_id, "cancel").await;
    assert_eq!(callee_cancel.status, StatusCode::FORBIDDEN);
    assert_eq!(
        callee_cancel.error_message(),
        "Only the caller can cancel this call"
    );
    let outsider_cancel = call_action(&env.app, &outsider.access, &call_id, "cancel").await;
    assert_eq!(outsider_cancel.status, StatusCode::NOT_FOUND);
    assert_eq!(outsider_cancel.error_message(), "Call not found");
    assert!(env.media_admin.calls().is_empty());

    let cancelled = call_action(&env.app, &caller.access, &call_id, "cancel").await;
    assert_eq!(cancelled.status, StatusCode::NO_CONTENT);
    assert!(cancelled.raw.is_empty());
    assert_eq!(env.media_admin.calls(), vec![format!("call:{call_id}")]);
    for ws in [&mut ws_a, &mut ws_b] {
        assert_call_id_payload(
            &expect_event(ws, "call.ended").await,
            json!({ "call_id": call_id, "reason": "cancelled" }),
        );
        expect_no_event(ws, "call.declined", Duration::from_millis(150)).await;
    }
    let accept_after = call_action(&env.app, &callee.access, &call_id, "accept").await;
    assert_eq!(accept_after.status, StatusCode::NOT_FOUND);

    // Busy freed; cancel after accept -> 409.
    let (call2, _) = start_call_ok(&env.app, &caller, &callee, false).await;
    let _ = expect_event(&mut ws_b, "call.ring").await;
    let accept2 = call_action(&env.app, &callee.access, &call2, "accept").await;
    assert_eq!(accept2.status, StatusCode::OK);
    let cancel_after_accept = call_action(&env.app, &caller.access, &call2, "cancel").await;
    assert_eq!(cancel_after_accept.status, StatusCode::CONFLICT);
    assert_eq!(cancel_after_accept.error_code(), "CONFLICT");
    assert_eq!(
        cancel_after_accept.error_message(),
        "Call is no longer ringing"
    );
    // Best-effort media failure never fails REST and still ends the call.
    env.media_admin.set_fail(true);
    let end2 = call_action(&env.app, &caller.access, &call2, "end").await;
    assert_eq!(end2.status, StatusCode::NO_CONTENT);
    assert!(end2.raw.is_empty());
    assert_eq!(
        env.media_admin.calls(),
        vec![format!("call:{call_id}"), format!("call:{call2}")]
    );
}

// ---------------------------------------------------------------------------
// 8. End
// ---------------------------------------------------------------------------

#[tokio::test]
async fn end_emits_ended_cleans_room_and_checks_roles_state() {
    let env = start_env(|_| {}).await;
    let caller = new_user(&env.app).await;
    let callee = new_user(&env.app).await;
    let outsider = new_user(&env.app).await;
    make_friends(&env.app, &caller, &callee).await;
    let mut ws_a = connect_and_ready(&env, &caller.access).await;
    let mut ws_b = connect_and_ready(&env, &callee.access).await;

    let (call_id, _) = start_call_ok(&env.app, &caller, &callee, false).await;
    let _ = expect_event(&mut ws_b, "call.ring").await;

    // End while ringing -> 409; outsider -> 404.
    let end_ringing = call_action(&env.app, &caller.access, &call_id, "end").await;
    assert_eq!(end_ringing.status, StatusCode::CONFLICT);
    assert_eq!(end_ringing.error_code(), "CONFLICT");
    assert_eq!(end_ringing.error_message(), "Call has not been accepted");
    let outsider_end = call_action(&env.app, &outsider.access, &call_id, "end").await;
    assert_eq!(outsider_end.status, StatusCode::NOT_FOUND);
    assert_eq!(outsider_end.error_message(), "Call not found");

    let accept = call_action(&env.app, &callee.access, &call_id, "accept").await;
    assert_eq!(accept.status, StatusCode::OK);
    let _ = expect_event(&mut ws_a, "call.accepted").await;
    let _ = expect_event(&mut ws_b, "call.accepted").await;

    // Caller ends accepted call -> 204; both notified; room deleted.
    let ended = call_action(&env.app, &caller.access, &call_id, "end").await;
    assert_eq!(ended.status, StatusCode::NO_CONTENT);
    assert!(ended.raw.is_empty());
    assert_eq!(env.media_admin.calls(), vec![format!("call:{call_id}")]);
    for ws in [&mut ws_a, &mut ws_b] {
        assert_call_id_payload(
            &expect_event(ws, "call.ended").await,
            json!({ "call_id": call_id, "reason": "ended" }),
        );
    }
    // Second end / outsider end -> 404.
    let second_end = call_action(&env.app, &caller.access, &call_id, "end").await;
    assert_eq!(second_end.status, StatusCode::NOT_FOUND);
    assert_eq!(second_end.error_message(), "Call not found");
    let outsider_end = call_action(&env.app, &outsider.access, &call_id, "end").await;
    assert_eq!(outsider_end.status, StatusCode::NOT_FOUND);

    // Callee can also end an accepted call; busy freed so new call works.
    let (call2, _) = start_call_ok(&env.app, &caller, &callee, true).await;
    let _ = expect_event(&mut ws_b, "call.ring").await;
    let accept2 = call_action(&env.app, &callee.access, &call2, "accept").await;
    assert_eq!(accept2.status, StatusCode::OK);
    let _ = expect_event(&mut ws_a, "call.accepted").await;
    let _ = expect_event(&mut ws_b, "call.accepted").await;
    let ended2 = call_action(&env.app, &callee.access, &call2, "end").await;
    assert_eq!(ended2.status, StatusCode::NO_CONTENT);
    for ws in [&mut ws_a, &mut ws_b] {
        assert_call_id_payload(
            &expect_event(ws, "call.ended").await,
            json!({ "call_id": call2, "reason": "ended" }),
        );
    }
    assert_eq!(
        env.media_admin.calls(),
        vec![format!("call:{call_id}"), format!("call:{call2}")]
    );
}

// ---------------------------------------------------------------------------
// 9. Ring timeout
// ---------------------------------------------------------------------------

#[tokio::test]
async fn ring_timeout_ends_call_cleans_room_and_frees_users() {
    let env = start_env(|config| {
        config.call_ring_timeout = Duration::from_millis(350);
    })
    .await;
    let caller = new_user(&env.app).await;
    let callee = new_user(&env.app).await;
    make_friends(&env.app, &caller, &callee).await;
    let mut ws_a = connect_and_ready(&env, &caller.access).await;
    let mut ws_b = connect_and_ready(&env, &callee.access).await;

    let (call_id, _) = start_call_ok(&env.app, &caller, &callee, false).await;
    let _ = expect_event(&mut ws_b, "call.ring").await;

    // During ringing: no ended event yet, no room cleanup yet.
    for ws in [&mut ws_a, &mut ws_b] {
        expect_no_event(ws, "call.ended", Duration::from_millis(80)).await;
    }
    assert!(env.media_admin.calls().is_empty());

    // After timeout both users receive call.ended(timeout).
    for ws in [&mut ws_a, &mut ws_b] {
        assert_call_id_payload(
            &expect_event(ws, "call.ended").await,
            json!({ "call_id": call_id, "reason": "timeout" }),
        );
    }
    wait_for_media_call(&env, &format!("call:{call_id}")).await;
    assert_eq!(env.media_admin.calls(), vec![format!("call:{call_id}")]);

    // Call gone: accept -> 404.
    let accept_after = call_action(&env.app, &callee.access, &call_id, "accept").await;
    assert_eq!(accept_after.status, StatusCode::NOT_FOUND);
    assert_eq!(accept_after.error_code(), "NOT_FOUND");
    assert_eq!(accept_after.error_message(), "Call not found");

    // Busy freed: new call succeeds.
    let (call2, _) = start_call_ok(&env.app, &caller, &callee, false).await;
    let cancel2 = call_action(&env.app, &caller.access, &call2, "cancel").await;
    assert_eq!(cancel2.status, StatusCode::NO_CONTENT);
    assert_eq!(
        env.media_admin.calls(),
        vec![format!("call:{call_id}"), format!("call:{call2}")]
    );
}

// ---------------------------------------------------------------------------
// 10. Rate limit
// ---------------------------------------------------------------------------

#[tokio::test]
async fn call_create_rate_limit_returns_429_with_retry_after() {
    let env = start_env(|config| {
        config.rate_limits.call_create_per_user = RateLimitConfig::new(1, 300);
    })
    .await;
    let caller = new_user(&env.app).await;
    let callee = new_user(&env.app).await;
    make_friends(&env.app, &caller, &callee).await;

    let (call_id, _) = start_call_ok(&env.app, &caller, &callee, false).await;
    let limited = start_call_rest(&env.app, Some(&caller.access), &callee.id, false).await;
    assert_eq!(limited.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(limited.error_code(), "TOO_MANY_REQUESTS");
    let retry_after = limited.retry_after();
    assert!(
        (1..=300).contains(&retry_after),
        "Retry-After should be within the window, got {retry_after}"
    );
    assert_eq!(limited.cache_control(), Some("no-store"));
    // The original call was unaffected by the rejected request.
    let cancel = call_action(&env.app, &caller.access, &call_id, "cancel").await;
    assert_eq!(cancel.status, StatusCode::NO_CONTENT);
}

// ---------------------------------------------------------------------------
// 11. Multi-connection fan-out and outsider isolation
// ---------------------------------------------------------------------------

#[tokio::test]
async fn multi_connection_fanout_and_outsider_isolation() {
    let env = start_env(|_| {}).await;
    let caller = new_user(&env.app).await;
    let callee = new_user(&env.app).await;
    let outsider = new_user(&env.app).await;
    make_friends(&env.app, &caller, &callee).await;

    let mut ws_a1 = connect_and_ready(&env, &caller.access).await;
    let mut ws_a2 = connect_and_ready(&env, &caller.access).await;
    let mut ws_b1 = connect_and_ready(&env, &callee.access).await;
    let mut ws_b2 = connect_and_ready(&env, &callee.access).await;
    let mut ws_out = connect_and_ready(&env, &outsider.access).await;

    let (call_id, _) = start_call_ok(&env.app, &caller, &callee, false).await;
    // Ring reaches both callee connections; caller's connections and outsider get none.
    for ws in [&mut ws_b1, &mut ws_b2] {
        assert_ring_payload(
            &expect_event(ws, "call.ring").await,
            &call_id,
            &caller.id,
            &callee.id,
            false,
        );
    }
    for ws in [&mut ws_a1, &mut ws_a2, &mut ws_out] {
        expect_no_event(ws, "call.ring", Duration::from_millis(200)).await;
    }

    let accept = call_action(&env.app, &callee.access, &call_id, "accept").await;
    assert_eq!(accept.status, StatusCode::OK);
    for ws in [&mut ws_a1, &mut ws_a2, &mut ws_b1, &mut ws_b2] {
        assert_call_id_payload(
            &expect_event(ws, "call.accepted").await,
            json!({ "call_id": call_id }),
        );
    }
    expect_no_event(&mut ws_out, "call.accepted", Duration::from_millis(200)).await;

    let end = call_action(&env.app, &caller.access, &call_id, "end").await;
    assert_eq!(end.status, StatusCode::NO_CONTENT);
    for ws in [&mut ws_a1, &mut ws_a2, &mut ws_b1, &mut ws_b2] {
        assert_call_id_payload(
            &expect_event(ws, "call.ended").await,
            json!({ "call_id": call_id, "reason": "ended" }),
        );
    }
    expect_no_event(&mut ws_out, "call.ended", Duration::from_millis(200)).await;
    for ws in [&mut ws_a1, &mut ws_a2, &mut ws_b1, &mut ws_b2, &mut ws_out] {
        expect_no_event(ws, "call.declined", Duration::from_millis(100)).await;
    }
}
