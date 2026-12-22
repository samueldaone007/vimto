//! DB-backed + WebSocket integration tests for Phase 4: messages, tombstones,
//! cursor pagination, read state, typing, rate limits, and realtime fan-out.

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
use futures_util::{SinkExt, StreamExt};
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

struct MsgEnv {
    app: Router,
    addr: SocketAddr,
    server_task: JoinHandle<()>,
}

impl Drop for MsgEnv {
    fn drop(&mut self) {
        self.server_task.abort();
    }
}

impl MsgEnv {
    fn ws_url(&self, ticket: &str) -> String {
        format!("ws://{}/v1/ws?ticket={ticket}", self.addr)
    }
}

async fn start_env(tweak: impl FnOnce(&mut Config)) -> MsgEnv {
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
    MsgEnv {
        app,
        addr,
        server_task,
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

async fn patch_auth(app: &Router, uri: &str, body: Value, token: &str) -> TestResponse {
    send_with(
        app,
        build_request(Method::PATCH, uri, Some(body), Some(token), default_ip()),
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

struct TestUser {
    id: String,
    access: String,
}

async fn new_user(app: &Router) -> TestUser {
    let username = unique_username();
    let register = post_json(
        app,
        "/v1/auth/register",
        json!({
            "username": &username,
            "display_name": "Phase Four Tester",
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
    }
}

async fn create_community_rest(app: &Router, token: &str, name: &str) -> Value {
    let response = post_auth(app, "/v1/communities", json!({ "name": name }), token).await;
    assert_eq!(
        response.status,
        StatusCode::CREATED,
        "create community failed: {}",
        String::from_utf8_lossy(&response.raw)
    );
    response.body["community"].clone()
}

async fn join_rest(app: &Router, token: &str, code: &str) -> Value {
    let response = post_auth(
        app,
        "/v1/communities/join",
        json!({ "invite_code": code }),
        token,
    )
    .await;
    assert_eq!(
        response.status,
        StatusCode::OK,
        "join failed: {}",
        String::from_utf8_lossy(&response.raw)
    );
    response.body["community"].clone()
}

async fn channels_rest(app: &Router, token: &str, community_id: &str) -> Vec<Value> {
    let response = get_with_auth(
        app,
        &format!("/v1/communities/{community_id}/channels"),
        Some(token),
    )
    .await;
    assert_eq!(response.status, StatusCode::OK);
    response.body["channels"]
        .as_array()
        .expect("channels array")
        .clone()
}

/// Returns the default `general` (text) and `lounge` (voice) channel ids.
async fn default_channel_ids(app: &Router, token: &str, community_id: &str) -> (String, String) {
    let channels = channels_rest(app, token, community_id).await;
    let general = channels
        .iter()
        .find(|channel| channel["name"] == "general")
        .expect("general channel")["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let lounge = channels
        .iter()
        .find(|channel| channel["name"] == "lounge")
        .expect("lounge channel")["id"]
        .as_str()
        .unwrap()
        .to_owned();
    (general, lounge)
}

async fn create_channel_rest(app: &Router, token: &str, community_id: &str, name: &str) -> Value {
    let response = post_auth(
        app,
        &format!("/v1/communities/{community_id}/channels"),
        json!({ "name": name, "kind": "text" }),
        token,
    )
    .await;
    assert_eq!(
        response.status,
        StatusCode::CREATED,
        "create channel failed: {}",
        String::from_utf8_lossy(&response.raw)
    );
    response.body["channel"].clone()
}

async fn send_message_rest(
    app: &Router,
    token: &str,
    channel_id: &str,
    content: &str,
) -> TestResponse {
    post_auth(
        app,
        &format!("/v1/channels/{channel_id}/messages"),
        json!({ "content": content }),
        token,
    )
    .await
}

async fn send_message_ok(app: &Router, token: &str, channel_id: &str, content: &str) -> Value {
    let response = send_message_rest(app, token, channel_id, content).await;
    assert_eq!(
        response.status,
        StatusCode::CREATED,
        "send failed: {}",
        String::from_utf8_lossy(&response.raw)
    );
    response.body["message"].clone()
}

struct BasicSetup {
    a: TestUser,
    b: TestUser,
    c: TestUser,
    community_id: String,
    general_id: String,
    lounge_id: String,
}

/// A owns a community; B joins as a member; C stays an outsider (no shared
/// community). Returns default channel ids.
async fn setup_basic(env: &MsgEnv) -> BasicSetup {
    let a = new_user(&env.app).await;
    let b = new_user(&env.app).await;
    let c = new_user(&env.app).await;
    let community = create_community_rest(&env.app, &a.access, "Message Club").await;
    let community_id = community["id"].as_str().unwrap().to_owned();
    let code = community["invite_code"].as_str().unwrap().to_owned();
    join_rest(&env.app, &b.access, &code).await;
    let (general_id, lounge_id) = default_channel_ids(&env.app, &a.access, &community_id).await;
    BasicSetup {
        a,
        b,
        c,
        community_id,
        general_id,
        lounge_id,
    }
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

fn assert_message_shape(message: &Value) {
    assert_eq!(
        sorted_keys(message),
        vec![
            "author",
            "author_id",
            "channel_id",
            "content",
            "created_at",
            "deleted_at",
            "edited_at",
            "id"
        ]
    );
    assert_public_user_shape(&message["author"]);
    assert!(Uuid::parse_str(message["id"].as_str().expect("message id")).is_ok());
    assert!(Uuid::parse_str(message["channel_id"].as_str().expect("channel id")).is_ok());
    assert_eq!(message["author"]["id"], message["author_id"]);
    assert!(
        DateTime::parse_from_rfc3339(message["created_at"].as_str().expect("created_at")).is_ok()
    );
    if let Some(edited_at) = message["edited_at"].as_str() {
        assert!(DateTime::parse_from_rfc3339(edited_at).is_ok());
    } else {
        assert!(message["edited_at"].is_null());
    }
    if let Some(deleted_at) = message["deleted_at"].as_str() {
        assert!(DateTime::parse_from_rfc3339(deleted_at).is_ok());
        assert!(message["content"].is_null());
    } else {
        assert!(message["deleted_at"].is_null());
        assert!(message["content"].is_string());
    }
    let raw = message.to_string();
    assert!(!raw.contains("password"));
    assert!(!raw.contains("$argon2"));
}

async fn issue_ticket(env: &MsgEnv, access: &str) -> TestResponse {
    send_with(
        &env.app,
        build_request(
            Method::POST,
            "/v1/auth/ws-ticket",
            None,
            Some(access),
            default_ip(),
        ),
    )
    .await
}

async fn connect_ticket(env: &MsgEnv, ticket: &str) -> ClientWs {
    let url = env.ws_url(ticket);
    let (ws, _) = connect_async(url.as_str()).await.expect("ws connect");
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

async fn expect_message_event(ws: &mut ClientWs, kind: &str, message_id: &str) -> Value {
    recv_matching(ws, Duration::from_secs(3), |event| {
        event["type"] == kind && event["payload"]["message"]["id"] == message_id
    })
    .await
    .unwrap_or_else(|| panic!("expected WS event {kind:?} for message {message_id} within 3s"))
}

async fn expect_deleted_event(ws: &mut ClientWs, message_id: &str) -> Value {
    recv_matching(ws, Duration::from_secs(3), |event| {
        event["type"] == "message.deleted" && event["payload"]["id"] == message_id
    })
    .await
    .unwrap_or_else(|| panic!("expected message.deleted for {message_id} within 3s"))
}

async fn connect_and_ready(env: &MsgEnv, access: &str) -> (ClientWs, Value) {
    let ticket_response = issue_ticket(env, access).await;
    assert_eq!(
        ticket_response.status,
        StatusCode::OK,
        "ws-ticket failed: {}",
        String::from_utf8_lossy(&ticket_response.raw)
    );
    let ticket = ticket_response.body["ticket"].as_str().expect("ticket");
    let mut ws = connect_ticket(env, ticket).await;
    let ready = recv_json_within(&mut ws, Duration::from_secs(3))
        .await
        .expect("ready frame");
    assert_eq!(ready["v"], 1);
    assert_eq!(ready["type"], "ready");
    assert_eq!(
        sorted_keys(&ready["payload"]),
        vec![
            "communities",
            "online_user_ids",
            "read_state",
            "user",
            "voice_states"
        ]
    );
    (ws, ready["payload"].clone())
}

async fn send_typing_frame(ws: &mut ClientWs, payload: Value) {
    let frame = json!({ "v": 1, "type": "typing.start", "payload": payload });
    ws.send(WsMessage::text(frame.to_string()))
        .await
        .expect("send typing.start");
}

#[tokio::test]
async fn send_list_pagination_and_validation() {
    let env = start_env(|_| {}).await;
    let s = setup_basic(&env).await;

    // Unauthenticated requests -> 401 envelope.
    for (method, body) in [
        (Method::GET, None),
        (Method::POST, Some(json!({ "content": "hello" }))),
    ] {
        let uri = format!("/v1/channels/{}/messages", s.general_id);
        let response = send_with(
            &env.app,
            build_request(method.clone(), &uri, body, None, default_ip()),
        )
        .await;
        assert_eq!(response.status, StatusCode::UNAUTHORIZED, "{method} {uri}");
        assert_eq!(response.error_code(), "UNAUTHORIZED");
    }

    // Send 5 messages alternating authors.
    let mut sent_ids = Vec::new();
    for i in 0..5 {
        let (token, author) = if i % 2 == 0 {
            (&s.a.access, &s.a.id)
        } else {
            (&s.b.access, &s.b.id)
        };
        let content = format!("message-{i}");
        let response = send_message_rest(&env.app, token, &s.general_id, &content).await;
        assert_eq!(response.status, StatusCode::CREATED);
        assert_eq!(sorted_keys(&response.body), vec!["message"]);
        let message = &response.body["message"];
        assert_message_shape(message);
        assert_eq!(message["channel_id"], s.general_id.as_str());
        assert_eq!(message["content"], content.as_str());
        assert_eq!(message["author_id"], author.as_str());
        let raw = String::from_utf8_lossy(&response.raw);
        assert!(!raw.contains("password"));
        assert!(!raw.contains("$argon2"));
        sent_ids.push(Uuid::parse_str(message["id"].as_str().unwrap()).unwrap());
    }

    // Contract order is `id DESC`; UUIDv7 ids are the ordering key.
    let mut expected = sent_ids.clone();
    expected.sort();
    expected.reverse();
    let expected_ids: Vec<String> = expected.iter().map(Uuid::to_string).collect();

    // Default limit lists everything, newest first, next_before null.
    let list_all = get_with_auth(
        &env.app,
        &format!("/v1/channels/{}/messages", s.general_id),
        Some(&s.b.access),
    )
    .await;
    assert_eq!(list_all.status, StatusCode::OK);
    assert_eq!(sorted_keys(&list_all.body), vec!["messages", "next_before"]);
    let all = list_all.body["messages"].as_array().unwrap();
    assert_eq!(all.len(), 5);
    let all_ids: Vec<String> = all
        .iter()
        .map(|message| message["id"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(all_ids, expected_ids);
    assert!(list_all.body["next_before"].is_null());
    for message in all {
        assert_message_shape(message);
    }

    // limit=2 pages: 2 + 2 + 1, strictly older cursors, no gaps or duplicates.
    let page1 = get_with_auth(
        &env.app,
        &format!("/v1/channels/{}/messages?limit=2", s.general_id),
        Some(&s.b.access),
    )
    .await;
    assert_eq!(page1.status, StatusCode::OK);
    let page1_ids: Vec<String> = page1.body["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["id"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(page1_ids, expected_ids[0..2]);
    assert_eq!(page1.body["next_before"].as_str().unwrap(), expected_ids[1]);
    let cursor1 = page1.body["next_before"].as_str().unwrap().to_owned();

    let page2 = get_with_auth(
        &env.app,
        &format!(
            "/v1/channels/{}/messages?limit=2&before={cursor1}",
            s.general_id
        ),
        Some(&s.b.access),
    )
    .await;
    assert_eq!(page2.status, StatusCode::OK);
    let page2_ids: Vec<String> = page2.body["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["id"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(page2_ids, expected_ids[2..4]);
    assert_eq!(page2.body["next_before"].as_str().unwrap(), expected_ids[3]);
    let cursor2 = page2.body["next_before"].as_str().unwrap().to_owned();

    let page3 = get_with_auth(
        &env.app,
        &format!(
            "/v1/channels/{}/messages?limit=2&before={cursor2}",
            s.general_id
        ),
        Some(&s.b.access),
    )
    .await;
    assert_eq!(page3.status, StatusCode::OK);
    let page3_ids: Vec<String> = page3.body["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["id"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(page3_ids, expected_ids[4..5]);
    assert!(page3.body["next_before"].is_null());

    let concatenated: Vec<String> = page1_ids
        .into_iter()
        .chain(page2_ids)
        .chain(page3_ids)
        .collect();
    assert_eq!(concatenated, expected_ids);
    let unique: HashSet<&String> = concatenated.iter().collect();
    assert_eq!(unique.len(), 5, "no duplicate messages across pages");

    // `before` returns strictly older messages (the cursor itself is excluded).
    let before_page = get_with_auth(
        &env.app,
        &format!(
            "/v1/channels/{}/messages?before={}",
            s.general_id, expected_ids[2]
        ),
        Some(&s.b.access),
    )
    .await;
    assert_eq!(before_page.status, StatusCode::OK);
    let before_ids: Vec<String> = before_page.body["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["id"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(before_ids, expected_ids[3..5]);
    assert!(before_page.body["next_before"].is_null());

    // Boundary limits 1 and 100 work.
    let limit_one = get_with_auth(
        &env.app,
        &format!("/v1/channels/{}/messages?limit=1", s.general_id),
        Some(&s.b.access),
    )
    .await;
    assert_eq!(limit_one.status, StatusCode::OK);
    assert_eq!(limit_one.body["messages"].as_array().unwrap().len(), 1);
    assert_eq!(
        limit_one.body["next_before"].as_str().unwrap(),
        expected_ids[0]
    );
    let limit_hundred = get_with_auth(
        &env.app,
        &format!("/v1/channels/{}/messages?limit=100", s.general_id),
        Some(&s.b.access),
    )
    .await;
    assert_eq!(limit_hundred.status, StatusCode::OK);
    assert_eq!(limit_hundred.body["messages"].as_array().unwrap().len(), 5);
    assert!(limit_hundred.body["next_before"].is_null());

    // Cursor/limit parsing errors -> 400 envelope.
    for query in [
        "limit=0",
        "limit=101",
        "limit=abc",
        "limit=-1",
        "limit=1.5",
        "limit=",
        "before=not-a-uuid",
        "before=",
    ] {
        let response = get_with_auth(
            &env.app,
            &format!("/v1/channels/{}/messages?{query}", s.general_id),
            Some(&s.b.access),
        )
        .await;
        assert_eq!(response.status, StatusCode::BAD_REQUEST, "query {query}");
        assert_eq!(response.error_code(), "BAD_REQUEST", "query {query}");
    }

    // Non-member C sees 404 for list and send; unknown channel 404; bad UUID 400.
    let outsider_list = get_with_auth(
        &env.app,
        &format!("/v1/channels/{}/messages", s.general_id),
        Some(&s.c.access),
    )
    .await;
    assert_eq!(outsider_list.status, StatusCode::NOT_FOUND);
    assert_eq!(outsider_list.error_code(), "NOT_FOUND");
    let outsider_send = send_message_rest(&env.app, &s.c.access, &s.general_id, "nope").await;
    assert_eq!(outsider_send.status, StatusCode::NOT_FOUND);
    assert_eq!(outsider_send.error_code(), "NOT_FOUND");

    let unknown_channel = get_with_auth(
        &env.app,
        &format!("/v1/channels/{}/messages", Uuid::now_v7()),
        Some(&s.a.access),
    )
    .await;
    assert_eq!(unknown_channel.status, StatusCode::NOT_FOUND);
    let bad_channel_id = get_with_auth(
        &env.app,
        "/v1/channels/not-a-uuid/messages",
        Some(&s.a.access),
    )
    .await;
    assert_eq!(bad_channel_id.status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_channel_id.error_message(), "Invalid channel ID");

    // Voice channel -> 400 "Channel is not a text channel" for members;
    // non-members still get 404.
    let voice_list = get_with_auth(
        &env.app,
        &format!("/v1/channels/{}/messages", s.lounge_id),
        Some(&s.a.access),
    )
    .await;
    assert_eq!(voice_list.status, StatusCode::BAD_REQUEST);
    assert_eq!(voice_list.error_code(), "BAD_REQUEST");
    assert_eq!(voice_list.error_message(), "Channel is not a text channel");
    let voice_send = send_message_rest(&env.app, &s.a.access, &s.lounge_id, "hi").await;
    assert_eq!(voice_send.status, StatusCode::BAD_REQUEST);
    assert_eq!(voice_send.error_message(), "Channel is not a text channel");
    let voice_outsider = get_with_auth(
        &env.app,
        &format!("/v1/channels/{}/messages", s.lounge_id),
        Some(&s.c.access),
    )
    .await;
    assert_eq!(voice_outsider.status, StatusCode::NOT_FOUND);

    // Content validation: empty/whitespace-only/4001 chars rejected; 4000
    // multibyte chars accepted; raw text (including padding) stored unchanged.
    for bad in [
        String::new(),
        "   ".to_owned(),
        "\n\t \r".to_owned(),
        "x".repeat(4001),
        "é".repeat(4001),
    ] {
        let response = send_message_rest(&env.app, &s.a.access, &s.general_id, &bad).await;
        assert_eq!(response.status, StatusCode::BAD_REQUEST);
        assert_eq!(response.error_code(), "BAD_REQUEST");
    }
    let multibyte = "é".repeat(4000);
    assert_eq!(multibyte.len(), 8000);
    let boundary = send_message_rest(&env.app, &s.a.access, &s.general_id, &multibyte).await;
    assert_eq!(boundary.status, StatusCode::CREATED);
    assert_eq!(boundary.body["message"]["content"], multibyte.as_str());

    let one_char = send_message_rest(&env.app, &s.a.access, &s.general_id, "x").await;
    assert_eq!(one_char.status, StatusCode::CREATED);
    assert_eq!(one_char.body["message"]["content"], "x");

    let padded = send_message_rest(&env.app, &s.a.access, &s.general_id, "  hello  ").await;
    assert_eq!(padded.status, StatusCode::CREATED);
    assert_eq!(padded.body["message"]["content"], "  hello  ");

    // Missing content field -> 400 envelope.
    let missing = post_auth(
        &env.app,
        &format!("/v1/channels/{}/messages", s.general_id),
        json!({}),
        &s.a.access,
    )
    .await;
    assert_eq!(missing.status, StatusCode::BAD_REQUEST);
    assert_eq!(missing.error_code(), "BAD_REQUEST");
}

#[tokio::test]
async fn edit_message_permissions_events_and_validation() {
    let env = start_env(|_| {}).await;
    let a = new_user(&env.app).await;
    let b = new_user(&env.app).await;
    let c = new_user(&env.app).await;
    let d = new_user(&env.app).await;

    let community = create_community_rest(&env.app, &a.access, "Edit Club").await;
    let community_id = community["id"].as_str().unwrap().to_owned();
    let code = community["invite_code"].as_str().unwrap().to_owned();
    join_rest(&env.app, &b.access, &code).await;
    join_rest(&env.app, &c.access, &code).await;
    // C becomes admin; B stays a plain member; D stays an outsider.
    let promoted = patch_auth(
        &env.app,
        &format!("/v1/communities/{community_id}/members/{}", c.id),
        json!({ "role": "admin" }),
        &a.access,
    )
    .await;
    assert_eq!(promoted.status, StatusCode::OK);
    let (general_id, _lounge_id) = default_channel_ids(&env.app, &a.access, &community_id).await;

    let (mut ws_a, _) = connect_and_ready(&env, &a.access).await;
    let (mut ws_b, _) = connect_and_ready(&env, &b.access).await;
    let _ = expect_event(&mut ws_a, "presence.updated").await; // B online
    let (mut ws_d, _) = connect_and_ready(&env, &d.access).await;

    // B sends a message; A and B get the exact message.created payload.
    let created = send_message_rest(&env.app, &b.access, &general_id, "original").await;
    assert_eq!(created.status, StatusCode::CREATED);
    let m1 = created.body["message"].clone();
    let m1_id = m1["id"].as_str().unwrap().to_owned();
    for ws in [&mut ws_a, &mut ws_b] {
        let event = expect_message_event(ws, "message.created", &m1_id).await;
        assert_eq!(sorted_keys(&event), vec!["payload", "type", "v"]);
        assert_eq!(event["v"], 1);
        assert_eq!(event["payload"], json!({ "message": m1 }));
    }
    expect_no_event(&mut ws_d, "message.created", Duration::from_millis(250)).await;

    // Author B edits their own message.
    let edit_by_author = patch_auth(
        &env.app,
        &format!("/v1/messages/{m1_id}"),
        json!({ "content": "edited by author" }),
        &b.access,
    )
    .await;
    assert_eq!(edit_by_author.status, StatusCode::OK);
    assert_eq!(sorted_keys(&edit_by_author.body), vec!["message"]);
    let edited_author = edit_by_author.body["message"].clone();
    assert_message_shape(&edited_author);
    assert_eq!(edited_author["id"], m1_id.as_str());
    assert_eq!(edited_author["content"], "edited by author");
    assert_eq!(edited_author["created_at"], m1["created_at"]);
    assert_eq!(edited_author["author"], m1["author"]);
    assert!(edited_author["edited_at"].as_str().is_some());
    assert!(edited_author["deleted_at"].is_null());
    for ws in [&mut ws_a, &mut ws_b] {
        let event = expect_message_event(ws, "message.updated", &m1_id).await;
        assert_eq!(event["type"], "message.updated");
        assert_eq!(event["payload"], json!({ "message": edited_author }));
    }

    // Admin C edits another user's message.
    let edit_by_admin = patch_auth(
        &env.app,
        &format!("/v1/messages/{m1_id}"),
        json!({ "content": "edited by admin" }),
        &c.access,
    )
    .await;
    assert_eq!(edit_by_admin.status, StatusCode::OK);
    assert_eq!(edit_by_admin.body["message"]["content"], "edited by admin");
    let edited_admin = edit_by_admin.body["message"].clone();
    for ws in [&mut ws_a, &mut ws_b] {
        let event = expect_message_event(ws, "message.updated", &m1_id).await;
        assert_eq!(event["payload"], json!({ "message": edited_admin }));
    }

    // Owner A also edits another user's message.
    let edit_by_owner = patch_auth(
        &env.app,
        &format!("/v1/messages/{m1_id}"),
        json!({ "content": "edited by owner" }),
        &a.access,
    )
    .await;
    assert_eq!(edit_by_owner.status, StatusCode::OK);
    assert_eq!(edit_by_owner.body["message"]["content"], "edited by owner");
    let edited_owner = edit_by_owner.body["message"].clone();
    for ws in [&mut ws_a, &mut ws_b] {
        let event = expect_message_event(ws, "message.updated", &m1_id).await;
        assert_eq!(event["payload"], json!({ "message": edited_owner }));
    }

    // A's message; plain member B cannot edit it (403).
    let m2 = send_message_ok(&env.app, &a.access, &general_id, "owner message").await;
    let m2_id = m2["id"].as_str().unwrap().to_owned();
    for ws in [&mut ws_a, &mut ws_b] {
        let _ = expect_message_event(ws, "message.created", &m2_id).await;
    }
    let forbidden = patch_auth(
        &env.app,
        &format!("/v1/messages/{m2_id}"),
        json!({ "content": "hacked by member" }),
        &b.access,
    )
    .await;
    assert_eq!(forbidden.status, StatusCode::FORBIDDEN);
    assert_eq!(forbidden.error_code(), "FORBIDDEN");

    // Outsider D gets 404; unknown message 404; malformed id 400.
    let outsider_edit = patch_auth(
        &env.app,
        &format!("/v1/messages/{m1_id}"),
        json!({ "content": "outsider edit" }),
        &d.access,
    )
    .await;
    assert_eq!(outsider_edit.status, StatusCode::NOT_FOUND);
    assert_eq!(outsider_edit.error_code(), "NOT_FOUND");
    let unknown_edit = patch_auth(
        &env.app,
        &format!("/v1/messages/{}", Uuid::now_v7()),
        json!({ "content": "ghost" }),
        &a.access,
    )
    .await;
    assert_eq!(unknown_edit.status, StatusCode::NOT_FOUND);
    let bad_uuid = patch_auth(
        &env.app,
        "/v1/messages/not-a-uuid",
        json!({ "content": "x" }),
        &a.access,
    )
    .await;
    assert_eq!(bad_uuid.status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_uuid.error_message(), "Invalid message ID");

    // Validation on a live message.
    for bad in [
        String::new(),
        "   ".to_owned(),
        "x".repeat(4001),
        "é".repeat(4001),
    ] {
        let response = patch_auth(
            &env.app,
            &format!("/v1/messages/{m1_id}"),
            json!({ "content": bad }),
            &b.access,
        )
        .await;
        assert_eq!(response.status, StatusCode::BAD_REQUEST);
        assert_eq!(response.error_code(), "BAD_REQUEST");
    }
    let missing_content = patch_auth(
        &env.app,
        &format!("/v1/messages/{m1_id}"),
        json!({}),
        &b.access,
    )
    .await;
    assert_eq!(missing_content.status, StatusCode::BAD_REQUEST);
    assert_eq!(missing_content.error_code(), "BAD_REQUEST");

    // 4000 multibyte chars accepted.
    let long = "é".repeat(4000);
    let long_edit = patch_auth(
        &env.app,
        &format!("/v1/messages/{m1_id}"),
        json!({ "content": long }),
        &b.access,
    )
    .await;
    assert_eq!(long_edit.status, StatusCode::OK);
    assert_eq!(long_edit.body["message"]["content"], long.as_str());
    for ws in [&mut ws_a, &mut ws_b] {
        let _ = expect_message_event(ws, "message.updated", &m1_id).await;
    }

    // Editing a tombstoned message -> 409 for author/admin; outsider still 404.
    let deleted = delete_auth(&env.app, &format!("/v1/messages/{m1_id}"), &b.access).await;
    assert_eq!(deleted.status, StatusCode::OK);
    for ws in [&mut ws_a, &mut ws_b] {
        let _ = expect_deleted_event(ws, &m1_id).await;
    }
    for token in [&b.access, &c.access, &a.access] {
        let response = patch_auth(
            &env.app,
            &format!("/v1/messages/{m1_id}"),
            json!({ "content": "after delete" }),
            token,
        )
        .await;
        assert_eq!(response.status, StatusCode::CONFLICT);
        assert_eq!(response.error_code(), "CONFLICT");
        assert_eq!(response.error_message(), "Message has been deleted");
    }
    let outsider_tombstone_edit = patch_auth(
        &env.app,
        &format!("/v1/messages/{m1_id}"),
        json!({ "content": "after delete" }),
        &d.access,
    )
    .await;
    assert_eq!(outsider_tombstone_edit.status, StatusCode::NOT_FOUND);

    // Outsider received no create/update/delete events.
    expect_no_event(&mut ws_d, "message.updated", Duration::from_millis(250)).await;
    expect_no_event(&mut ws_d, "message.created", Duration::from_millis(100)).await;
    expect_no_event(&mut ws_d, "message.deleted", Duration::from_millis(100)).await;
}

#[tokio::test]
async fn delete_message_tombstone_events_idempotency_and_permissions() {
    let env = start_env(|_| {}).await;
    let pool = pool().await;
    let a = new_user(&env.app).await;
    let b = new_user(&env.app).await;
    let c = new_user(&env.app).await;
    let d = new_user(&env.app).await;

    let community = create_community_rest(&env.app, &a.access, "Delete Club").await;
    let community_id = community["id"].as_str().unwrap().to_owned();
    let code = community["invite_code"].as_str().unwrap().to_owned();
    join_rest(&env.app, &b.access, &code).await;
    join_rest(&env.app, &c.access, &code).await;
    let promoted = patch_auth(
        &env.app,
        &format!("/v1/communities/{community_id}/members/{}", c.id),
        json!({ "role": "admin" }),
        &a.access,
    )
    .await;
    assert_eq!(promoted.status, StatusCode::OK);
    let (general_id, _lounge_id) = default_channel_ids(&env.app, &a.access, &community_id).await;

    let (mut ws_a, _) = connect_and_ready(&env, &a.access).await;
    let (mut ws_b, _) = connect_and_ready(&env, &b.access).await;
    let _ = expect_event(&mut ws_a, "presence.updated").await;
    let (mut ws_d, _) = connect_and_ready(&env, &d.access).await;

    // B sends a message; message.created payload includes the full message + author.
    let m_author = send_message_ok(&env.app, &b.access, &general_id, "delete me").await;
    let author_msg_id = m_author["id"].as_str().unwrap().to_owned();
    for ws in [&mut ws_a, &mut ws_b] {
        let event = expect_message_event(ws, "message.created", &author_msg_id).await;
        assert_eq!(sorted_keys(&event), vec!["payload", "type", "v"]);
        assert_eq!(event["type"], "message.created");
        assert_eq!(event["payload"], json!({ "message": m_author }));
        assert_eq!(event["payload"]["message"]["author_id"], b.id.as_str());
        assert_eq!(
            event["payload"]["message"]["author"]["username"],
            m_author["author"]["username"]
        );
    }
    expect_no_event(&mut ws_d, "message.created", Duration::from_millis(200)).await;

    // Author deletes own message -> tombstone response.
    let deleted = delete_auth(
        &env.app,
        &format!("/v1/messages/{author_msg_id}"),
        &b.access,
    )
    .await;
    assert_eq!(deleted.status, StatusCode::OK);
    assert_eq!(sorted_keys(&deleted.body), vec!["message"]);
    let tombstone = deleted.body["message"].clone();
    assert_message_shape(&tombstone);
    assert_eq!(tombstone["id"], author_msg_id.as_str());
    assert_eq!(tombstone["channel_id"], general_id.as_str());
    assert_eq!(tombstone["author_id"], b.id.as_str());
    assert_eq!(tombstone["author"]["id"], b.id.as_str());
    assert!(tombstone["content"].is_null());
    assert!(tombstone["edited_at"].is_null());
    let deleted_at = tombstone["deleted_at"]
        .as_str()
        .expect("deleted_at set")
        .to_owned();

    for ws in [&mut ws_a, &mut ws_b] {
        let event = expect_deleted_event(ws, &author_msg_id).await;
        assert_eq!(sorted_keys(&event), vec!["payload", "type", "v"]);
        assert_eq!(event["v"], 1);
        assert_eq!(event["type"], "message.deleted");
        assert_eq!(
            sorted_keys(&event["payload"]),
            vec!["channel_id", "deleted_at", "id"]
        );
        assert_eq!(
            event["payload"],
            json!({
                "id": author_msg_id,
                "channel_id": general_id,
                "deleted_at": deleted_at,
            })
        );
    }
    expect_no_event(&mut ws_d, "message.deleted", Duration::from_millis(200)).await;

    // DB audit: content cleared, deleted_at set.
    let row: (String, Option<DateTime<chrono::Utc>>) =
        sqlx::query_as("SELECT content, deleted_at FROM messages WHERE id = $1")
            .bind(Uuid::parse_str(&author_msg_id).unwrap())
            .fetch_one(&pool)
            .await
            .expect("message row");
    assert_eq!(row.0, "");
    assert!(row.1.is_some());

    // Second delete is idempotent: same tombstone, no second WS event.
    let second_delete = delete_auth(
        &env.app,
        &format!("/v1/messages/{author_msg_id}"),
        &b.access,
    )
    .await;
    assert_eq!(second_delete.status, StatusCode::OK);
    assert_eq!(second_delete.body["message"], tombstone);
    let (none_a, none_b) = tokio::join!(
        recv_matching(&mut ws_a, Duration::from_millis(300), |event| {
            event["type"] == "message.deleted"
        }),
        recv_matching(&mut ws_b, Duration::from_millis(300), |event| {
            event["type"] == "message.deleted"
        }),
    );
    assert!(none_a.is_none(), "second delete must not emit an event");
    assert!(none_b.is_none(), "second delete must not emit an event");

    // History still contains the tombstoned row with content null.
    let history = get_with_auth(
        &env.app,
        &format!("/v1/channels/{general_id}/messages"),
        Some(&a.access),
    )
    .await;
    assert_eq!(history.status, StatusCode::OK);
    let tombstone_in_history = history.body["messages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|message| message["id"] == author_msg_id.as_str())
        .expect("tombstoned message remains in history");
    assert_message_shape(tombstone_in_history);
    assert!(tombstone_in_history["content"].is_null());
    assert_eq!(
        tombstone_in_history["deleted_at"].as_str().unwrap(),
        deleted_at
    );
    assert_eq!(tombstone_in_history["author_id"], b.id.as_str());

    // A's message: plain member B cannot delete (403); outsider D 404.
    let m_owner = send_message_ok(&env.app, &a.access, &general_id, "owner message").await;
    let owner_msg_id = m_owner["id"].as_str().unwrap().to_owned();
    for ws in [&mut ws_a, &mut ws_b] {
        let _ = expect_message_event(ws, "message.created", &owner_msg_id).await;
    }
    let member_delete =
        delete_auth(&env.app, &format!("/v1/messages/{owner_msg_id}"), &b.access).await;
    assert_eq!(member_delete.status, StatusCode::FORBIDDEN);
    assert_eq!(member_delete.error_code(), "FORBIDDEN");
    let outsider_delete =
        delete_auth(&env.app, &format!("/v1/messages/{owner_msg_id}"), &d.access).await;
    assert_eq!(outsider_delete.status, StatusCode::NOT_FOUND);
    assert_eq!(outsider_delete.error_code(), "NOT_FOUND");

    // Admin C deletes another user's message.
    let admin_delete =
        delete_auth(&env.app, &format!("/v1/messages/{owner_msg_id}"), &c.access).await;
    assert_eq!(admin_delete.status, StatusCode::OK);
    let admin_tombstone = admin_delete.body["message"].clone();
    assert!(admin_tombstone["content"].is_null());
    let admin_deleted_at = admin_tombstone["deleted_at"].as_str().unwrap().to_owned();
    for ws in [&mut ws_a, &mut ws_b] {
        let event = expect_deleted_event(ws, &owner_msg_id).await;
        assert_eq!(
            event["payload"],
            json!({
                "id": owner_msg_id,
                "channel_id": general_id,
                "deleted_at": admin_deleted_at,
            })
        );
    }

    // Owner A deletes another user's message.
    let m_b2 = send_message_ok(&env.app, &b.access, &general_id, "B second message").await;
    let b2_id = m_b2["id"].as_str().unwrap().to_owned();
    for ws in [&mut ws_a, &mut ws_b] {
        let _ = expect_message_event(ws, "message.created", &b2_id).await;
    }
    let owner_delete = delete_auth(&env.app, &format!("/v1/messages/{b2_id}"), &a.access).await;
    assert_eq!(owner_delete.status, StatusCode::OK);
    assert!(owner_delete.body["message"]["content"].is_null());
    let owner_deleted_at = owner_delete.body["message"]["deleted_at"]
        .as_str()
        .unwrap()
        .to_owned();
    for ws in [&mut ws_a, &mut ws_b] {
        let event = expect_deleted_event(ws, &b2_id).await;
        assert_eq!(
            event["payload"],
            json!({
                "id": b2_id,
                "channel_id": general_id,
                "deleted_at": owner_deleted_at,
            })
        );
    }

    // Unknown message 404; malformed message id 400.
    let unknown_delete = delete_auth(
        &env.app,
        &format!("/v1/messages/{}", Uuid::now_v7()),
        &a.access,
    )
    .await;
    assert_eq!(unknown_delete.status, StatusCode::NOT_FOUND);
    let bad_id_delete = delete_auth(&env.app, "/v1/messages/not-a-uuid", &a.access).await;
    assert_eq!(bad_id_delete.status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_id_delete.error_message(), "Invalid message ID");

    // Outsider D never received any message event.
    expect_no_event(&mut ws_d, "message.deleted", Duration::from_millis(250)).await;
    expect_no_event(&mut ws_d, "message.created", Duration::from_millis(100)).await;
}

#[tokio::test]
async fn read_state_is_forward_only_validated_and_in_ready_snapshot() {
    let env = start_env(|_| {}).await;
    let s = setup_basic(&env).await;

    // A sends 3 messages; read state is ordered by UUID byte order.
    let mut ids = Vec::new();
    for i in 0..3 {
        let message = send_message_ok(&env.app, &s.a.access, &s.general_id, &format!("m{i}")).await;
        ids.push(Uuid::parse_str(message["id"].as_str().unwrap()).unwrap());
    }
    ids.sort();
    let older = ids[0];
    let newer = ids[2];

    // Unauthenticated -> 401.
    let unauth = post_json(
        &env.app,
        &format!("/v1/channels/{}/read", s.general_id),
        json!({ "last_read_message_id": newer.to_string() }),
    )
    .await;
    assert_eq!(unauth.status, StatusCode::UNAUTHORIZED);

    // First mark read (older message).
    let first = post_auth(
        &env.app,
        &format!("/v1/channels/{}/read", s.general_id),
        json!({ "last_read_message_id": older.to_string() }),
        &s.b.access,
    )
    .await;
    assert_eq!(first.status, StatusCode::OK);
    assert_eq!(sorted_keys(&first.body), vec!["read"]);
    let read1 = &first.body["read"];
    assert_eq!(
        sorted_keys(read1),
        vec!["channel_id", "last_read_message_id", "updated_at"]
    );
    assert_eq!(read1["channel_id"], s.general_id.as_str());
    assert_eq!(read1["last_read_message_id"], older.to_string());
    assert!(DateTime::parse_from_rfc3339(read1["updated_at"].as_str().unwrap()).is_ok());

    // Advance to the newer message.
    let second = post_auth(
        &env.app,
        &format!("/v1/channels/{}/read", s.general_id),
        json!({ "last_read_message_id": newer.to_string() }),
        &s.b.access,
    )
    .await;
    assert_eq!(second.status, StatusCode::OK);
    let read2 = second.body["read"].clone();
    assert_eq!(read2["last_read_message_id"], newer.to_string());
    let updated_at_newer = read2["updated_at"].clone();

    // Older id afterwards does not move it backwards (row unchanged).
    let third = post_auth(
        &env.app,
        &format!("/v1/channels/{}/read", s.general_id),
        json!({ "last_read_message_id": older.to_string() }),
        &s.b.access,
    )
    .await;
    assert_eq!(third.status, StatusCode::OK);
    assert_eq!(third.body["read"], read2);

    // Equal id is also a no-op.
    let fourth = post_auth(
        &env.app,
        &format!("/v1/channels/{}/read", s.general_id),
        json!({ "last_read_message_id": newer.to_string() }),
        &s.b.access,
    )
    .await;
    assert_eq!(fourth.status, StatusCode::OK);
    assert_eq!(fourth.body["read"], read2);

    // Unknown message reference -> 400 "Invalid message reference".
    let unknown_ref = post_auth(
        &env.app,
        &format!("/v1/channels/{}/read", s.general_id),
        json!({ "last_read_message_id": Uuid::now_v7().to_string() }),
        &s.b.access,
    )
    .await;
    assert_eq!(unknown_ref.status, StatusCode::BAD_REQUEST);
    assert_eq!(unknown_ref.error_code(), "BAD_REQUEST");
    assert_eq!(unknown_ref.error_message(), "Invalid message reference");

    // Message from another channel -> 400 "Invalid message reference".
    let other_channel =
        create_channel_rest(&env.app, &s.a.access, &s.community_id, "other-channel").await;
    let other_channel_id = other_channel["id"].as_str().unwrap().to_owned();
    let other_message = send_message_ok(
        &env.app,
        &s.a.access,
        &other_channel_id,
        "other channel message",
    )
    .await;
    let other_message_id = other_message["id"].as_str().unwrap().to_owned();
    let foreign_ref = post_auth(
        &env.app,
        &format!("/v1/channels/{}/read", s.general_id),
        json!({ "last_read_message_id": other_message_id }),
        &s.b.access,
    )
    .await;
    assert_eq!(foreign_ref.status, StatusCode::BAD_REQUEST);
    assert_eq!(foreign_ref.error_message(), "Invalid message reference");

    // Voice channel -> 400 "Channel is not a text channel".
    let voice = post_auth(
        &env.app,
        &format!("/v1/channels/{}/read", s.lounge_id),
        json!({ "last_read_message_id": newer.to_string() }),
        &s.b.access,
    )
    .await;
    assert_eq!(voice.status, StatusCode::BAD_REQUEST);
    assert_eq!(voice.error_message(), "Channel is not a text channel");

    // Non-member -> 404; unknown channel -> 404; malformed channel id -> 400.
    let outsider = post_auth(
        &env.app,
        &format!("/v1/channels/{}/read", s.general_id),
        json!({ "last_read_message_id": newer.to_string() }),
        &s.c.access,
    )
    .await;
    assert_eq!(outsider.status, StatusCode::NOT_FOUND);
    let unknown_channel = post_auth(
        &env.app,
        &format!("/v1/channels/{}/read", Uuid::now_v7()),
        json!({ "last_read_message_id": newer.to_string() }),
        &s.b.access,
    )
    .await;
    assert_eq!(unknown_channel.status, StatusCode::NOT_FOUND);
    let bad_channel = post_auth(
        &env.app,
        "/v1/channels/not-a-uuid/read",
        json!({ "last_read_message_id": newer.to_string() }),
        &s.b.access,
    )
    .await;
    assert_eq!(bad_channel.status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_channel.error_message(), "Invalid channel ID");

    // Malformed / missing body fields -> 400.
    let bad_body = post_auth(
        &env.app,
        &format!("/v1/channels/{}/read", s.general_id),
        json!({ "last_read_message_id": "not-a-uuid" }),
        &s.b.access,
    )
    .await;
    assert_eq!(bad_body.status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_body.error_code(), "BAD_REQUEST");
    let missing_body = post_auth(
        &env.app,
        &format!("/v1/channels/{}/read", s.general_id),
        json!({}),
        &s.b.access,
    )
    .await;
    assert_eq!(missing_body.status, StatusCode::BAD_REQUEST);

    // Ready snapshot now includes the caller's read_state row.
    let (_ws_b, ready_b) = connect_and_ready(&env, &s.b.access).await;
    let read_state = ready_b["read_state"].as_array().unwrap();
    assert_eq!(read_state.len(), 1);
    let row = &read_state[0];
    assert_eq!(
        sorted_keys(row),
        vec!["channel_id", "last_read_message_id", "updated_at"]
    );
    assert_eq!(row["channel_id"], s.general_id.as_str());
    assert_eq!(row["last_read_message_id"], newer.to_string());
    assert_eq!(row["updated_at"], updated_at_newer);
}

#[tokio::test]
async fn typing_is_validated_coalesced_and_excludes_sender_and_outsiders() {
    let env = start_env(|config| {
        config.typing_coalesce_window = Duration::from_millis(800);
    })
    .await;
    let s = setup_basic(&env).await;

    let (mut ws_a, _) = connect_and_ready(&env, &s.a.access).await;
    let (mut ws_b1, _) = connect_and_ready(&env, &s.b.access).await;
    let _ = expect_event(&mut ws_a, "presence.updated").await; // B online
    let (mut ws_b2, _) = connect_and_ready(&env, &s.b.access).await; // second B connection
    let (mut ws_c, _) = connect_and_ready(&env, &s.c.access).await; // outsider

    // Ignored typing commands: voice channel, unknown channel, bad payloads,
    // malformed JSON, unsupported version, and non-member.
    send_typing_frame(&mut ws_b1, json!({ "channel_id": s.lounge_id })).await;
    send_typing_frame(
        &mut ws_b1,
        json!({ "channel_id": Uuid::now_v7().to_string() }),
    )
    .await;
    send_typing_frame(&mut ws_b1, json!({})).await;
    send_typing_frame(&mut ws_b1, json!({ "channel_id": "not-a-uuid" })).await;
    ws_b1
        .send(WsMessage::text("not valid json {"))
        .await
        .expect("send malformed frame");
    ws_b1
        .send(WsMessage::text(
            json!({
                "v": 99,
                "type": "typing.start",
                "payload": { "channel_id": s.general_id }
            })
            .to_string(),
        ))
        .await
        .expect("send unsupported version");
    send_typing_frame(&mut ws_c, json!({ "channel_id": s.general_id })).await; // non-member

    expect_no_event(&mut ws_a, "typing.started", Duration::from_millis(180)).await;

    // Valid typing.start from B -> A receives typing.started; B's connections do not.
    send_typing_frame(&mut ws_b1, json!({ "channel_id": s.general_id })).await;
    let event = expect_event(&mut ws_a, "typing.started").await;
    assert_eq!(sorted_keys(&event), vec!["payload", "type", "v"]);
    assert_eq!(event["v"], 1);
    assert_eq!(event["type"], "typing.started");
    assert_eq!(
        sorted_keys(&event["payload"]),
        vec!["channel_id", "user_id"]
    );
    assert_eq!(
        event["payload"],
        json!({ "channel_id": s.general_id, "user_id": s.b.id })
    );

    // Second command inside the coalescing window is dropped.
    send_typing_frame(&mut ws_b1, json!({ "channel_id": s.general_id })).await;
    expect_no_event(&mut ws_a, "typing.started", Duration::from_millis(250)).await;

    // After the window, the next command (from B's other connection) is delivered.
    tokio::time::sleep(Duration::from_millis(650)).await;
    send_typing_frame(&mut ws_b2, json!({ "channel_id": s.general_id })).await;
    let event2 = expect_event(&mut ws_a, "typing.started").await;
    assert_eq!(
        event2["payload"],
        json!({ "channel_id": s.general_id, "user_id": s.b.id })
    );

    // Sender's own connections never receive typing.started, outsider neither.
    let (b1_typing, b2_typing) = tokio::join!(
        recv_matching(&mut ws_b1, Duration::from_millis(200), |event| {
            event["type"] == "typing.started"
        }),
        recv_matching(&mut ws_b2, Duration::from_millis(200), |event| {
            event["type"] == "typing.started"
        }),
    );
    assert!(
        b1_typing.is_none(),
        "sender's connection must not receive typing.started"
    );
    assert!(
        b2_typing.is_none(),
        "sender's connection must not receive typing.started"
    );
    expect_no_event(&mut ws_c, "typing.started", Duration::from_millis(150)).await;

    // A typing.start reaches both of B's connections and not A itself.
    send_typing_frame(&mut ws_a, json!({ "channel_id": s.general_id })).await;
    for ws in [&mut ws_b1, &mut ws_b2] {
        let event = expect_event(ws, "typing.started").await;
        assert_eq!(
            event["payload"],
            json!({ "channel_id": s.general_id, "user_id": s.a.id })
        );
    }
    expect_no_event(&mut ws_a, "typing.started", Duration::from_millis(150)).await;
}

#[tokio::test]
async fn message_send_rate_limit_returns_429_with_retry_after() {
    let env = start_env(|config| {
        config.rate_limits.message_send_per_user = RateLimitConfig::new(2, 60);
    })
    .await;
    let s = setup_basic(&env).await;

    for i in 0..2 {
        let response =
            send_message_rest(&env.app, &s.a.access, &s.general_id, &format!("rate {i}")).await;
        assert_eq!(response.status, StatusCode::CREATED);
    }
    let limited = send_message_rest(&env.app, &s.a.access, &s.general_id, "rate 3").await;
    assert_eq!(limited.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(limited.error_code(), "TOO_MANY_REQUESTS");
    let retry_after = limited.retry_after();
    assert!(
        (1..=60).contains(&retry_after),
        "unexpected Retry-After: {retry_after}"
    );

    // Another user has an independent per-user bucket.
    let other = send_message_rest(&env.app, &s.b.access, &s.general_id, "other user").await;
    assert_eq!(other.status, StatusCode::CREATED);
}

#[tokio::test]
async fn message_and_typing_fan_out_reaches_all_connections_not_outsiders() {
    let env = start_env(|_| {}).await;
    let s = setup_basic(&env).await;

    let (mut ws_a, _) = connect_and_ready(&env, &s.a.access).await;
    let (mut ws_b1, _) = connect_and_ready(&env, &s.b.access).await;
    let _ = expect_event(&mut ws_a, "presence.updated").await; // B online
    let (mut ws_b2, _) = connect_and_ready(&env, &s.b.access).await; // second B connection
    let (mut ws_d, _) = connect_and_ready(&env, &s.c.access).await; // outsider

    // message.created reaches A and both of B's connections with exact payload.
    let created = send_message_ok(&env.app, &s.a.access, &s.general_id, "fanout").await;
    let message_id = created["id"].as_str().unwrap().to_owned();
    for ws in [&mut ws_a, &mut ws_b1, &mut ws_b2] {
        let event = expect_message_event(ws, "message.created", &message_id).await;
        assert_eq!(event["payload"], json!({ "message": created }));
    }

    // message.updated reaches all connections.
    let edited = patch_auth(
        &env.app,
        &format!("/v1/messages/{message_id}"),
        json!({ "content": "fanout edited" }),
        &s.a.access,
    )
    .await;
    assert_eq!(edited.status, StatusCode::OK);
    let edited_message = edited.body["message"].clone();
    for ws in [&mut ws_a, &mut ws_b1, &mut ws_b2] {
        let event = expect_message_event(ws, "message.updated", &message_id).await;
        assert_eq!(event["payload"], json!({ "message": edited_message }));
    }

    // message.deleted reaches all connections.
    let deleted = delete_auth(&env.app, &format!("/v1/messages/{message_id}"), &s.a.access).await;
    assert_eq!(deleted.status, StatusCode::OK);
    let deleted_at = deleted.body["message"]["deleted_at"]
        .as_str()
        .unwrap()
        .to_owned();
    for ws in [&mut ws_a, &mut ws_b1, &mut ws_b2] {
        let event = expect_deleted_event(ws, &message_id).await;
        assert_eq!(
            event["payload"],
            json!({
                "id": message_id,
                "channel_id": s.general_id,
                "deleted_at": deleted_at,
            })
        );
    }

    // Typing from B reaches A but neither of B's own connections.
    send_typing_frame(&mut ws_b1, json!({ "channel_id": s.general_id })).await;
    let typing = expect_event(&mut ws_a, "typing.started").await;
    assert_eq!(
        typing["payload"],
        json!({ "channel_id": s.general_id, "user_id": s.b.id })
    );

    // Outsider C receives no events at all (no shared community with A/B).
    assert!(
        recv_json_within(&mut ws_d, Duration::from_millis(300))
            .await
            .is_none(),
        "outsider must not receive message/typing events"
    );
    let (b1_typing, b2_typing) = tokio::join!(
        recv_matching(&mut ws_b1, Duration::from_millis(150), |event| {
            event["type"] == "typing.started"
        }),
        recv_matching(&mut ws_b2, Duration::from_millis(100), |event| {
            event["type"] == "typing.started"
        }),
    );
    assert!(b1_typing.is_none());
    assert!(b2_typing.is_none());
}
