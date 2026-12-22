//! DB-backed + WebSocket integration tests for Phase 5: friend requests,
//! friendships, blocks, user search, rate limits, and realtime fan-out.

use std::collections::HashSet;
use std::net::SocketAddr;
use std::time::Duration;

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{HeaderMap, Method, Request, StatusCode, header},
};
use chrono::DateTime;
use futures_util::StreamExt;
use http_body_util::BodyExt;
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

const TEST_REGISTRATION_CODE: &str = "test-registration-code-123";
const TEST_JWT_SECRET: &str = "test-jwt-secret-that-is-at-least-32-bytes-long";
const TEST_LIVEKIT_URL: &str = "ws://127.0.0.1:7880";
const TEST_LIVEKIT_API_KEY: &str = "devkey";
const TEST_LIVEKIT_API_SECRET: &str = "vimto_dev_livekit_secret_0123456789abcdef";
const TEST_PASSWORD: &str = "correct-horse-battery";

type ClientWs = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;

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

struct FriendsEnv {
    app: Router,
    addr: SocketAddr,
    server_task: JoinHandle<()>,
}

impl Drop for FriendsEnv {
    fn drop(&mut self) {
        self.server_task.abort();
    }
}

impl FriendsEnv {
    fn ws_url(&self, ticket: &str) -> String {
        format!("ws://{}/v1/ws?ticket={ticket}", self.addr)
    }
}

async fn start_env(tweak: impl FnOnce(&mut Config)) -> FriendsEnv {
    let pool = pool().await;
    let config = test_config(tweak);
    let state = AppState::new(pool, &config);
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
    FriendsEnv {
        app,
        addr,
        server_task,
    }
}

fn unique_username() -> String {
    format!("u_{}", &Uuid::new_v4().simple().to_string()[..16])
}

fn unique_token(prefix: &str) -> String {
    format!("{prefix}{}", &Uuid::new_v4().simple().to_string()[..8])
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
}

fn build_request(
    method: Method,
    uri: &str,
    body: Option<Value>,
    bearer: Option<&str>,
    ip: SocketAddr,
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
    request.extensions_mut().insert(ConnectInfo(ip));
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
    send_with(
        app,
        build_request(Method::POST, uri, Some(body), None, default_ip()),
    )
    .await
}

async fn post_auth(app: &Router, uri: &str, body: Value, token: &str) -> TestResponse {
    send_with(
        app,
        build_request(Method::POST, uri, Some(body), Some(token), default_ip()),
    )
    .await
}

async fn post_empty_auth(app: &Router, uri: &str, token: &str) -> TestResponse {
    send_with(
        app,
        build_request(Method::POST, uri, None, Some(token), default_ip()),
    )
    .await
}

async fn put_auth(app: &Router, uri: &str, token: &str) -> TestResponse {
    send_with(
        app,
        build_request(Method::PUT, uri, None, Some(token), default_ip()),
    )
    .await
}

async fn delete_auth(app: &Router, uri: &str, token: &str) -> TestResponse {
    send_with(
        app,
        build_request(Method::DELETE, uri, None, Some(token), default_ip()),
    )
    .await
}

async fn get_with_auth(app: &Router, uri: &str, token: Option<&str>) -> TestResponse {
    send_with(
        app,
        build_request(Method::GET, uri, None, token, default_ip()),
    )
    .await
}

fn encode_query_component(input: &str) -> String {
    let mut encoded = String::new();
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                encoded.push(byte as char)
            }
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

async fn search_users(app: &Router, token: &str, query: &str) -> TestResponse {
    get_with_auth(
        app,
        &format!("/v1/users?query={}", encode_query_component(query)),
        Some(token),
    )
    .await
}

async fn search_ok(app: &Router, token: &str, query: &str) -> Vec<Value> {
    let response = search_users(app, token, query).await;
    assert_eq!(
        response.status,
        StatusCode::OK,
        "search failed: {}",
        String::from_utf8_lossy(&response.raw)
    );
    assert_eq!(sorted_keys(&response.body), vec!["users"]);
    let users = response.body["users"]
        .as_array()
        .expect("users array")
        .clone();
    for user in &users {
        assert_public_user_shape(user);
    }
    let raw = String::from_utf8_lossy(&response.raw);
    assert!(!raw.contains("password"));
    assert!(!raw.contains("$argon2"));
    users
}

struct TestUser {
    id: String,
    username: String,
    access: String,
}

async fn register_and_login_named(app: &Router, username: &str, display_name: &str) -> TestUser {
    let register = post_json(
        app,
        "/v1/auth/register",
        json!({
            "username": username,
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
        json!({ "username": username, "password": TEST_PASSWORD }),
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
        username: register.body["user"]["username"]
            .as_str()
            .expect("username")
            .to_owned(),
        access: login.body["access_token"]
            .as_str()
            .expect("access token")
            .to_owned(),
    }
}

async fn new_user(app: &Router) -> TestUser {
    register_and_login_named(app, &unique_username(), "Phase Five Tester").await
}

async fn insert_user_direct(pool: &PgPool, username: &str, display_name: &str) -> String {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO users (id, username, display_name, password_hash) \
         VALUES ($1, $2::text::citext, $3, $4)",
    )
    .bind(id)
    .bind(username)
    .bind(display_name)
    .bind("$argon2id$v=19$m=19456,t=2,p=1$dummy$dummy")
    .execute(pool)
    .await
    .expect("insert direct search user");
    id.to_string()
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
    assert!(Uuid::parse_str(user["id"].as_str().expect("user id")).is_ok());
    assert!(DateTime::parse_from_rfc3339(user["created_at"].as_str().expect("created_at")).is_ok());
}

fn assert_friend_request_shape(request: &Value) {
    assert_eq!(sorted_keys(request), vec!["created_at", "from", "id", "to"]);
    assert!(Uuid::parse_str(request["id"].as_str().expect("request id")).is_ok());
    assert_public_user_shape(&request["from"]);
    assert_public_user_shape(&request["to"]);
    assert!(
        DateTime::parse_from_rfc3339(request["created_at"].as_str().expect("created_at")).is_ok()
    );
}

fn assert_friendship_shape(friendship: &Value) {
    assert_eq!(
        sorted_keys(friendship),
        vec![
            "created_at",
            "id",
            "requested_by",
            "status",
            "updated_at",
            "user_a",
            "user_b"
        ]
    );
    for field in ["id", "requested_by", "user_a", "user_b"] {
        assert!(Uuid::parse_str(friendship[field].as_str().expect(field)).is_ok());
    }
    for field in ["created_at", "updated_at"] {
        assert!(DateTime::parse_from_rfc3339(friendship[field].as_str().expect(field)).is_ok());
    }
}

fn canonical_pair_ids(first: &str, second: &str) -> (String, String) {
    let first_uuid = Uuid::parse_str(first).unwrap();
    let second_uuid = Uuid::parse_str(second).unwrap();
    if first_uuid <= second_uuid {
        (first.to_owned(), second.to_owned())
    } else {
        (second.to_owned(), first.to_owned())
    }
}

async fn send_request_rest(app: &Router, token: &str, target_user_id: &str) -> TestResponse {
    post_auth(
        app,
        "/v1/friends/requests",
        json!({ "user_id": target_user_id }),
        token,
    )
    .await
}

async fn send_request_ok(app: &Router, token: &str, target_user_id: &str) -> Value {
    let response = send_request_rest(app, token, target_user_id).await;
    assert_eq!(
        response.status,
        StatusCode::CREATED,
        "send request failed: {}",
        String::from_utf8_lossy(&response.raw)
    );
    assert_eq!(sorted_keys(&response.body), vec!["request"]);
    assert_friend_request_shape(&response.body["request"]);
    response.body["request"].clone()
}

async fn accept_rest(app: &Router, token: &str, request_id: &str) -> TestResponse {
    post_empty_auth(
        app,
        &format!("/v1/friends/requests/{request_id}/accept"),
        token,
    )
    .await
}

async fn accept_ok(app: &Router, token: &str, request_id: &str) -> Value {
    let response = accept_rest(app, token, request_id).await;
    assert_eq!(
        response.status,
        StatusCode::OK,
        "accept failed: {}",
        String::from_utf8_lossy(&response.raw)
    );
    assert_eq!(sorted_keys(&response.body), vec!["friend"]);
    assert_public_user_shape(&response.body["friend"]);
    response.body["friend"].clone()
}

async fn decline_rest(app: &Router, token: &str, request_id: &str) -> TestResponse {
    post_empty_auth(
        app,
        &format!("/v1/friends/requests/{request_id}/decline"),
        token,
    )
    .await
}

async fn friends_list(app: &Router, token: &str) -> Vec<Value> {
    let response = get_with_auth(app, "/v1/friends", Some(token)).await;
    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(sorted_keys(&response.body), vec!["friends"]);
    let friends = response.body["friends"]
        .as_array()
        .expect("friends array")
        .clone();
    for friend in &friends {
        assert_public_user_shape(friend);
    }
    friends
}

async fn requests_lists(app: &Router, token: &str) -> (Vec<Value>, Vec<Value>) {
    let response = get_with_auth(app, "/v1/friends/requests", Some(token)).await;
    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(sorted_keys(&response.body), vec!["incoming", "outgoing"]);
    let incoming = response.body["incoming"]
        .as_array()
        .expect("incoming array")
        .clone();
    let outgoing = response.body["outgoing"]
        .as_array()
        .expect("outgoing array")
        .clone();
    for request in incoming.iter().chain(outgoing.iter()) {
        assert_friend_request_shape(request);
    }
    (incoming, outgoing)
}

fn usernames_of(users: &[Value]) -> Vec<String> {
    users
        .iter()
        .map(|user| user["username"].as_str().unwrap().to_owned())
        .collect()
}

async fn issue_ticket(env: &FriendsEnv, access: &str) -> String {
    let response = send_with(
        &env.app,
        build_request(
            Method::POST,
            "/v1/auth/ws-ticket",
            None,
            Some(access),
            default_ip(),
        ),
    )
    .await;
    assert_eq!(
        response.status,
        StatusCode::OK,
        "ws-ticket failed: {}",
        String::from_utf8_lossy(&response.raw)
    );
    response.body["ticket"].as_str().expect("ticket").to_owned()
}

async fn connect_and_ready(env: &FriendsEnv, access: &str) -> ClientWs {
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
                Some(Ok(WsMessage::Ping(_) | WsMessage::Pong(_) | WsMessage::Binary(_)))
                | Some(Ok(WsMessage::Frame(_))) => {
                    continue;
                }
                Some(Ok(WsMessage::Close(_))) | None => return None,
                Some(Err(error)) => panic!("WS receive error: {error}"),
            }
        }
    };
    timeout(wait, future).await.ok().flatten()
}

async fn expect_event(ws: &mut ClientWs, kind: &str) -> Value {
    recv_matching(ws, Duration::from_secs(3), |event| event["type"] == kind)
        .await
        .unwrap_or_else(|| panic!("expected WS event {kind:?} within 3s"))
}

async fn recv_matching(
    ws: &mut ClientWs,
    wait: Duration,
    predicate: impl Fn(&Value) -> bool,
) -> Option<Value> {
    let deadline = tokio::time::Instant::now() + wait;
    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            return None;
        }
        let event = recv_json_within(ws, remaining).await?;
        if predicate(&event) {
            return Some(event);
        }
    }
}

async fn expect_no_event(ws: &mut ClientWs, kind: &str, wait: Duration) {
    if let Some(event) = recv_matching(ws, wait, |event| event["type"] == kind).await {
        panic!("unexpected WS event {kind:?}: {event}");
    }
}

/// Connect A and B (no shared communities, so no presence traffic).
async fn connect_pair(env: &FriendsEnv, a: &TestUser, b: &TestUser) -> (ClientWs, ClientWs) {
    let ws_a = connect_and_ready(env, &a.access).await;
    let ws_b = connect_and_ready(env, &b.access).await;
    (ws_a, ws_b)
}

/// Send a request A -> B and accept it, consuming the WS events emitted along
/// the way; returns the accepted friendship event payload.
async fn make_friends_with_ws(
    env: &FriendsEnv,
    ws_a: &mut ClientWs,
    ws_b: &mut ClientWs,
    a: &TestUser,
    b: &TestUser,
) -> (Value, Value) {
    let request = send_request_ok(&env.app, &a.access, &b.id).await;
    let request_id = request["id"].as_str().unwrap().to_owned();
    let _ = expect_event(ws_b, "friend.request.created").await;
    let friend = accept_ok(&env.app, &b.access, &request_id).await;
    let event_a = expect_event(ws_a, "friendship.created").await;
    let event_b = expect_event(ws_b, "friendship.created").await;
    assert_eq!(event_a, event_b);
    (request, friend)
}

#[tokio::test]
async fn request_creation_lists_events_and_conflicts() {
    let env = start_env(|_| {}).await;
    let a = new_user(&env.app).await;
    let b = new_user(&env.app).await;
    let (mut ws_a, mut ws_b) = connect_pair(&env, &a, &b).await;

    // A -> B: 201 { request } with from=A, to=B.
    let request = send_request_ok(&env.app, &a.access, &b.id).await;
    let request_id = request["id"].as_str().unwrap().to_owned();
    let created_at = request["created_at"].as_str().unwrap().to_owned();
    assert_eq!(request["from"]["id"], a.id.as_str());
    assert_eq!(request["from"]["username"], a.username.as_str());
    assert_eq!(request["to"]["id"], b.id.as_str());
    assert_eq!(request["to"]["username"], b.username.as_str());

    // Recipient B receives friend.request.created; requester A receives nothing.
    let event = expect_event(&mut ws_b, "friend.request.created").await;
    assert_eq!(sorted_keys(&event), vec!["payload", "type", "v"]);
    assert_eq!(event["v"], 1);
    assert_eq!(event["type"], "friend.request.created");
    assert_eq!(
        sorted_keys(&event["payload"]),
        vec!["created_at", "from_user_id", "id", "to_user_id"]
    );
    assert_eq!(
        event["payload"],
        json!({
            "id": request_id,
            "from_user_id": a.id,
            "to_user_id": b.id,
            "created_at": created_at,
        })
    );
    expect_no_event(
        &mut ws_a,
        "friend.request.created",
        Duration::from_millis(250),
    )
    .await;

    // Duplicate A -> B and reverse B -> A while pending -> 409 with distinct messages.
    let duplicate = send_request_rest(&env.app, &a.access, &b.id).await;
    assert_eq!(duplicate.status, StatusCode::CONFLICT);
    assert_eq!(duplicate.error_code(), "CONFLICT");
    assert_eq!(duplicate.error_message(), "Friend request already sent");
    let reverse = send_request_rest(&env.app, &b.access, &a.id).await;
    assert_eq!(reverse.status, StatusCode::CONFLICT);
    assert_eq!(reverse.error_code(), "CONFLICT");
    assert_eq!(
        reverse.error_message(),
        "This user already sent you a friend request"
    );

    // Self -> 400; unknown target -> 404.
    let self_request = send_request_rest(&env.app, &a.access, &a.id).await;
    assert_eq!(self_request.status, StatusCode::BAD_REQUEST);
    assert_eq!(self_request.error_code(), "BAD_REQUEST");
    assert_eq!(self_request.error_message(), "Cannot add yourself");
    let unknown = send_request_rest(&env.app, &a.access, &Uuid::now_v7().to_string()).await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
    assert_eq!(unknown.error_code(), "NOT_FOUND");

    // B: incoming [A], outgoing []; A: incoming [], outgoing [B].
    let (b_incoming, b_outgoing) = requests_lists(&env.app, &b.access).await;
    assert_eq!(b_incoming.len(), 1);
    assert!(b_outgoing.is_empty());
    assert_eq!(b_incoming[0], request);
    let (a_incoming, a_outgoing) = requests_lists(&env.app, &a.access).await;
    assert!(a_incoming.is_empty());
    assert_eq!(a_outgoing.len(), 1);
    assert_eq!(a_outgoing[0], request);

    // No friends yet.
    assert!(friends_list(&env.app, &a.access).await.is_empty());
    assert!(friends_list(&env.app, &b.access).await.is_empty());

    // Malformed / missing body -> 400 envelope.
    let bad_body = post_auth(
        &env.app,
        "/v1/friends/requests",
        json!({ "user_id": "not-a-uuid" }),
        &a.access,
    )
    .await;
    assert_eq!(bad_body.status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_body.error_code(), "BAD_REQUEST");
    let missing_body = post_auth(&env.app, "/v1/friends/requests", json!({}), &a.access).await;
    assert_eq!(missing_body.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn accept_rules_friendship_event_and_friend_lists() {
    let env = start_env(|_| {}).await;
    let a = new_user(&env.app).await;
    let b = new_user(&env.app).await;
    let c = new_user(&env.app).await;
    let (mut ws_a, mut ws_b) = connect_pair(&env, &a, &b).await;

    let request = send_request_ok(&env.app, &a.access, &b.id).await;
    let request_id = request["id"].as_str().unwrap().to_owned();
    let request_created_at = request["created_at"].as_str().unwrap().to_owned();
    let _ = expect_event(&mut ws_b, "friend.request.created").await;

    // Requester cannot accept or decline (403); third user gets 404.
    for token in [&a.access] {
        let accept = accept_rest(&env.app, token, &request_id).await;
        assert_eq!(accept.status, StatusCode::FORBIDDEN);
        assert_eq!(accept.error_code(), "FORBIDDEN");
        let decline = decline_rest(&env.app, token, &request_id).await;
        assert_eq!(decline.status, StatusCode::FORBIDDEN);
        assert_eq!(decline.error_code(), "FORBIDDEN");
    }
    assert_eq!(
        accept_rest(&env.app, &c.access, &request_id).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        decline_rest(&env.app, &c.access, &request_id).await.status,
        StatusCode::NOT_FOUND
    );

    // Recipient B accepts -> 200 { friend: A }.
    let friend = accept_ok(&env.app, &b.access, &request_id).await;
    assert_eq!(friend["id"], a.id.as_str());
    assert_eq!(friend["username"], a.username.as_str());

    // Both A and B receive friendship.created with the exact accepted row.
    let event_a = expect_event(&mut ws_a, "friendship.created").await;
    let event_b = expect_event(&mut ws_b, "friendship.created").await;
    assert_eq!(event_a, event_b);
    assert_eq!(sorted_keys(&event_a), vec!["payload", "type", "v"]);
    assert_eq!(event_a["v"], 1);
    assert_eq!(event_a["type"], "friendship.created");
    assert_eq!(sorted_keys(&event_a["payload"]), vec!["friendship"]);
    let friendship = &event_a["payload"]["friendship"];
    assert_friendship_shape(friendship);
    let (user_a, user_b) = canonical_pair_ids(&a.id, &b.id);
    assert_eq!(friendship["id"], request_id.as_str());
    assert_eq!(friendship["user_a"], user_a.as_str());
    assert_eq!(friendship["user_b"], user_b.as_str());
    assert_eq!(friendship["requested_by"], a.id.as_str());
    assert_eq!(friendship["status"], "accepted");
    assert_eq!(friendship["created_at"], request_created_at.as_str());

    // Friends lists contain each other; requests lists are empty.
    let a_friends = friends_list(&env.app, &a.access).await;
    assert_eq!(a_friends.len(), 1);
    assert_eq!(a_friends[0]["id"], b.id.as_str());
    let b_friends = friends_list(&env.app, &b.access).await;
    assert_eq!(b_friends.len(), 1);
    assert_eq!(b_friends[0]["id"], a.id.as_str());
    for token in [&a.access, &b.access] {
        let (incoming, outgoing) = requests_lists(&env.app, token).await;
        assert!(incoming.is_empty());
        assert!(outgoing.is_empty());
    }

    // Accepting/declining an accepted row -> 409 "Friend request is no longer pending".
    for response in [
        accept_rest(&env.app, &b.access, &request_id).await,
        decline_rest(&env.app, &b.access, &request_id).await,
    ] {
        assert_eq!(response.status, StatusCode::CONFLICT);
        assert_eq!(response.error_code(), "CONFLICT");
        assert_eq!(
            response.error_message(),
            "Friend request is no longer pending"
        );
    }
    // Requester A still gets 403 on the accepted row.
    assert_eq!(
        accept_rest(&env.app, &a.access, &request_id).await.status,
        StatusCode::FORBIDDEN
    );

    // Unknown request id -> 404; malformed request id -> 400.
    assert_eq!(
        accept_rest(&env.app, &b.access, &Uuid::now_v7().to_string())
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    let bad_id = accept_rest(&env.app, &b.access, "not-a-uuid").await;
    assert_eq!(bad_id.status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_id.error_code(), "BAD_REQUEST");
}

#[tokio::test]
async fn decline_notifies_empties_lists_and_reopens_same_row() {
    let env = start_env(|_| {}).await;
    let a = new_user(&env.app).await;
    let b = new_user(&env.app).await;
    let (mut ws_a, mut ws_b) = connect_pair(&env, &a, &b).await;
    let (user_a, user_b) = canonical_pair_ids(&a.id, &b.id);

    let request = send_request_ok(&env.app, &a.access, &b.id).await;
    let request_id = request["id"].as_str().unwrap().to_owned();
    let request_created_at = request["created_at"].as_str().unwrap().to_owned();
    let _ = expect_event(&mut ws_b, "friend.request.created").await;

    // B declines -> 204 empty body; both users receive friendship.removed.
    let declined = decline_rest(&env.app, &b.access, &request_id).await;
    assert_eq!(declined.status, StatusCode::NO_CONTENT);
    assert!(declined.raw.is_empty());
    for ws in [&mut ws_a, &mut ws_b] {
        let event = expect_event(ws, "friendship.removed").await;
        assert_eq!(sorted_keys(&event), vec!["payload", "type", "v"]);
        assert_eq!(event["v"], 1);
        assert_eq!(event["type"], "friendship.removed");
        assert_eq!(sorted_keys(&event["payload"]), vec!["user_a", "user_b"]);
        assert_eq!(
            event["payload"],
            json!({ "user_a": user_a, "user_b": user_b })
        );
    }

    // Not friends; declined row excluded from request lists.
    assert!(friends_list(&env.app, &a.access).await.is_empty());
    assert!(friends_list(&env.app, &b.access).await.is_empty());
    for token in [&a.access, &b.access] {
        let (incoming, outgoing) = requests_lists(&env.app, token).await;
        assert!(incoming.is_empty());
        assert!(outgoing.is_empty());
    }

    // A re-requests after decline: re-opens same row (same id and created_at).
    let reopened = send_request_ok(&env.app, &a.access, &b.id).await;
    assert_eq!(reopened["id"], request_id.as_str());
    assert_eq!(reopened["created_at"], request_created_at.as_str());
    assert_eq!(reopened["from"]["id"], a.id.as_str());
    assert_eq!(reopened["to"]["id"], b.id.as_str());
    let event = expect_event(&mut ws_b, "friend.request.created").await;
    assert_eq!(event["payload"]["id"], request_id.as_str());
    assert_eq!(event["payload"]["created_at"], request_created_at.as_str());
    assert_eq!(event["payload"]["from_user_id"], a.id.as_str());
    assert_eq!(event["payload"]["to_user_id"], b.id.as_str());
    expect_no_event(
        &mut ws_a,
        "friend.request.created",
        Duration::from_millis(200),
    )
    .await;

    // B accepts the re-opened request.
    let friend = accept_ok(&env.app, &b.access, &request_id).await;
    assert_eq!(friend["id"], a.id.as_str());
    let event_a = expect_event(&mut ws_a, "friendship.created").await;
    let event_b = expect_event(&mut ws_b, "friendship.created").await;
    assert_eq!(event_a, event_b);
    assert_eq!(
        event_a["payload"]["friendship"]["created_at"],
        request_created_at.as_str()
    );
    assert_eq!(event_a["payload"]["friendship"]["status"], "accepted");
    assert_eq!(friends_list(&env.app, &a.access).await.len(), 1);
    assert_eq!(friends_list(&env.app, &b.access).await.len(), 1);

    // Declining an accepted row is a conflict.
    let decline_accepted = decline_rest(&env.app, &b.access, &request_id).await;
    assert_eq!(decline_accepted.status, StatusCode::CONFLICT);
    assert_eq!(
        decline_accepted.error_message(),
        "Friend request is no longer pending"
    );
}

#[tokio::test]
async fn remove_friend_rules_and_events() {
    let env = start_env(|_| {}).await;
    let a = new_user(&env.app).await;
    let b = new_user(&env.app).await;
    let (mut ws_a, mut ws_b) = connect_pair(&env, &a, &b).await;
    let (user_a, user_b) = canonical_pair_ids(&a.id, &b.id);

    let (_request, friend) = make_friends_with_ws(&env, &mut ws_a, &mut ws_b, &a, &b).await;
    assert_eq!(friend["id"], a.id.as_str());

    // A removes B (accepted friendship) -> 204; both receive friendship.removed.
    let removed = delete_auth(&env.app, &format!("/v1/friends/{}", b.id), &a.access).await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT);
    assert!(removed.raw.is_empty());
    for ws in [&mut ws_a, &mut ws_b] {
        let event = expect_event(ws, "friendship.removed").await;
        assert_eq!(
            event["payload"],
            json!({ "user_a": user_a, "user_b": user_b })
        );
    }
    assert!(friends_list(&env.app, &a.access).await.is_empty());
    assert!(friends_list(&env.app, &b.access).await.is_empty());

    // Removing again from either side -> 404.
    assert_eq!(
        delete_auth(&env.app, &format!("/v1/friends/{}", b.id), &a.access)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        delete_auth(&env.app, &format!("/v1/friends/{}", a.id), &b.access)
            .await
            .status,
        StatusCode::NOT_FOUND
    );

    // Pending requests cannot be removed through the friends route.
    let pending = send_request_ok(&env.app, &a.access, &b.id).await;
    let pending_id = pending["id"].as_str().unwrap().to_owned();
    let _ = expect_event(&mut ws_b, "friend.request.created").await;
    let remove_pending = delete_auth(&env.app, &format!("/v1/friends/{}", b.id), &a.access).await;
    assert_eq!(remove_pending.status, StatusCode::NOT_FOUND);
    assert_eq!(remove_pending.error_code(), "NOT_FOUND");
    let (b_incoming, _) = requests_lists(&env.app, &b.access).await;
    assert_eq!(b_incoming.len(), 1);

    // B accepts again, then B removes A (either side may remove).
    let _ = accept_ok(&env.app, &b.access, &pending_id).await;
    let _ = expect_event(&mut ws_a, "friendship.created").await;
    let _ = expect_event(&mut ws_b, "friendship.created").await;
    let removed_by_b = delete_auth(&env.app, &format!("/v1/friends/{}", a.id), &b.access).await;
    assert_eq!(removed_by_b.status, StatusCode::NO_CONTENT);
    for ws in [&mut ws_a, &mut ws_b] {
        let event = expect_event(ws, "friendship.removed").await;
        assert_eq!(
            event["payload"],
            json!({ "user_a": user_a, "user_b": user_b })
        );
    }
    assert!(friends_list(&env.app, &b.access).await.is_empty());

    // Self and malformed ids -> 400; unknown target -> 404.
    let self_remove = delete_auth(&env.app, &format!("/v1/friends/{}", a.id), &a.access).await;
    assert_eq!(self_remove.status, StatusCode::BAD_REQUEST);
    assert_eq!(self_remove.error_code(), "BAD_REQUEST");
    let bad_id = delete_auth(&env.app, "/v1/friends/not-a-uuid", &a.access).await;
    assert_eq!(bad_id.status, StatusCode::BAD_REQUEST);
    let unknown_target = delete_auth(
        &env.app,
        &format!("/v1/friends/{}", Uuid::now_v7()),
        &a.access,
    )
    .await;
    assert_eq!(unknown_target.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn blocks_remove_friendships_block_requests_and_unblock() {
    let env = start_env(|_| {}).await;
    let pool = pool().await;
    let a = new_user(&env.app).await;
    let b = new_user(&env.app).await;
    let (mut ws_a, mut ws_b) = connect_pair(&env, &a, &b).await;
    let (user_a, user_b) = canonical_pair_ids(&a.id, &b.id);
    let expected_removed = json!({ "user_a": user_a, "user_b": user_b });

    let _ = make_friends_with_ws(&env, &mut ws_a, &mut ws_b, &a, &b).await;

    // A blocks B while friends -> 204; friendship row removed; both notified.
    let blocked = put_auth(&env.app, &format!("/v1/blocks/{}", b.id), &a.access).await;
    assert_eq!(blocked.status, StatusCode::NO_CONTENT);
    assert!(blocked.raw.is_empty());
    for ws in [&mut ws_a, &mut ws_b] {
        let event = expect_event(ws, "friendship.removed").await;
        assert_eq!(event["payload"], expected_removed);
    }
    assert!(friends_list(&env.app, &a.access).await.is_empty());
    assert!(friends_list(&env.app, &b.access).await.is_empty());
    let pair = (
        Uuid::parse_str(&user_a).unwrap(),
        Uuid::parse_str(&user_b).unwrap(),
    );
    let friendships_left: i64 =
        sqlx::query_scalar("SELECT count(*) FROM friendships WHERE user_a = $1 AND user_b = $2")
            .bind(pair.0)
            .bind(pair.1)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(friendships_left, 0);

    // Blocking again is idempotent and emits no event.
    let blocked_again = put_auth(&env.app, &format!("/v1/blocks/{}", b.id), &a.access).await;
    assert_eq!(blocked_again.status, StatusCode::NO_CONTENT);
    let (no_a, no_b) = tokio::join!(
        recv_matching(&mut ws_a, Duration::from_millis(250), |event| {
            event["type"] == "friendship.removed"
        }),
        recv_matching(&mut ws_b, Duration::from_millis(250), |event| {
            event["type"] == "friendship.removed"
        }),
    );
    assert!(no_a.is_none());
    assert!(no_b.is_none());

    // Either direction is blocked for friend requests.
    for (token, target) in [(&b.access, &a.id), (&a.access, &b.id)] {
        let response = send_request_rest(&env.app, token, target).await;
        assert_eq!(response.status, StatusCode::FORBIDDEN);
        assert_eq!(response.error_code(), "FORBIDDEN");
        assert_eq!(
            response.error_message(),
            "Cannot send a friend request to this user"
        );
    }

    // Search excludes blocked users in both directions.
    assert!(
        !search_ok(&env.app, &a.access, &b.username)
            .await
            .iter()
            .any(|user| user["id"] == b.id.as_str())
    );
    assert!(
        !search_ok(&env.app, &b.access, &a.username)
            .await
            .iter()
            .any(|user| user["id"] == a.id.as_str())
    );

    // Unblock is idempotent; afterwards a request works again.
    let unblocked = delete_auth(&env.app, &format!("/v1/blocks/{}", b.id), &a.access).await;
    assert_eq!(unblocked.status, StatusCode::NO_CONTENT);
    let unblocked_again = delete_auth(&env.app, &format!("/v1/blocks/{}", b.id), &a.access).await;
    assert_eq!(unblocked_again.status, StatusCode::NO_CONTENT);

    let request = send_request_ok(&env.app, &b.access, &a.id).await;
    let request_id = request["id"].as_str().unwrap().to_owned();
    let event = expect_event(&mut ws_a, "friend.request.created").await;
    assert_eq!(
        event["payload"],
        json!({
            "id": request_id,
            "from_user_id": b.id,
            "to_user_id": a.id,
            "created_at": request["created_at"],
        })
    );
    expect_no_event(
        &mut ws_b,
        "friend.request.created",
        Duration::from_millis(200),
    )
    .await;
    let friend = accept_ok(&env.app, &a.access, &request_id).await;
    assert_eq!(friend["id"], b.id.as_str());
    let _ = expect_event(&mut ws_a, "friendship.created").await;
    let _ = expect_event(&mut ws_b, "friendship.created").await;
    assert_eq!(friends_list(&env.app, &a.access).await.len(), 1);

    // Blocking with a pending request removes the row and emits friendship.removed.
    let removed = delete_auth(&env.app, &format!("/v1/friends/{}", b.id), &a.access).await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT);
    for ws in [&mut ws_a, &mut ws_b] {
        let event = expect_event(ws, "friendship.removed").await;
        assert_eq!(event["payload"], expected_removed);
    }
    let pending = send_request_ok(&env.app, &b.access, &a.id).await;
    let pending_id = pending["id"].as_str().unwrap().to_owned();
    let _ = expect_event(&mut ws_a, "friend.request.created").await;
    let blocked_pending = put_auth(&env.app, &format!("/v1/blocks/{}", b.id), &a.access).await;
    assert_eq!(blocked_pending.status, StatusCode::NO_CONTENT);
    for ws in [&mut ws_a, &mut ws_b] {
        let event = expect_event(ws, "friendship.removed").await;
        assert_eq!(event["payload"], expected_removed);
    }
    for token in [&a.access, &b.access] {
        let (incoming, outgoing) = requests_lists(&env.app, token).await;
        assert!(incoming.is_empty());
        assert!(outgoing.is_empty());
    }
    let pending_left: i64 = sqlx::query_scalar("SELECT count(*) FROM friendships WHERE id = $1")
        .bind(Uuid::parse_str(&pending_id).unwrap())
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(pending_left, 0);

    // Block/unblock self and unknown targets.
    for response in [
        put_auth(&env.app, &format!("/v1/blocks/{}", a.id), &a.access).await,
        delete_auth(&env.app, &format!("/v1/blocks/{}", a.id), &a.access).await,
    ] {
        assert_eq!(response.status, StatusCode::BAD_REQUEST);
        assert_eq!(response.error_code(), "BAD_REQUEST");
    }
    for response in [
        put_auth(
            &env.app,
            &format!("/v1/blocks/{}", Uuid::now_v7()),
            &a.access,
        )
        .await,
        delete_auth(
            &env.app,
            &format!("/v1/blocks/{}", Uuid::now_v7()),
            &a.access,
        )
        .await,
    ] {
        assert_eq!(response.status, StatusCode::NOT_FOUND);
        assert_eq!(response.error_code(), "NOT_FOUND");
    }
    for response in [
        put_auth(&env.app, "/v1/blocks/not-a-uuid", &a.access).await,
        delete_auth(&env.app, "/v1/blocks/not-a-uuid", &a.access).await,
    ] {
        assert_eq!(response.status, StatusCode::BAD_REQUEST);
        assert_eq!(response.error_code(), "BAD_REQUEST");
    }
}

#[tokio::test]
async fn blocked_users_list_is_own_blocks_ordered_and_tracks_unblock() {
    let env = start_env(|_| {}).await;
    let a = new_user(&env.app).await;
    let b = new_user(&env.app).await;
    let c = new_user(&env.app).await;
    let d = new_user(&env.app).await;

    // Tokenless -> 401 envelope.
    let tokenless = get_with_auth(&env.app, "/v1/blocks", None).await;
    assert_eq!(tokenless.status, StatusCode::UNAUTHORIZED);
    assert_eq!(tokenless.error_code(), "UNAUTHORIZED");

    // Empty list -> 200 { "blocks": [] }, no-store.
    let empty = get_with_auth(&env.app, "/v1/blocks", Some(&a.access)).await;
    assert_eq!(empty.status, StatusCode::OK);
    assert_eq!(sorted_keys(&empty.body), vec!["blocks"]);
    assert_eq!(empty.body, json!({ "blocks": [] }));
    assert_eq!(
        empty
            .headers
            .get(header::CACHE_CONTROL)
            .and_then(|value| value.to_str().ok()),
        Some("no-store")
    );

    // A and B become friends; A blocks B -> friendship removed, block still
    // listed (blocks survive with friendship-removal semantics).
    let request = send_request_ok(&env.app, &a.access, &b.id).await;
    let request_id = request["id"].as_str().unwrap().to_owned();
    let _ = accept_ok(&env.app, &b.access, &request_id).await;
    assert_eq!(friends_list(&env.app, &a.access).await.len(), 1);
    let blocked = put_auth(&env.app, &format!("/v1/blocks/{}", b.id), &a.access).await;
    assert_eq!(blocked.status, StatusCode::NO_CONTENT);
    assert!(friends_list(&env.app, &a.access).await.is_empty());

    let after_b = get_with_auth(&env.app, "/v1/blocks", Some(&a.access)).await;
    assert_eq!(after_b.status, StatusCode::OK);
    assert_eq!(sorted_keys(&after_b.body), vec!["blocks"]);
    assert_eq!(
        after_b
            .headers
            .get(header::CACHE_CONTROL)
            .and_then(|value| value.to_str().ok()),
        Some("no-store")
    );
    let blocks_b = after_b.body["blocks"].as_array().expect("blocks array");
    assert_eq!(blocks_b.len(), 1);
    assert_public_user_shape(&blocks_b[0]);
    assert_eq!(blocks_b[0]["id"], b.id.as_str());
    assert_eq!(blocks_b[0]["username"], b.username.as_str());

    // A blocks C: both listed ordered by username ASC (citext).
    let blocked_c = put_auth(&env.app, &format!("/v1/blocks/{}", c.id), &a.access).await;
    assert_eq!(blocked_c.status, StatusCode::NO_CONTENT);
    let listed = get_with_auth(&env.app, "/v1/blocks", Some(&a.access)).await;
    assert_eq!(listed.status, StatusCode::OK);
    let blocks = listed.body["blocks"].as_array().expect("blocks array");
    assert_eq!(blocks.len(), 2);
    for block in blocks {
        assert_public_user_shape(block);
    }
    let mut expected_usernames = vec![b.username.clone(), c.username.clone()];
    expected_usernames.sort_by_cached_key(|name| name.to_lowercase());
    let listed_usernames: Vec<&str> = blocks
        .iter()
        .map(|block| block["username"].as_str().expect("username"))
        .collect();
    assert_eq!(listed_usernames, expected_usernames);
    let listed_ids: Vec<&str> = blocks
        .iter()
        .map(|block| block["id"].as_str().expect("id"))
        .collect();
    assert!(listed_ids.contains(&b.id.as_str()));
    assert!(listed_ids.contains(&c.id.as_str()));

    // D blocks A: A's list is still only A's own blocks (does not include D);
    // D's list contains A.
    let d_blocks_a = put_auth(&env.app, &format!("/v1/blocks/{}", a.id), &d.access).await;
    assert_eq!(d_blocks_a.status, StatusCode::NO_CONTENT);
    let a_list = get_with_auth(&env.app, "/v1/blocks", Some(&a.access)).await;
    let a_blocks = a_list.body["blocks"].as_array().expect("blocks array");
    assert_eq!(a_blocks.len(), 2);
    assert!(a_blocks.iter().all(|block| block["id"] != d.id.as_str()));
    let d_list = get_with_auth(&env.app, "/v1/blocks", Some(&d.access)).await;
    let d_blocks = d_list.body["blocks"].as_array().expect("blocks array");
    assert_eq!(d_blocks.len(), 1);
    assert_eq!(d_blocks[0]["id"], a.id.as_str());

    // Unblock B: disappears from A's list; unblocking does not restore the
    // friendship; B itself was not removed from other users' lists.
    let unblocked = delete_auth(&env.app, &format!("/v1/blocks/{}", b.id), &a.access).await;
    assert_eq!(unblocked.status, StatusCode::NO_CONTENT);
    let after_unblock = get_with_auth(&env.app, "/v1/blocks", Some(&a.access)).await;
    let remaining = after_unblock.body["blocks"]
        .as_array()
        .expect("blocks array");
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0]["id"], c.id.as_str());
    assert!(friends_list(&env.app, &a.access).await.is_empty());
    let b_list = get_with_auth(&env.app, "/v1/blocks", Some(&b.access)).await;
    assert_eq!(b_list.status, StatusCode::OK);
    assert_eq!(b_list.body, json!({ "blocks": [] }));
}

#[tokio::test]
async fn user_search_behavior_escaping_ordering_limit_and_errors() {
    let env = start_env(|_| {}).await;
    let pool = pool().await;
    let token = unique_token("t");
    let caller = register_and_login_named(&env.app, &format!("me{token}"), "Search Caller").await;

    // Ordering users: two username-prefix matches and one non-prefix match.
    let prefix_a = insert_user_direct(&pool, &format!("{token}_a"), "Alpha One").await;
    let prefix_c = insert_user_direct(&pool, &format!("{token}_c"), "Alpha Two").await;
    let contains_b = insert_user_direct(&pool, &format!("z{token}_b"), "Alpha Three").await;

    // Display-name-only match for a distinct token.
    let display_token = unique_token("d");
    let display_user = insert_user_direct(
        &pool,
        &format!("disp{}", &Uuid::new_v4().simple().to_string()[..8]),
        &format!("Unique Display {display_token}"),
    )
    .await;

    // Escaping fixtures use a separate token so they never match `token`.
    // Display names include the unique token so repeated test runs never
    // collide with previously inserted rows.
    let escape_token = unique_token("e");
    let percent_token = format!("pct{escape_token}");
    let percent_user = insert_user_direct(
        &pool,
        &format!("pcta{escape_token}"),
        &format!("100% {percent_token}"),
    )
    .await;
    let non_percent_user = insert_user_direct(
        &pool,
        &format!("pctb{escape_token}"),
        &format!("100X {percent_token}"),
    )
    .await;
    let underscore_token = format!("us_{escape_token}");
    let underscore_user = insert_user_direct(
        &pool,
        &format!("usa{escape_token}"),
        &format!("alpha_beta_{underscore_token}"),
    )
    .await;
    let non_underscore_user = insert_user_direct(
        &pool,
        &format!("usb{escape_token}"),
        &format!("alphaXbeta_{underscore_token}"),
    )
    .await;
    let backslash_user = insert_user_direct(
        &pool,
        &format!("bsa{escape_token}"),
        &format!(r"back\slash_{escape_token}"),
    )
    .await;
    let non_backslash_user = insert_user_direct(
        &pool,
        &format!("bsb{escape_token}"),
        &format!("backXslash_{escape_token}"),
    )
    .await;

    // Prefix matches first (username ASC), then contains matches (username ASC).
    let results = search_ok(&env.app, &caller.access, &token).await;
    assert_eq!(
        usernames_of(&results),
        vec![
            format!("{token}_a"),
            format!("{token}_c"),
            format!("z{token}_b"),
        ]
    );
    assert_eq!(results[0]["id"], prefix_a.as_str());
    assert_eq!(results[1]["id"], prefix_c.as_str());
    assert_eq!(results[2]["id"], contains_b.as_str());

    // Search is case-insensitive on username and display name.
    let upper = search_ok(&env.app, &caller.access, &token.to_uppercase()).await;
    assert_eq!(usernames_of(&upper), usernames_of(&results));
    let display_results = search_ok(&env.app, &caller.access, &display_token.to_uppercase()).await;
    assert_eq!(display_results.len(), 1);
    assert_eq!(display_results[0]["id"], display_user.as_str());

    // Caller themself is always excluded.
    let self_search = search_ok(&env.app, &caller.access, &caller.username).await;
    assert!(
        self_search.is_empty(),
        "caller must not appear in search results"
    );

    // `%`, `_`, and `\` are matched literally (not as wildcards/escape).
    let percent_results =
        search_ok(&env.app, &caller.access, &format!("100% {percent_token}")).await;
    assert_eq!(percent_results.len(), 1);
    assert_eq!(percent_results[0]["id"], percent_user.as_str());
    assert_ne!(percent_results[0]["id"], non_percent_user.as_str());

    let underscore_results = search_ok(
        &env.app,
        &caller.access,
        &format!("alpha_beta_{underscore_token}"),
    )
    .await;
    assert_eq!(underscore_results.len(), 1);
    assert_eq!(underscore_results[0]["id"], underscore_user.as_str());
    assert_ne!(underscore_results[0]["id"], non_underscore_user.as_str());

    let backslash_query = format!(r"back\slash_{escape_token}");
    let backslash_results = search_ok(&env.app, &caller.access, &backslash_query).await;
    assert_eq!(backslash_results.len(), 1);
    assert_eq!(backslash_results[0]["id"], backslash_user.as_str());
    assert_ne!(backslash_results[0]["id"], non_backslash_user.as_str());

    // A bare `%` wildcard must not match every user either.
    let wildcard_only = search_ok(&env.app, &caller.access, "%").await;
    assert!(
        wildcard_only.len() <= 20
            && wildcard_only.iter().all(|user| {
                let id = user["id"].as_str().unwrap();
                id != non_percent_user.as_str()
                    && id != non_underscore_user.as_str()
                    && id != non_backslash_user.as_str()
            }),
        "bare % must be treated literally"
    );

    // Exclude users with a block in either direction.
    let block_token = unique_token("b");
    let blocked_target = insert_user_direct(
        &pool,
        &format!("blk1{block_token}"),
        &format!("Block One {block_token}"),
    )
    .await;
    let blocker = register_and_login_named(
        &env.app,
        &format!("blk2{block_token}"),
        &format!("Block Two {block_token}"),
    )
    .await;
    assert_eq!(
        put_auth(
            &env.app,
            &format!("/v1/blocks/{blocked_target}"),
            &caller.access
        )
        .await
        .status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        put_auth(
            &env.app,
            &format!("/v1/blocks/{}", caller.id),
            &blocker.access
        )
        .await
        .status,
        StatusCode::NO_CONTENT
    );
    let blocked_search = search_ok(&env.app, &caller.access, &block_token).await;
    assert!(
        blocked_search.is_empty(),
        "blocked users in either direction must be excluded: {blocked_search:?}"
    );
    assert!(
        !blocked_search
            .iter()
            .any(|user| user["id"] == blocked_target.as_str())
    );
    assert!(
        !blocked_search
            .iter()
            .any(|user| user["id"] == blocker.id.as_str())
    );

    // Limit 20, ordered by username ASC (all prefix matches).
    let limit_token = unique_token("l");
    for i in 0..25 {
        insert_user_direct(
            &pool,
            &format!("{limit_token}{i:02}"),
            &format!("Limit User {i:02}"),
        )
        .await;
    }
    let limited = search_ok(&env.app, &caller.access, &limit_token).await;
    assert_eq!(limited.len(), 20, "search must cap results at 20");
    let expected_usernames: Vec<String> = (0..20).map(|i| format!("{limit_token}{i:02}")).collect();
    assert_eq!(usernames_of(&limited), expected_usernames);
    assert_eq!(
        usernames_of(&limited)
            .into_iter()
            .collect::<HashSet<_>>()
            .len(),
        20
    );

    // Query validation: missing/blank/too long -> 400 envelope.
    let missing_query = get_with_auth(&env.app, "/v1/users", Some(&caller.access)).await;
    assert_eq!(missing_query.status, StatusCode::BAD_REQUEST);
    assert_eq!(missing_query.error_code(), "BAD_REQUEST");
    for uri in [
        "/v1/users?query=".to_owned(),
        format!("/v1/users?query={}", encode_query_component("   ")),
        format!("/v1/users?query={}", "a".repeat(65)),
    ] {
        let response = get_with_auth(&env.app, &uri, Some(&caller.access)).await;
        assert_eq!(response.status, StatusCode::BAD_REQUEST, "uri {uri}");
        assert_eq!(response.error_code(), "BAD_REQUEST", "uri {uri}");
    }
    // Exactly 64 chars is accepted.
    let max_query = search_users(&env.app, &caller.access, &"a".repeat(64)).await;
    assert_eq!(max_query.status, StatusCode::OK);
    assert!(max_query.body["users"].as_array().unwrap().is_empty());

    // Unauthenticated search -> 401.
    let unauth = get_with_auth(&env.app, "/v1/users?query=abc", None).await;
    assert_eq!(unauth.status, StatusCode::UNAUTHORIZED);
    assert_eq!(unauth.error_code(), "UNAUTHORIZED");
}

#[tokio::test]
async fn concurrent_friend_requests_serialize_per_pair() {
    let env = start_env(|_| {}).await;
    let pool = pool().await;
    let a = new_user(&env.app).await;
    let b = new_user(&env.app).await;
    let c = new_user(&env.app).await;

    // Simultaneous opposite-direction requests: exactly one 201 and one 409.
    let (first, second) = tokio::join!(
        send_request_rest(&env.app, &a.access, &b.id),
        send_request_rest(&env.app, &b.access, &a.id),
    );
    let created = [first.status, second.status]
        .iter()
        .filter(|status| **status == StatusCode::CREATED)
        .count();
    let conflicts = [first.status, second.status]
        .iter()
        .filter(|status| **status == StatusCode::CONFLICT)
        .count();
    assert_eq!(
        created, 1,
        "exactly one opposite-direction request must win"
    );
    assert_eq!(
        conflicts, 1,
        "the other opposite-direction request must conflict"
    );
    let conflict = if first.status == StatusCode::CONFLICT {
        &first
    } else {
        &second
    };
    assert_eq!(conflict.error_code(), "CONFLICT");
    assert!(
        matches!(
            conflict.error_message(),
            "Friend request already sent" | "This user already sent you a friend request"
        ),
        "unexpected conflict message: {}",
        conflict.error_message()
    );
    let (pair_a, pair_b) = {
        let (ua, ub) = canonical_pair_ids(&a.id, &b.id);
        (Uuid::parse_str(&ua).unwrap(), Uuid::parse_str(&ub).unwrap())
    };
    let rows_ab: i64 =
        sqlx::query_scalar("SELECT count(*) FROM friendships WHERE user_a = $1 AND user_b = $2")
            .bind(pair_a)
            .bind(pair_b)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(rows_ab, 1);

    // Simultaneous duplicate same-direction requests: exactly one 201 and one 409.
    let (first, second) = tokio::join!(
        send_request_rest(&env.app, &a.access, &c.id),
        send_request_rest(&env.app, &a.access, &c.id),
    );
    let created = [first.status, second.status]
        .iter()
        .filter(|status| **status == StatusCode::CREATED)
        .count();
    let conflicts = [first.status, second.status]
        .iter()
        .filter(|status| **status == StatusCode::CONFLICT)
        .count();
    assert_eq!(created, 1, "exactly one duplicate request must win");
    assert_eq!(conflicts, 1, "the duplicate request must conflict");
    let conflict = if first.status == StatusCode::CONFLICT {
        &first
    } else {
        &second
    };
    assert_eq!(conflict.error_code(), "CONFLICT");
    assert_eq!(conflict.error_message(), "Friend request already sent");
    let (pair_a, pair_c) = {
        let (ua, uc) = canonical_pair_ids(&a.id, &c.id);
        (Uuid::parse_str(&ua).unwrap(), Uuid::parse_str(&uc).unwrap())
    };
    let rows_ac: i64 =
        sqlx::query_scalar("SELECT count(*) FROM friendships WHERE user_a = $1 AND user_b = $2")
            .bind(pair_a)
            .bind(pair_c)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(rows_ac, 1);
}

#[tokio::test]
async fn ws_fan_out_all_connections_recipient_only_and_outsider_isolated() {
    let env = start_env(|_| {}).await;
    let a = new_user(&env.app).await;
    let b = new_user(&env.app).await;
    let c = new_user(&env.app).await;
    let (user_a, user_b) = canonical_pair_ids(&a.id, &b.id);

    let mut ws_a1 = connect_and_ready(&env, &a.access).await;
    let mut ws_a2 = connect_and_ready(&env, &a.access).await;
    let mut ws_b1 = connect_and_ready(&env, &b.access).await;
    let mut ws_b2 = connect_and_ready(&env, &b.access).await;
    let mut ws_c = connect_and_ready(&env, &c.access).await;

    // Friend request event goes to the recipient only, on all their connections.
    let request = send_request_ok(&env.app, &a.access, &b.id).await;
    let request_id = request["id"].as_str().unwrap().to_owned();
    let expected_request_event = json!({
        "id": request_id,
        "from_user_id": a.id,
        "to_user_id": b.id,
        "created_at": request["created_at"],
    });
    for ws in [&mut ws_b1, &mut ws_b2] {
        let event = expect_event(ws, "friend.request.created").await;
        assert_eq!(sorted_keys(&event), vec!["payload", "type", "v"]);
        assert_eq!(event["v"], 1);
        assert_eq!(event["payload"], expected_request_event);
    }
    // Requester's connections receive nothing.
    let (a1_none, a2_none) = tokio::join!(
        recv_json_within(&mut ws_a1, Duration::from_millis(250)),
        recv_json_within(&mut ws_a2, Duration::from_millis(250)),
    );
    assert!(a1_none.is_none());
    assert!(a2_none.is_none());

    // Accept -> friendship.created reaches both users' connections.
    let _ = accept_ok(&env.app, &b.access, &request_id).await;
    let mut expected_friendship_event: Option<Value> = None;
    for ws in [&mut ws_a1, &mut ws_a2, &mut ws_b1, &mut ws_b2] {
        let event = expect_event(ws, "friendship.created").await;
        assert_eq!(sorted_keys(&event), vec!["payload", "type", "v"]);
        assert_eq!(event["type"], "friendship.created");
        let friendship = &event["payload"]["friendship"];
        assert_friendship_shape(friendship);
        assert_eq!(friendship["id"], request_id.as_str());
        assert_eq!(friendship["user_a"], user_a.as_str());
        assert_eq!(friendship["user_b"], user_b.as_str());
        assert_eq!(friendship["requested_by"], a.id.as_str());
        assert_eq!(friendship["status"], "accepted");
        match &expected_friendship_event {
            Some(expected) => assert_eq!(&event, expected),
            None => expected_friendship_event = Some(event),
        }
    }

    // Remove -> friendship.removed reaches both users' connections.
    let removed = delete_auth(&env.app, &format!("/v1/friends/{}", b.id), &a.access).await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT);
    let expected_removed = json!({ "user_a": user_a, "user_b": user_b });
    for ws in [&mut ws_a1, &mut ws_a2, &mut ws_b1, &mut ws_b2] {
        let event = expect_event(ws, "friendship.removed").await;
        assert_eq!(event["payload"], expected_removed);
    }

    // Outsider C received no events at all.
    assert!(
        recv_json_within(&mut ws_c, Duration::from_millis(300))
            .await
            .is_none(),
        "outsider must not receive friend events"
    );
}

#[tokio::test]
async fn friend_request_and_user_search_rate_limits() {
    let env = start_env(|config| {
        config.rate_limits.friend_request_per_user = RateLimitConfig::new(2, 3600);
        config.rate_limits.user_search_per_user = RateLimitConfig::new(2, 60);
    })
    .await;
    let a = new_user(&env.app).await;
    let b = new_user(&env.app).await;

    // A: first request consumes slot 1 (201); second attempt consumes slot 2
    // (409 from the service); third is limited before reaching the service.
    assert_eq!(
        send_request_rest(&env.app, &a.access, &b.id).await.status,
        StatusCode::CREATED
    );
    assert_eq!(
        send_request_rest(&env.app, &a.access, &b.id).await.status,
        StatusCode::CONFLICT
    );
    let limited_request = send_request_rest(&env.app, &a.access, &b.id).await;
    assert_eq!(limited_request.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(limited_request.error_code(), "TOO_MANY_REQUESTS");
    let retry_after = limited_request.retry_after();
    assert!(
        (1..=3600).contains(&retry_after),
        "unexpected Retry-After: {retry_after}"
    );

    // B: independent search bucket, 2 per minute.
    for _ in 0..2 {
        let search = search_users(&env.app, &b.access, "u").await;
        assert_eq!(search.status, StatusCode::OK);
    }
    let limited_search = search_users(&env.app, &b.access, "u").await;
    assert_eq!(limited_search.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(limited_search.error_code(), "TOO_MANY_REQUESTS");
    let retry_after = limited_search.retry_after();
    assert!(
        (1..=60).contains(&retry_after),
        "unexpected Retry-After: {retry_after}"
    );
}

#[tokio::test]
async fn accept_pending_request_is_forbidden_when_a_block_row_exists() {
    let env = start_env(|_| {}).await;
    let pool = pool().await;
    let a = new_user(&env.app).await;
    let b = new_user(&env.app).await;

    let request = send_request_ok(&env.app, &a.access, &b.id).await;
    let request_id = request["id"].as_str().unwrap().to_owned();

    // Simulate a stale block row while the request is still pending (the
    // normal block endpoint deletes pending rows atomically).
    sqlx::query("INSERT INTO user_blocks (blocker_id, blocked_id) VALUES ($1, $2)")
        .bind(Uuid::parse_str(&a.id).unwrap())
        .bind(Uuid::parse_str(&b.id).unwrap())
        .execute(&pool)
        .await
        .expect("insert block row");

    let accept = accept_rest(&env.app, &b.access, &request_id).await;
    assert_eq!(accept.status, StatusCode::FORBIDDEN);
    assert_eq!(accept.error_code(), "FORBIDDEN");
    assert_eq!(accept.error_message(), "Cannot accept this request");

    // The pending row was not modified by the forbidden accept.
    let (incoming, _) = requests_lists(&env.app, &b.access).await;
    assert_eq!(incoming.len(), 1);
    assert_eq!(incoming[0]["id"], request_id.as_str());
}
