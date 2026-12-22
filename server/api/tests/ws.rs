//! WebSocket gateway, ticket, presence, and realtime broadcast integration
//! tests.
//!
//! Each test builds the real router on an ephemeral `127.0.0.1:0` listener
//! for WebSocket clients (tokio-tungstenite) and drives REST mutations
//! in-process via `tower::ServiceExt::oneshot` against a clone of the same
//! router/state, so both share the same in-process event bus, presence store,
//! and ticket store.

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
use tokio_tungstenite::tungstenite::{
    Error as WsError, Message as WsMessage, client::IntoClientRequest,
};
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
    // Effectively disable limits for functional tests; rate-limit tests lower
    // the specific rule they exercise.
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

struct WsEnv {
    app: Router,
    addr: SocketAddr,
    server_task: JoinHandle<()>,
}

impl Drop for WsEnv {
    fn drop(&mut self) {
        self.server_task.abort();
    }
}

impl WsEnv {
    fn ws_url(&self, ticket: &str) -> String {
        format!("ws://{}/v1/ws?ticket={ticket}", self.addr)
    }
}

async fn start_env(tweak: impl FnOnce(&mut Config)) -> WsEnv {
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
    WsEnv {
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
            "display_name": "Phase Three Tester",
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

async fn member_joined_at(app: &Router, token: &str, community_id: &str, user_id: &str) -> String {
    let response = get_with_auth(
        app,
        &format!("/v1/communities/{community_id}/members"),
        Some(token),
    )
    .await;
    assert_eq!(response.status, StatusCode::OK);
    response.body["members"]
        .as_array()
        .expect("members array")
        .iter()
        .find(|member| member["user"]["id"] == user_id)
        .unwrap_or_else(|| panic!("member {user_id} not found"))["joined_at"]
        .as_str()
        .expect("joined_at string")
        .to_owned()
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

fn assert_community_shape(community: &Value) {
    assert_eq!(
        sorted_keys(community),
        vec![
            "created_at",
            "description",
            "icon_url",
            "id",
            "invite_code",
            "name",
            "owner_id",
            "role"
        ]
    );
    assert!(
        DateTime::parse_from_rfc3339(community["created_at"].as_str().expect("created_at")).is_ok()
    );
}

fn assert_channel_shape(channel: &Value) {
    assert_eq!(
        sorted_keys(channel),
        vec![
            "community_id",
            "created_at",
            "id",
            "kind",
            "name",
            "position",
            "topic"
        ]
    );
    assert!(
        DateTime::parse_from_rfc3339(channel["created_at"].as_str().expect("created_at")).is_ok()
    );
}

fn uuid_list(value: &Value) -> Vec<String> {
    value
        .as_array()
        .expect("array of ids")
        .iter()
        .map(|item| item.as_str().expect("uuid string").to_owned())
        .collect()
}

async fn issue_ticket(env: &WsEnv, access: &str) -> (String, TestResponse) {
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
    let ticket = response.body["ticket"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    (ticket, response)
}

async fn ticket_ok(env: &WsEnv, access: &str) -> String {
    let (ticket, response) = issue_ticket(env, access).await;
    assert_eq!(
        response.status,
        StatusCode::OK,
        "ws-ticket failed: {}",
        String::from_utf8_lossy(&response.raw)
    );
    assert_eq!(sorted_keys(&response.body), vec!["expires_in", "ticket"]);
    assert_eq!(response.body["ticket"], ticket.as_str());
    assert_eq!(response.body["expires_in"], 60);
    assert_eq!(
        response
            .headers
            .get(header::CACHE_CONTROL)
            .and_then(|value| value.to_str().ok()),
        Some("no-store")
    );
    ticket
}

async fn connect_ticket(env: &WsEnv, ticket: &str) -> ClientWs {
    let url = env.ws_url(ticket);
    let (ws, _) = connect_async(url.as_str()).await.expect("ws connect");
    ws
}

async fn connect_with_origin(url: &str, origin: Option<&str>) -> Result<ClientWs, WsError> {
    let mut request = url.into_client_request().expect("client request");
    if let Some(origin) = origin {
        request
            .headers_mut()
            .insert("Origin", origin.parse().expect("origin header"));
    }
    connect_async(request).await.map(|(ws, _)| ws)
}

fn assert_ws_handshake_unauthorized(result: Result<ClientWs, WsError>) {
    match result {
        Err(WsError::Http(response)) => {
            assert_eq!(response.status().as_u16(), 401);
        }
        Err(other) => panic!("expected HTTP 401 handshake failure, got {other:?}"),
        Ok(_) => panic!("expected handshake to be rejected"),
    }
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

async fn expect_json(ws: &mut ClientWs) -> Value {
    recv_json_within(ws, Duration::from_secs(3))
        .await
        .expect("expected a WS message within 3s")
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

async fn expect_event(ws: &mut ClientWs, kind: &str) -> Value {
    recv_matching(ws, Duration::from_secs(3), |event| event["type"] == kind)
        .await
        .unwrap_or_else(|| panic!("expected WS event {kind:?} within 3s"))
}

async fn expect_no_event(ws: &mut ClientWs, kind: &str, wait: Duration) {
    if let Some(event) = recv_matching(ws, wait, |event| event["type"] == kind).await {
        panic!("unexpected WS event {kind:?}: {event}");
    }
}

async fn connect_and_ready(env: &WsEnv, access: &str) -> (ClientWs, Value) {
    let ticket = ticket_ok(env, access).await;
    let mut ws = connect_ticket(env, &ticket).await;
    let ready = expect_json(&mut ws).await;
    assert_eq!(sorted_keys(&ready), vec!["payload", "type", "v"]);
    assert_eq!(ready["v"], 1);
    assert_eq!(ready["type"], "ready");
    let payload = ready["payload"].clone();
    assert_eq!(
        sorted_keys(&payload),
        vec![
            "communities",
            "online_user_ids",
            "read_state",
            "user",
            "voice_states"
        ]
    );
    assert_public_user_shape(&payload["user"]);
    assert!(payload["read_state"].is_array());
    assert!(payload["voice_states"].is_array());
    (ws, payload)
}

/// Shared setup: A owns a community, B joins it, both connect and A drains
/// B's `presence.updated online` event. Returns the community, code, sockets.
async fn two_member_env(env: &WsEnv) -> (TestUser, TestUser, String, String, ClientWs, ClientWs) {
    let a = new_user(&env.app).await;
    let b = new_user(&env.app).await;
    let community = create_community_rest(&env.app, &a.access, "WS Club").await;
    let community_id = community["id"].as_str().unwrap().to_owned();
    let code = community["invite_code"].as_str().unwrap().to_owned();
    join_rest(&env.app, &b.access, &code).await;

    let (mut ws_a, _) = connect_and_ready(env, &a.access).await;
    let (ws_b, _) = connect_and_ready(env, &b.access).await;
    let online = expect_event(&mut ws_a, "presence.updated").await;
    assert_eq!(
        online["payload"],
        json!({ "user_id": b.id, "status": "online" })
    );
    (a, b, community_id, code, ws_a, ws_b)
}

#[tokio::test]
async fn ws_ticket_requires_auth_is_single_use_and_rejects_invalid_or_expired() {
    let env = start_env(|_| {}).await;
    let a = new_user(&env.app).await;

    // No Bearer token -> 401 envelope (with no-store inherited from /v1).
    let unauth = send_with(
        &env.app,
        build_request(Method::POST, "/v1/auth/ws-ticket", None, None, default_ip()),
    )
    .await;
    assert_eq!(unauth.status, StatusCode::UNAUTHORIZED);
    assert_eq!(unauth.error_code(), "UNAUTHORIZED");
    assert_eq!(
        unauth
            .headers
            .get(header::CACHE_CONTROL)
            .and_then(|value| value.to_str().ok()),
        Some("no-store")
    );

    // With Bearer -> 200 { ticket, expires_in: 60 }.
    let (ticket, response) = issue_ticket(&env, &a.access).await;
    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(sorted_keys(&response.body), vec!["expires_in", "ticket"]);
    assert_eq!(response.body["expires_in"], 60);
    assert_eq!(response.body["ticket"], ticket.as_str());
    assert_eq!(ticket.len(), 43);
    assert!(
        ticket
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
    );

    // Missing, blank, or unknown ticket on plain HTTP -> 401 envelope, no upgrade.
    for uri in [
        "/v1/ws",
        "/v1/ws?ticket=",
        "/v1/ws?ticket=%20%20",
        "/v1/ws?ticket=not-a-valid-ticket",
    ] {
        let response = get_with_auth(&env.app, uri, None).await;
        assert_eq!(response.status, StatusCode::UNAUTHORIZED, "uri {uri}");
        assert_eq!(response.error_code(), "UNAUTHORIZED", "uri {uri}");
        assert_eq!(
            response
                .headers
                .get(header::CACHE_CONTROL)
                .and_then(|value| value.to_str().ok()),
            Some("no-store"),
            "uri {uri}"
        );
    }

    // First use upgrades and receives ready.
    let mut ws = connect_ticket(&env, &ticket).await;
    let ready = expect_json(&mut ws).await;
    assert_eq!(ready["v"], 1);
    assert_eq!(ready["type"], "ready");
    assert_eq!(ready["payload"]["user"]["id"], a.id.as_str());
    drop(ws);

    // Reusing the ticket is refused with HTTP 401 (no upgrade).
    let reuse_url = env.ws_url(&ticket);
    assert_ws_handshake_unauthorized(connect_async(reuse_url.as_str()).await.map(|(ws, _)| ws));

    // Unknown ticket handshake is also refused with 401.
    let bogus_url = env.ws_url("bogus-ticket");
    assert_ws_handshake_unauthorized(connect_async(bogus_url.as_str()).await.map(|(ws, _)| ws));

    // Expired ticket (short TTL config) is refused with 401.
    let short_env = start_env(|config| {
        config.ws_ticket_ttl = Duration::from_secs(1);
    })
    .await;
    let a2 = new_user(&short_env.app).await;
    let (short_ticket, response) = issue_ticket(&short_env, &a2.access).await;
    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.body["expires_in"], 1);
    tokio::time::sleep(Duration::from_millis(1200)).await;
    let expired_url = short_env.ws_url(&short_ticket);
    assert_ws_handshake_unauthorized(connect_async(expired_url.as_str()).await.map(|(ws, _)| ws));
    let expired_plain = get_with_auth(
        &short_env.app,
        &format!("/v1/ws?ticket={short_ticket}"),
        None,
    )
    .await;
    assert_eq!(expired_plain.status, StatusCode::UNAUTHORIZED);
    assert_eq!(expired_plain.error_code(), "UNAUTHORIZED");
}

#[tokio::test]
async fn origin_validation_allows_allowlisted_or_absent_origin_and_refuses_others() {
    let env = start_env(|_| {}).await;
    let a = new_user(&env.app).await;

    // Disallowed origin refused; the rejected handshake does not burn the ticket.
    let ticket1 = ticket_ok(&env, &a.access).await;
    let url1 = env.ws_url(&ticket1);
    assert_ws_handshake_unauthorized(
        connect_with_origin(&url1, Some("https://evil.example.com")).await,
    );
    // Same ticket still works without an Origin header (native clients/tests).
    let mut ws_absent = connect_with_origin(&url1, None)
        .await
        .expect("absent origin should be accepted");
    let ready = expect_json(&mut ws_absent).await;
    assert_eq!(ready["type"], "ready");
    ws_absent.close(None).await.expect("close");

    // Allowed Vite dev origin is accepted.
    let ticket2 = ticket_ok(&env, &a.access).await;
    let mut ws_allowed = connect_with_origin(&env.ws_url(&ticket2), Some("http://localhost:1420"))
        .await
        .expect("allowlisted Vite origin should be accepted");
    let ready = expect_json(&mut ws_allowed).await;
    assert_eq!(ready["type"], "ready");
    ws_allowed.close(None).await.expect("close");

    // Plain HTTP request with a disallowed Origin yields the 401 envelope and
    // leaves the ticket unconsumed.
    let ticket3 = ticket_ok(&env, &a.access).await;
    let mut request = build_request(
        Method::GET,
        &format!("/v1/ws?ticket={ticket3}"),
        None,
        None,
        default_ip(),
    );
    request
        .headers_mut()
        .insert(header::ORIGIN, "https://evil.example.com".parse().unwrap());
    let response = send_with(&env.app, request).await;
    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    assert_eq!(response.error_code(), "UNAUTHORIZED");

    // Tauri origin is allowlisted too; ticket3 is still usable.
    let mut ws_tauri = connect_with_origin(&env.ws_url(&ticket3), Some("tauri://localhost"))
        .await
        .expect("allowlisted Tauri origin should be accepted");
    let ready = expect_json(&mut ws_tauri).await;
    assert_eq!(ready["type"], "ready");
}

#[tokio::test]
async fn ready_snapshot_contents_and_online_presence_event() {
    let env = start_env(|_| {}).await;
    let a = new_user(&env.app).await;
    let b = new_user(&env.app).await;
    let community = create_community_rest(&env.app, &a.access, "Ready Club").await;
    let community_id = community["id"].as_str().unwrap().to_owned();
    let code = community["invite_code"].as_str().unwrap().to_owned();
    join_rest(&env.app, &b.access, &code).await;

    // A connects first: owner view, invite code present, defaults ordered,
    // online_user_ids = [A].
    let (mut ws_a, ready_a) = connect_and_ready(&env, &a.access).await;
    assert_eq!(ready_a["user"]["id"], a.id.as_str());
    assert!(ready_a["read_state"].as_array().unwrap().is_empty());
    let online_a = uuid_list(&ready_a["online_user_ids"]);
    assert_eq!(online_a, vec![a.id.clone()]);

    let communities_a = ready_a["communities"].as_array().unwrap();
    assert_eq!(communities_a.len(), 1);
    assert_eq!(
        sorted_keys(&communities_a[0]),
        vec!["channels", "community"]
    );
    let community_a = &communities_a[0]["community"];
    assert_community_shape(community_a);
    assert_eq!(community_a["id"], community_id.as_str());
    assert_eq!(community_a["name"], "Ready Club");
    assert_eq!(community_a["role"], "owner");
    assert_eq!(community_a["invite_code"], code.as_str());
    assert_eq!(community_a["owner_id"], a.id.as_str());
    let channels_a = communities_a[0]["channels"].as_array().unwrap();
    assert_eq!(channels_a.len(), 2);
    for channel in channels_a {
        assert_channel_shape(channel);
        assert_eq!(channel["community_id"], community_id.as_str());
    }
    assert_eq!(channels_a[0]["name"], "general");
    assert_eq!(channels_a[0]["kind"], "text");
    assert_eq!(channels_a[0]["position"], 0);
    assert_eq!(channels_a[1]["name"], "lounge");
    assert_eq!(channels_a[1]["kind"], "voice");
    assert_eq!(channels_a[1]["position"], 0);

    // B connects: member view, invite_code null, online ids = [A, B].
    let (mut ws_b, ready_b) = connect_and_ready(&env, &b.access).await;
    assert_eq!(ready_b["user"]["id"], b.id.as_str());
    let mut online_b = uuid_list(&ready_b["online_user_ids"]);
    online_b.sort();
    let mut expected_online = vec![a.id.clone(), b.id.clone()];
    expected_online.sort();
    assert_eq!(online_b, expected_online);

    let communities_b = ready_b["communities"].as_array().unwrap();
    assert_eq!(communities_b.len(), 1);
    let community_b = &communities_b[0]["community"];
    assert_community_shape(community_b);
    assert_eq!(community_b["id"], community_id.as_str());
    assert_eq!(community_b["role"], "member");
    assert!(community_b["invite_code"].is_null());
    assert_eq!(community_b["owner_id"], a.id.as_str());
    let channels_b = communities_b[0]["channels"].as_array().unwrap();
    assert_eq!(channels_b.len(), 2);
    assert_eq!(channels_b[0]["name"], "general");
    assert_eq!(channels_b[1]["name"], "lounge");

    // A receives B's online presence event.
    let presence = expect_event(&mut ws_a, "presence.updated").await;
    assert_eq!(sorted_keys(&presence), vec!["payload", "type", "v"]);
    assert_eq!(presence["v"], 1);
    assert_eq!(
        presence["payload"],
        json!({ "user_id": b.id, "status": "online" })
    );
    assert_eq!(sorted_keys(&presence["payload"]), vec!["status", "user_id"]);
    ws_b.close(None).await.expect("close");
}

#[tokio::test]
async fn presence_grace_delays_offline_and_reconnect_within_grace_cancels_it() {
    // Short injectable grace window for the test.
    let env = start_env(|config| {
        config.presence_grace = Duration::from_millis(800);
    })
    .await;
    let (a, b, _community_id, _code, mut ws_a, mut ws_b) = two_member_env(&env).await;

    // Scenario 1: last connection drops -> no offline during grace, offline after.
    ws_b.close(None).await.expect("close B");
    drop(ws_b);
    expect_no_event(&mut ws_a, "presence.updated", Duration::from_millis(250)).await;
    let offline = expect_event(&mut ws_a, "presence.updated").await;
    assert_eq!(
        offline["payload"],
        json!({ "user_id": b.id, "status": "offline" })
    );

    // Scenario 2: reconnect inside the grace window cancels the offline event.
    let (mut ws_b2, ready_b2) = connect_and_ready(&env, &b.access).await;
    assert_eq!(ready_b2["user"]["id"], b.id.as_str());
    let online_again = expect_event(&mut ws_a, "presence.updated").await;
    assert_eq!(
        online_again["payload"],
        json!({ "user_id": b.id, "status": "online" })
    );

    ws_b2.close(None).await.expect("close B2");
    drop(ws_b2);
    tokio::time::sleep(Duration::from_millis(150)).await;
    // Reconnect before the 800ms grace window elapses.
    let (mut ws_b3, ready_b3) = connect_and_ready(&env, &b.access).await;
    assert_eq!(ready_b3["user"]["id"], b.id.as_str());
    // Wait past the original grace deadline: A must never see B go offline.
    expect_no_event(&mut ws_a, "presence.updated", Duration::from_millis(1000)).await;
    // The reconnected socket is alive and serving events.
    let created = create_channel_rest(&env.app, &a.access, &_community_id, "still-online").await;
    let event = expect_event(&mut ws_b3, "channel.created").await;
    assert_eq!(event["payload"]["channel"], created);
    let event_a = expect_event(&mut ws_a, "channel.created").await;
    assert_eq!(event_a["payload"]["channel"], created);
}

#[tokio::test]
async fn users_without_shared_community_are_isolated_from_presence_and_events() {
    let env = start_env(|_| {}).await;
    let a = new_user(&env.app).await;
    let b = new_user(&env.app).await;
    let c = new_user(&env.app).await;
    let community = create_community_rest(&env.app, &a.access, "Visible Club").await;
    let community_id = community["id"].as_str().unwrap().to_owned();
    let code = community["invite_code"].as_str().unwrap().to_owned();
    join_rest(&env.app, &b.access, &code).await;

    // A connects: online list is only A.
    let (mut ws_a, ready_a) = connect_and_ready(&env, &a.access).await;
    assert_eq!(uuid_list(&ready_a["online_user_ids"]), vec![a.id.clone()]);

    // C has no community: ready has no communities, online ids only C.
    let (mut ws_c, ready_c) = connect_and_ready(&env, &c.access).await;
    assert!(ready_c["communities"].as_array().unwrap().is_empty());
    assert_eq!(uuid_list(&ready_c["online_user_ids"]), vec![c.id.clone()]);

    // B connects: A gets B online; C gets nothing and is not in B's online ids.
    let (mut ws_b, ready_b) = connect_and_ready(&env, &b.access).await;
    let mut online_b = uuid_list(&ready_b["online_user_ids"]);
    online_b.sort();
    let mut expected = vec![a.id.clone(), b.id.clone()];
    expected.sort();
    assert_eq!(online_b, expected);
    assert!(!online_b.contains(&c.id));

    let online_event = expect_event(&mut ws_a, "presence.updated").await;
    assert_eq!(
        online_event["payload"],
        json!({ "user_id": b.id, "status": "online" })
    );
    expect_no_event(&mut ws_c, "presence.updated", Duration::from_millis(300)).await;

    // Channel creation reaches A/B, never C.
    let created = create_channel_rest(&env.app, &a.access, &community_id, "members-only").await;
    let event_b = expect_event(&mut ws_b, "channel.created").await;
    assert_eq!(event_b["payload"]["channel"], created);
    let event_a = expect_event(&mut ws_a, "channel.created").await;
    assert_eq!(event_a["payload"]["channel"], created);
    expect_no_event(&mut ws_c, "channel.created", Duration::from_millis(300)).await;

    // B disconnecting (after grace) only reaches A, never C.
    ws_b.close(None).await.expect("close B");
    drop(ws_b);
    // Default grace is 30s; just verify C remains silent for a bounded window.
    expect_no_event(&mut ws_c, "presence.updated", Duration::from_millis(300)).await;
}

#[tokio::test]
async fn rest_mutations_broadcast_realtime_events_to_members() {
    let env = start_env(|_| {}).await;
    let a = new_user(&env.app).await;
    let b = new_user(&env.app).await;
    let c = new_user(&env.app).await;
    let community = create_community_rest(&env.app, &a.access, "Live Club").await;
    let community_id = community["id"].as_str().unwrap().to_owned();
    let code = community["invite_code"].as_str().unwrap().to_owned();
    join_rest(&env.app, &b.access, &code).await;

    let (mut ws_a, _) = connect_and_ready(&env, &a.access).await;
    let (mut ws_b, _) = connect_and_ready(&env, &b.access).await;
    let online = expect_event(&mut ws_a, "presence.updated").await;
    assert_eq!(
        online["payload"],
        json!({ "user_id": b.id, "status": "online" })
    );

    // B's second connection (same user) is a presence refcount bump only.
    let (mut ws_b2, _) = connect_and_ready(&env, &b.access).await;

    // Channel created -> all members (including both of B's connections).
    let created = create_channel_rest(&env.app, &a.access, &community_id, "live-room").await;
    let channel_id = created["id"].as_str().unwrap().to_owned();
    for ws in [&mut ws_a, &mut ws_b, &mut ws_b2] {
        let event = expect_event(ws, "channel.created").await;
        assert_eq!(sorted_keys(&event), vec!["payload", "type", "v"]);
        assert_eq!(event["payload"], json!({ "channel": created }));
    }

    // Channel updated.
    let patched = patch_auth(
        &env.app,
        &format!("/v1/channels/{channel_id}"),
        json!({ "name": "live-room-2", "topic": "updated topic" }),
        &a.access,
    )
    .await;
    assert_eq!(patched.status, StatusCode::OK);
    let updated_channel = patched.body["channel"].clone();
    for ws in [&mut ws_a, &mut ws_b, &mut ws_b2] {
        let event = expect_event(ws, "channel.updated").await;
        assert_eq!(event["payload"], json!({ "channel": updated_channel }));
    }

    // Channel deleted.
    let deleted = delete_auth(&env.app, &format!("/v1/channels/{channel_id}"), &a.access).await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT);
    for ws in [&mut ws_a, &mut ws_b, &mut ws_b2] {
        let event = expect_event(ws, "channel.deleted").await;
        assert_eq!(
            event["payload"],
            json!({ "id": channel_id, "community_id": community_id })
        );
    }
    let channels_after = get_with_auth(
        &env.app,
        &format!("/v1/communities/{community_id}/channels"),
        Some(&a.access),
    )
    .await;
    assert!(
        channels_after.body["channels"]
            .as_array()
            .unwrap()
            .iter()
            .all(|channel| channel["id"] != channel_id.as_str())
    );

    // Promote B -> community.member.updated.
    let promoted = patch_auth(
        &env.app,
        &format!("/v1/communities/{community_id}/members/{}", b.id),
        json!({ "role": "admin" }),
        &a.access,
    )
    .await;
    assert_eq!(promoted.status, StatusCode::OK);
    for ws in [&mut ws_a, &mut ws_b, &mut ws_b2] {
        let event = expect_event(ws, "community.member.updated").await;
        assert_eq!(
            event["payload"],
            json!({ "community_id": community_id, "user_id": b.id, "role": "admin" })
        );
    }

    // C joins via REST -> community.member.joined with the membership joined_at.
    let c_joined = join_rest(&env.app, &c.access, &code).await;
    assert_eq!(c_joined["role"], "member");
    assert!(c_joined["invite_code"].is_null());
    let c_joined_at = member_joined_at(&env.app, &a.access, &community_id, &c.id).await;
    for ws in [&mut ws_a, &mut ws_b, &mut ws_b2] {
        let event = expect_event(ws, "community.member.joined").await;
        assert_eq!(
            sorted_keys(&event["payload"]),
            vec!["community_id", "joined_at", "role", "user_id"]
        );
        assert_eq!(
            event["payload"],
            json!({
                "community_id": community_id,
                "user_id": c.id,
                "role": "member",
                "joined_at": c_joined_at,
            })
        );
    }

    // C connects and receives its ready snapshot; drain C's online presence
    // events from A/B/B2 before continuing.
    let (mut ws_c, ready_c) = connect_and_ready(&env, &c.access).await;
    assert_eq!(ready_c["user"]["id"], c.id.as_str());
    let communities_c = ready_c["communities"].as_array().unwrap();
    assert_eq!(communities_c.len(), 1);
    assert_eq!(communities_c[0]["community"]["role"], "member");
    assert!(communities_c[0]["community"]["invite_code"].is_null());
    for ws in [&mut ws_a, &mut ws_b, &mut ws_b2] {
        let event = expect_event(ws, "presence.updated").await;
        assert_eq!(
            event["payload"],
            json!({ "user_id": c.id, "status": "online" })
        );
    }

    // B leaves -> community.member.removed reaches remaining members (A, C)
    // and the removed user's connections (B both sockets).
    let leave = delete_auth(
        &env.app,
        &format!("/v1/communities/{community_id}/members/{}", b.id),
        &b.access,
    )
    .await;
    assert_eq!(leave.status, StatusCode::NO_CONTENT);
    for ws in [&mut ws_a, &mut ws_b, &mut ws_b2, &mut ws_c] {
        let event = expect_event(ws, "community.member.removed").await;
        assert_eq!(
            event["payload"],
            json!({ "community_id": community_id, "user_id": b.id })
        );
    }

    // PATCH community -> community.updated to current members (A, C), not B.
    let patched_community = patch_auth(
        &env.app,
        &format!("/v1/communities/{community_id}"),
        json!({ "name": "Live Club Renamed" }),
        &a.access,
    )
    .await;
    assert_eq!(patched_community.status, StatusCode::OK);
    for ws in [&mut ws_a, &mut ws_c] {
        let event = expect_event(ws, "community.updated").await;
        assert_eq!(event["payload"], json!({ "community_id": community_id }));
    }
    expect_no_event(&mut ws_b, "community.updated", Duration::from_millis(300)).await;
    expect_no_event(&mut ws_b2, "community.updated", Duration::from_millis(100)).await;

    // DELETE community -> community.deleted, then REST returns 404.
    let delete_response = delete_auth(
        &env.app,
        &format!("/v1/communities/{community_id}"),
        &a.access,
    )
    .await;
    assert_eq!(delete_response.status, StatusCode::NO_CONTENT);
    for ws in [&mut ws_a, &mut ws_c] {
        let event = expect_event(ws, "community.deleted").await;
        assert_eq!(event["payload"], json!({ "community_id": community_id }));
    }
    let after_delete = get_with_auth(
        &env.app,
        &format!("/v1/communities/{community_id}"),
        Some(&a.access),
    )
    .await;
    assert_eq!(after_delete.status, StatusCode::NOT_FOUND);
    assert_eq!(after_delete.error_code(), "NOT_FOUND");
    expect_no_event(&mut ws_b, "community.deleted", Duration::from_millis(200)).await;
}

#[tokio::test]
async fn ownership_transfer_emits_member_updated_for_old_and_new_owner() {
    let env = start_env(|_| {}).await;
    let (a, b, community_id, _code, mut ws_a, mut ws_b) = two_member_env(&env).await;

    let transfer = patch_auth(
        &env.app,
        &format!("/v1/communities/{community_id}/members/{}", b.id),
        json!({ "role": "owner" }),
        &a.access,
    )
    .await;
    assert_eq!(transfer.status, StatusCode::OK);
    assert_eq!(transfer.body["member"]["role"], "owner");

    let expected_old_owner = json!({
        "community_id": community_id,
        "user_id": a.id,
        "role": "admin",
    });
    let expected_new_owner = json!({
        "community_id": community_id,
        "user_id": b.id,
        "role": "owner",
    });
    for ws in [&mut ws_a, &mut ws_b] {
        let mut received = Vec::new();
        for _ in 0..2 {
            let event = expect_event(ws, "community.member.updated").await;
            received.push(event["payload"].clone());
        }
        assert!(
            received.contains(&expected_old_owner),
            "received: {received:?}"
        );
        assert!(
            received.contains(&expected_new_owner),
            "received: {received:?}"
        );
    }
}

#[tokio::test]
async fn community_creation_emits_member_joined_to_creator() {
    let env = start_env(|_| {}).await;
    let a = new_user(&env.app).await;
    let (mut ws_a, ready) = connect_and_ready(&env, &a.access).await;
    assert!(ready["communities"].as_array().unwrap().is_empty());

    let community = create_community_rest(&env.app, &a.access, "Fresh Club").await;
    let community_id = community["id"].as_str().unwrap().to_owned();
    let joined_at = member_joined_at(&env.app, &a.access, &community_id, &a.id).await;

    let event = expect_event(&mut ws_a, "community.member.joined").await;
    assert_eq!(
        event["payload"],
        json!({
            "community_id": community_id,
            "user_id": a.id,
            "role": "owner",
            "joined_at": joined_at,
        })
    );
}

#[tokio::test]
async fn multi_connection_user_receives_all_events_and_stays_online_until_last_closes() {
    let env = start_env(|config| {
        config.presence_grace = Duration::from_millis(300);
    })
    .await;
    let a = new_user(&env.app).await;
    let b = new_user(&env.app).await;
    let community = create_community_rest(&env.app, &a.access, "Multi Club").await;
    let community_id = community["id"].as_str().unwrap().to_owned();
    let code = community["invite_code"].as_str().unwrap().to_owned();
    join_rest(&env.app, &b.access, &code).await;

    let (mut ws_a, _) = connect_and_ready(&env, &a.access).await;
    let (mut ws_b1, _) = connect_and_ready(&env, &b.access).await;
    let online = expect_event(&mut ws_a, "presence.updated").await;
    assert_eq!(
        online["payload"],
        json!({ "user_id": b.id, "status": "online" })
    );

    // Second B connection: no additional online transition.
    let (mut ws_b2, _) = connect_and_ready(&env, &b.access).await;

    let first_channel = create_channel_rest(&env.app, &a.access, &community_id, "multi-one").await;
    for ws in [&mut ws_b1, &mut ws_b2] {
        let event = expect_event(ws, "channel.created").await;
        assert_eq!(event["payload"]["channel"], first_channel);
    }
    let event_a = expect_event(&mut ws_a, "channel.created").await;
    assert_eq!(event_a["payload"]["channel"], first_channel);

    // Close the first connection: B still has a live connection, so no
    // offline event even after the grace window passes.
    ws_b1.close(None).await.expect("close B1");
    drop(ws_b1);
    expect_no_event(&mut ws_a, "presence.updated", Duration::from_millis(500)).await;

    // The remaining connection still receives events.
    let second_channel = create_channel_rest(&env.app, &a.access, &community_id, "multi-two").await;
    let event_b2 = expect_event(&mut ws_b2, "channel.created").await;
    assert_eq!(event_b2["payload"]["channel"], second_channel);
    let event_a2 = expect_event(&mut ws_a, "channel.created").await;
    assert_eq!(event_a2["payload"]["channel"], second_channel);

    // Closing the last connection triggers offline after the grace window.
    ws_b2.close(None).await.expect("close B2");
    drop(ws_b2);
    let offline = expect_event(&mut ws_a, "presence.updated").await;
    assert_eq!(
        offline["payload"],
        json!({ "user_id": b.id, "status": "offline" })
    );
}

#[tokio::test]
async fn tolerant_client_input_is_ignored_and_connection_stays_usable() {
    let env = start_env(|_| {}).await;
    let (a, _b, community_id, _code, mut ws_a, mut ws_b) = two_member_env(&env).await;

    for frame in [
        // Unknown client command type.
        r#"{"v":1,"type":"typing.start","payload":{"channel_id":"abc"}}"#,
        // Malformed JSON.
        r#"not valid json {"#,
        // Unsupported envelope version.
        r#"{"v":99,"type":"presence.updated","payload":{}}"#,
        // Unknown type with extra fields.
        r#"{"v":1,"type":"future.command","payload":{"anything":true},"extra":"ignored"}"#,
        // Non-object JSON.
        r#"[]"#,
        // Missing payload.
        r#"{"v":1,"type":"missing.payload"}"#,
    ] {
        ws_b.send(WsMessage::text(frame)).await.expect("send frame");
    }

    // The server ignored everything above without closing: a REST mutation
    // still reaches B on the same socket.
    let created = create_channel_rest(&env.app, &a.access, &community_id, "after-garbage").await;
    let event_b = expect_event(&mut ws_b, "channel.created").await;
    assert_eq!(event_b["payload"]["channel"], created);
    let event_a = expect_event(&mut ws_a, "channel.created").await;
    assert_eq!(event_a["payload"]["channel"], created);
}

#[tokio::test]
async fn ws_ticket_rate_limit_per_user_returns_429_with_retry_after() {
    let env = start_env(|config| {
        config.rate_limits.ws_ticket_per_user = RateLimitConfig::new(2, 300);
    })
    .await;
    let a = new_user(&env.app).await;

    for _ in 0..2 {
        let (_, response) = issue_ticket(&env, &a.access).await;
        assert_eq!(response.status, StatusCode::OK);
    }
    let (_, limited) = issue_ticket(&env, &a.access).await;
    assert_eq!(limited.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(limited.error_code(), "TOO_MANY_REQUESTS");
    let retry_after = limited.retry_after();
    assert!(
        (1..=300).contains(&retry_after),
        "unexpected Retry-After: {retry_after}"
    );

    // Another user has an independent bucket.
    let other = new_user(&env.app).await;
    let (_, response) = issue_ticket(&env, &other.access).await;
    assert_eq!(response.status, StatusCode::OK);
}
