//! Phase 6 voice integration tests: LiveKit join tokens, participants,
//! webhook-driven state, realtime events, ready snapshots, and channel-delete
//! cleanup with a mock media admin.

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
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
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
use vimto_voice::{MediaAdmin, MediaFuture, VoiceStateStore};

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

struct VoiceEnv {
    app: Router,
    addr: SocketAddr,
    server_task: JoinHandle<()>,
    media_admin: Arc<MockMediaAdmin>,
    voice_state: Arc<dyn VoiceStateStore>,
}

impl Drop for VoiceEnv {
    fn drop(&mut self) {
        self.server_task.abort();
    }
}

impl VoiceEnv {
    fn ws_url(&self, ticket: &str) -> String {
        format!("ws://{}/v1/ws?ticket={ticket}", self.addr)
    }
}

async fn start_env(tweak: impl FnOnce(&mut Config)) -> VoiceEnv {
    let pool = pool().await;
    let config = test_config(tweak);
    let media_admin = Arc::new(MockMediaAdmin::default());
    let mut state = AppState::new(pool, &config);
    let admin: Arc<dyn MediaAdmin> = media_admin.clone();
    state.media_admin = admin;
    let voice_state = Arc::clone(&state.voice_state);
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
    VoiceEnv {
        app,
        addr,
        server_task,
        media_admin,
        voice_state,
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

async fn post_auth(app: &Router, uri: &str, body: Option<Value>, token: &str) -> TestResponse {
    send_with(app, build_request(Method::POST, uri, body, Some(token))).await
}

async fn get_with_auth(app: &Router, uri: &str, token: Option<&str>) -> TestResponse {
    send_with(app, build_request(Method::GET, uri, None, token)).await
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
    new_user_with_name(app, "Voice Tester").await
}

async fn create_community_rest(app: &Router, token: &str, name: &str) -> Value {
    let response = post_auth(app, "/v1/communities", Some(json!({ "name": name })), token).await;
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
        Some(json!({ "invite_code": code })),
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

async fn create_channel_rest(
    app: &Router,
    token: &str,
    community_id: &str,
    name: &str,
    kind: &str,
) -> String {
    let response = post_auth(
        app,
        &format!("/v1/communities/{community_id}/channels"),
        Some(json!({ "name": name, "kind": kind })),
        token,
    )
    .await;
    assert_eq!(
        response.status,
        StatusCode::CREATED,
        "create channel failed: {}",
        String::from_utf8_lossy(&response.raw)
    );
    response.body["channel"]["id"]
        .as_str()
        .expect("channel id")
        .to_owned()
}

async fn join_voice(app: &Router, token: Option<&str>, channel_id: &str) -> TestResponse {
    send_with(
        app,
        build_request(
            Method::POST,
            &format!("/v1/channels/{channel_id}/voice/join"),
            None,
            token,
        ),
    )
    .await
}

async fn participants_rest(app: &Router, token: Option<&str>, channel_id: &str) -> TestResponse {
    get_with_auth(
        app,
        &format!("/v1/channels/{channel_id}/voice/participants"),
        token,
    )
    .await
}

fn sign_webhook_with(alg: Algorithm, secret: &str, claims: &Value) -> String {
    encode(
        &Header::new(alg),
        claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .expect("sign webhook token")
}

fn valid_webhook_token() -> String {
    sign_webhook_with(
        Algorithm::HS256,
        TEST_LIVEKIT_API_SECRET,
        &json!({
            "iss": TEST_LIVEKIT_API_KEY,
            "exp": Utc::now().timestamp() + 60,
            "sha256": "ignored-by-contract",
        }),
    )
}

async fn post_webhook_raw(
    app: &Router,
    authorization: Option<&str>,
    payload: &Value,
) -> TestResponse {
    let mut builder = Request::builder()
        .method(Method::POST)
        .uri("/internal/livekit/webhook")
        .header(header::CONTENT_TYPE, "application/webhook+json");
    if let Some(value) = authorization {
        builder = builder.header(header::AUTHORIZATION, value);
    }
    let request = builder
        .body(Body::from(
            serde_json::to_vec(payload).expect("webhook payload serializes"),
        ))
        .expect("request builds");
    send_with(app, request).await
}

async fn post_webhook(app: &Router, payload: &Value) -> TestResponse {
    let token = valid_webhook_token();
    post_webhook_raw(app, Some(&format!("Bearer {token}")), payload).await
}

fn joined_payload(channel_id: &str, identity: &str, name: &str, joined_at: &str) -> Value {
    json!({
        "event": "participant_joined",
        "id": format!("EV_{}", Uuid::new_v4()),
        "createdAt": Utc::now().timestamp(),
        "room": { "sid": "RM_test", "name": format!("ch:{channel_id}") },
        "participant": {
            "sid": format!("PA_{}", Uuid::new_v4()),
            "identity": identity,
            "name": name,
            "joinedAt": joined_at,
        }
    })
}

fn left_payload(channel_id: &str, identity: &str) -> Value {
    json!({
        "event": "participant_left",
        "id": format!("EV_{}", Uuid::new_v4()),
        "createdAt": Utc::now().timestamp(),
        "room": { "sid": "RM_test", "name": format!("ch:{channel_id}") },
        "participant": { "sid": "PA_test", "identity": identity }
    })
}

fn room_finished_payload(channel_id: &str) -> Value {
    json!({
        "event": "room_finished",
        "id": format!("EV_{}", Uuid::new_v4()),
        "createdAt": Utc::now().timestamp(),
        "room": { "sid": "RM_test", "name": format!("ch:{channel_id}") }
    })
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

fn decode_voice_token(token: &str) -> DecodedTokenClaims {
    let header = jsonwebtoken::decode_header(token).expect("token header");
    assert_eq!(header.alg, Algorithm::HS256);
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = false;
    decode::<DecodedTokenClaims>(
        token,
        &DecodingKey::from_secret(TEST_LIVEKIT_API_SECRET.as_bytes()),
        &validation,
    )
    .expect("join token verifies with LIVEKIT_API_SECRET")
    .claims
}

async fn issue_ticket(env: &VoiceEnv, access: &str) -> String {
    let response = post_auth(&env.app, "/v1/auth/ws-ticket", None, access).await;
    assert_eq!(
        response.status,
        StatusCode::OK,
        "ws-ticket failed: {}",
        String::from_utf8_lossy(&response.raw)
    );
    response.body["ticket"].as_str().expect("ticket").to_owned()
}

async fn connect_and_ready(env: &VoiceEnv, access: &str) -> (ClientWs, Value) {
    let ticket = issue_ticket(env, access).await;
    let url = env.ws_url(&ticket);
    let (mut ws, _) = connect_async(url.as_str()).await.expect("ws connect");
    let ready = recv_json_within(&mut ws, Duration::from_secs(3))
        .await
        .expect("ready frame");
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
    assert!(payload["voice_states"].is_array());
    (ws, payload)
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

fn assert_participant_shape(participant: &Value) {
    assert_eq!(
        sorted_keys(participant),
        vec!["identity", "joined_at", "name", "user_id"]
    );
}

fn assert_voice_event(event: &Value, channel_id: &str) -> Vec<Value> {
    assert_eq!(sorted_keys(event), vec!["payload", "type", "v"]);
    assert_eq!(event["v"], 1);
    assert_eq!(event["type"], "voice.state.updated");
    assert_eq!(
        sorted_keys(&event["payload"]),
        vec!["channel_id", "participants"]
    );
    assert_eq!(event["payload"]["channel_id"], channel_id);
    let participants = event["payload"]["participants"]
        .as_array()
        .expect("participants array")
        .clone();
    for participant in &participants {
        assert_participant_shape(participant);
    }
    participants
}

async fn setup_community(app: &Router) -> (TestUser, String, String, String, String) {
    let owner = new_user(app).await;
    let community = create_community_rest(app, &owner.access, "Voice Club").await;
    let community_id = community["id"].as_str().expect("community id").to_owned();
    let invite_code = community["invite_code"]
        .as_str()
        .expect("invite code")
        .to_owned();
    let voice_id =
        create_channel_rest(app, &owner.access, &community_id, "voice-main", "voice").await;
    let text_id = create_channel_rest(app, &owner.access, &community_id, "text-main", "text").await;
    (owner, community_id, voice_id, text_id, invite_code)
}

// ---------------------------------------------------------------------------
// Join tokens, authorization, rate limiting
// ---------------------------------------------------------------------------

#[tokio::test]
async fn join_authorization_and_validation() {
    let env = start_env(|_| {}).await;
    let (owner, _community_id, voice_id, text_id, invite_code) = setup_community(&env.app).await;
    let outsider = new_user(&env.app).await;
    let member = new_user(&env.app).await;
    join_rest(&env.app, &member.access, &invite_code).await;

    // Missing Bearer -> 401 envelope.
    let missing = join_voice(&env.app, None, &voice_id).await;
    assert_eq!(missing.status, StatusCode::UNAUTHORIZED);
    assert_eq!(missing.error_code(), "UNAUTHORIZED");

    // Malformed channel UUID -> 400.
    let malformed = join_voice(&env.app, Some(&owner.access), "not-a-uuid").await;
    assert_eq!(malformed.status, StatusCode::BAD_REQUEST);
    assert_eq!(malformed.error_code(), "BAD_REQUEST");

    // Unknown channel -> 404.
    let unknown = join_voice(&env.app, Some(&owner.access), &Uuid::now_v7().to_string()).await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
    assert_eq!(unknown.error_code(), "NOT_FOUND");

    // Non-member gets 404 hiding existence.
    let non_member = join_voice(&env.app, Some(&outsider.access), &voice_id).await;
    assert_eq!(non_member.status, StatusCode::NOT_FOUND);
    assert_eq!(non_member.error_code(), "NOT_FOUND");

    // Text channel -> 400 with exact message.
    let text = join_voice(&env.app, Some(&owner.access), &text_id).await;
    assert_eq!(text.status, StatusCode::BAD_REQUEST);
    assert_eq!(text.error_code(), "BAD_REQUEST");
    assert_eq!(text.error_message(), "Channel is not a voice channel");

    // Member can join; participant list endpoint enforces the same authz.
    let ok = join_voice(&env.app, Some(&member.access), &voice_id).await;
    assert_eq!(ok.status, StatusCode::OK);
    assert!(
        env.media_admin.calls().is_empty(),
        "join must not call LiveKit"
    );

    let plist_missing = participants_rest(&env.app, None, &voice_id).await;
    assert_eq!(plist_missing.status, StatusCode::UNAUTHORIZED);
    let plist_malformed = participants_rest(&env.app, Some(&owner.access), "not-a-uuid").await;
    assert_eq!(plist_malformed.status, StatusCode::BAD_REQUEST);
    let plist_unknown =
        participants_rest(&env.app, Some(&owner.access), &Uuid::now_v7().to_string()).await;
    assert_eq!(plist_unknown.status, StatusCode::NOT_FOUND);
    let plist_non_member = participants_rest(&env.app, Some(&outsider.access), &voice_id).await;
    assert_eq!(plist_non_member.status, StatusCode::NOT_FOUND);
    let plist_text = participants_rest(&env.app, Some(&owner.access), &text_id).await;
    assert_eq!(plist_text.status, StatusCode::BAD_REQUEST);
    assert_eq!(plist_text.error_message(), "Channel is not a voice channel");

    let plist_ok = participants_rest(&env.app, Some(&member.access), &voice_id).await;
    assert_eq!(plist_ok.status, StatusCode::OK);
    assert_eq!(sorted_keys(&plist_ok.body), vec!["participants"]);
    assert_eq!(plist_ok.body["participants"], json!([]));
    assert_eq!(
        plist_ok
            .headers
            .get(header::CACHE_CONTROL)
            .and_then(|value| value.to_str().ok()),
        Some("no-store")
    );
}

#[tokio::test]
async fn join_response_token_claims_grants_expiry_and_freshness() {
    let env = start_env(|_| {}).await;
    let (owner, _community_id, voice_id, _text_id, _invite_code) = setup_community(&env.app).await;
    let before = Utc::now().timestamp();
    let first = join_voice(&env.app, Some(&owner.access), &voice_id).await;
    let after = Utc::now().timestamp();
    assert_eq!(first.status, StatusCode::OK);
    assert_eq!(
        sorted_keys(&first.body),
        vec!["expires_at", "expires_in", "room_name", "token", "url"]
    );
    assert_eq!(first.body["url"], TEST_LIVEKIT_URL);
    assert_eq!(first.body["room_name"], format!("ch:{voice_id}"));
    assert_eq!(first.body["expires_in"], 600);
    assert_eq!(
        first
            .headers
            .get(header::CACHE_CONTROL)
            .and_then(|value| value.to_str().ok()),
        Some("no-store")
    );
    assert!(
        !format!("{:?}", first.body).is_empty(),
        "body should be valid JSON"
    );

    let token = first.body["token"].as_str().expect("token").to_owned();
    let claims = decode_voice_token(&token);
    assert_eq!(claims.iss, TEST_LIVEKIT_API_KEY);
    assert_eq!(claims.sub, owner.id);
    assert_eq!(claims.name, owner.display_name);
    assert_eq!(claims.nbf, claims.iat);
    assert_eq!(claims.exp - claims.nbf, 600);
    assert!(
        claims.nbf >= before && claims.nbf <= after,
        "nbf should be issued at request time"
    );
    assert!(!claims.jti.is_empty());
    let metadata: Value =
        serde_json::from_str(claims.metadata.as_deref().expect("metadata present"))
            .expect("metadata json");
    assert_eq!(metadata, json!({ "user_id": owner.id }));
    assert!(claims.video.room_join);
    assert_eq!(claims.video.room, format!("ch:{voice_id}"));
    assert!(claims.video.can_publish);
    assert!(claims.video.can_subscribe);
    assert!(claims.video.can_publish_data);
    assert_eq!(
        claims.video.can_publish_sources,
        vec!["microphone", "screen_share"]
    );
    assert!(
        claims
            .video
            .can_publish_sources
            .iter()
            .any(|s| s == "screen_share")
    );
    assert!(
        !claims
            .video
            .can_publish_sources
            .iter()
            .any(|s| s == "camera")
    );

    let expires_at = DateTime::parse_from_rfc3339(
        first.body["expires_at"]
            .as_str()
            .expect("expires_at string"),
    )
    .expect("expires_at RFC3339")
    .with_timezone(&Utc);
    assert_eq!(expires_at.timestamp(), claims.exp);

    // Raw wire JSON grant names: microphone + screen share, no camera/admin.
    let wire: Value = {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.validate_exp = false;
        let raw = decode::<Value>(
            &token,
            &DecodingKey::from_secret(TEST_LIVEKIT_API_SECRET.as_bytes()),
            &validation,
        )
        .expect("raw token decode");
        raw.claims
    };
    assert_eq!(wire["video"]["roomJoin"], true);
    assert_eq!(wire["video"]["canPublish"], true);
    assert_eq!(wire["video"]["canSubscribe"], true);
    assert_eq!(wire["video"]["canPublishData"], true);
    assert_eq!(
        wire["video"]["canPublishSources"],
        json!(["microphone", "screen_share"])
    );
    assert!(
        wire["video"]["canPublishSources"]
            .as_array()
            .unwrap()
            .iter()
            .any(|source| source == "screen_share")
    );
    assert!(
        !wire["video"]["canPublishSources"]
            .as_array()
            .unwrap()
            .iter()
            .any(|source| source == "camera")
    );
    assert!(wire["video"].get("roomAdmin").is_none());
    assert!(wire["video"].get("roomRecord").is_none());
    assert!(wire["video"].get("roomCreate").is_none());

    // Repeated joins mint distinct fresh tokens with distinct jti.
    let second = join_voice(&env.app, Some(&owner.access), &voice_id).await;
    assert_eq!(second.status, StatusCode::OK);
    let token2 = second.body["token"].as_str().expect("token2").to_owned();
    assert_ne!(token, token2);
    let claims2 = decode_voice_token(&token2);
    assert_ne!(claims.jti, claims2.jti);
    assert_eq!(claims2.sub, owner.id);
    assert_eq!(claims2.video.room, format!("ch:{voice_id}"));
    assert!(
        env.media_admin.calls().is_empty(),
        "join must not call LiveKit"
    );
}

#[tokio::test]
async fn join_rate_limit_returns_429_with_retry_after() {
    let env = start_env(|config| {
        config.rate_limits.voice_join_per_user = RateLimitConfig::new(2, 300);
    })
    .await;
    let (owner, _community_id, voice_id, _text_id, invite_code) = setup_community(&env.app).await;

    assert_eq!(
        join_voice(&env.app, Some(&owner.access), &voice_id)
            .await
            .status,
        StatusCode::OK
    );
    assert_eq!(
        join_voice(&env.app, Some(&owner.access), &voice_id)
            .await
            .status,
        StatusCode::OK
    );
    let limited = join_voice(&env.app, Some(&owner.access), &voice_id).await;
    assert_eq!(limited.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(limited.error_code(), "TOO_MANY_REQUESTS");
    let retry_after = limited.retry_after();
    assert!(
        (1..=300).contains(&retry_after),
        "Retry-After should be within the window, got {retry_after}"
    );
    assert_eq!(
        limited
            .headers
            .get(header::CACHE_CONTROL)
            .and_then(|value| value.to_str().ok()),
        Some("no-store")
    );

    // The limit is per user: another member is unaffected.
    let other = new_user(&env.app).await;
    join_rest(&env.app, &other.access, &invite_code).await;
    let other_join = join_voice(&env.app, Some(&other.access), &voice_id).await;
    assert_eq!(other_join.status, StatusCode::OK, "per-user limit");

    assert_eq!(
        join_voice(&env.app, Some(&owner.access), &voice_id)
            .await
            .status,
        StatusCode::TOO_MANY_REQUESTS
    );
}

// ---------------------------------------------------------------------------
// Webhook state machine, participants, events, auth
// ---------------------------------------------------------------------------

#[tokio::test]
async fn webhook_updates_state_orders_participants_and_publishes_events() {
    let env = start_env(|_| {}).await;
    let (a, _community_id, voice_id, text_id, invite) = setup_community(&env.app).await;
    let b = new_user(&env.app).await;
    join_rest(&env.app, &b.access, &invite).await;

    let (mut ws_a, _) = connect_and_ready(&env, &a.access).await;
    let (mut ws_b, _) = connect_and_ready(&env, &b.access).await;

    // Initial empty list.
    let empty = participants_rest(&env.app, Some(&a.access), &voice_id).await;
    assert_eq!(empty.status, StatusCode::OK);
    assert_eq!(empty.body["participants"], json!([]));

    // A joins at 08:00:00Z; B joins at 07:00:00Z (earlier joined_at) -> B first.
    let a_joined = "2027-01-15T08:00:00Z";
    let b_joined = "2027-01-15T07:00:00Z";
    let a_joined_ts = DateTime::parse_from_rfc3339(a_joined)
        .unwrap()
        .with_timezone(&Utc);
    let b_joined_ts = DateTime::parse_from_rfc3339(b_joined)
        .unwrap()
        .with_timezone(&Utc);

    let response = post_webhook(
        &env.app,
        &joined_payload(&voice_id, &a.id, "Alice", a_joined),
    )
    .await;
    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.body, json!({ "received": true }));
    assert_eq!(
        response
            .headers
            .get(header::CACHE_CONTROL)
            .and_then(|value| value.to_str().ok()),
        None,
        "internal webhook route is outside /v1 and must not get no-store"
    );
    let event_a = expect_event(&mut ws_a, "voice.state.updated").await;
    let participants = assert_voice_event(&event_a, &voice_id);
    assert_eq!(participants.len(), 1);
    assert_eq!(participants[0]["identity"], a.id);
    assert_eq!(participants[0]["user_id"], a.id);
    assert_eq!(participants[0]["name"], "Alice");
    assert_eq!(
        participants[0]["joined_at"],
        a_joined_ts.to_rfc3339_opts(chrono::SecondsFormat::AutoSi, true)
    );
    let event_b = expect_event(&mut ws_b, "voice.state.updated").await;
    assert_eq!(
        event_a, event_b,
        "all community members receive the same event"
    );

    // Duplicate join is an idempotent upsert and publishes no duplicate event.
    let duplicate = post_webhook(
        &env.app,
        &joined_payload(&voice_id, &a.id, "Alice", a_joined),
    )
    .await;
    assert_eq!(duplicate.status, StatusCode::OK);
    expect_no_event(&mut ws_a, "voice.state.updated", Duration::from_millis(250)).await;
    let current = participants_rest(&env.app, Some(&a.access), &voice_id).await;
    assert_eq!(current.body["participants"].as_array().unwrap().len(), 1);

    // B joins with earlier joinedAt -> ordered [B, A] despite arriving second.
    let joined = post_webhook(&env.app, &joined_payload(&voice_id, &b.id, "Bob", b_joined)).await;
    assert_eq!(joined.status, StatusCode::OK);
    let event = expect_event(&mut ws_a, "voice.state.updated").await;
    let participants = assert_voice_event(&event, &voice_id);
    assert_eq!(participants.len(), 2);
    assert_eq!(participants[0]["identity"], b.id);
    assert_eq!(participants[0]["name"], "Bob");
    assert_eq!(
        participants[0]["joined_at"],
        b_joined_ts.to_rfc3339_opts(chrono::SecondsFormat::AutoSi, true)
    );
    assert_eq!(participants[1]["identity"], a.id);
    let _ = expect_event(&mut ws_b, "voice.state.updated").await;

    // Ordering tie-break by identity ASC and non-UUID identities parse user_id=None.
    let tie_a = joined_payload(&voice_id, "aaa-identity", "", a_joined);
    let tie_b = joined_payload(&voice_id, "zzz-identity", "Zed", a_joined);
    // Remove the empty name field's effect: parser maps "" to None.
    assert_eq!(post_webhook(&env.app, &tie_a).await.status, StatusCode::OK);
    let event = expect_event(&mut ws_a, "voice.state.updated").await;
    let mut participants = assert_voice_event(&event, &voice_id);
    let aaa = participants
        .iter()
        .find(|p| p["identity"] == "aaa-identity")
        .expect("aaa participant");
    assert!(aaa["user_id"].is_null());
    assert!(aaa["name"].is_null());

    assert_eq!(post_webhook(&env.app, &tie_b).await.status, StatusCode::OK);
    let event = expect_event(&mut ws_a, "voice.state.updated").await;
    participants = assert_voice_event(&event, &voice_id);
    let identities: Vec<&str> = participants
        .iter()
        .map(|p| p["identity"].as_str().unwrap())
        .collect();
    // Same joined_at: aaa < zzz; both after B/A timestamps? A/B are earlier, so they come first.
    let aaa_pos = identities
        .iter()
        .position(|id| *id == "aaa-identity")
        .unwrap();
    let zzz_pos = identities
        .iter()
        .position(|id| *id == "zzz-identity")
        .unwrap();
    assert!(
        aaa_pos < zzz_pos,
        "ties order by identity ASC: {identities:?}"
    );
    let _ = expect_event(&mut ws_b, "voice.state.updated").await;

    // participant_left removes only that identity and publishes remaining list.
    let left = post_webhook(&env.app, &left_payload(&voice_id, &b.id)).await;
    assert_eq!(left.status, StatusCode::OK);
    assert_eq!(left.body, json!({ "received": true }));
    let event = expect_event(&mut ws_a, "voice.state.updated").await;
    let participants = assert_voice_event(&event, &voice_id);
    assert!(participants.iter().all(|p| p["identity"] != b.id));
    assert_eq!(participants.len(), 3);
    let _ = expect_event(&mut ws_b, "voice.state.updated").await;
    let rest = participants_rest(&env.app, Some(&a.access), &voice_id).await;
    assert_eq!(rest.body["participants"].as_array().unwrap().len(), 3);

    // participant_left for unknown identity is a no-op with no event.
    let missing_left = post_webhook(&env.app, &left_payload(&voice_id, "not-present")).await;
    assert_eq!(missing_left.status, StatusCode::OK);
    expect_no_event(&mut ws_a, "voice.state.updated", Duration::from_millis(250)).await;

    // room_finished clears the channel and publishes an empty participant list.
    let finished = post_webhook(&env.app, &room_finished_payload(&voice_id)).await;
    assert_eq!(finished.status, StatusCode::OK);
    let event = expect_event(&mut ws_a, "voice.state.updated").await;
    let participants = assert_voice_event(&event, &voice_id);
    assert!(participants.is_empty());
    let _ = expect_event(&mut ws_b, "voice.state.updated").await;
    let rest = participants_rest(&env.app, Some(&a.access), &voice_id).await;
    assert_eq!(rest.body["participants"], json!([]));

    // Second room_finished has nothing to clear -> no event.
    let finished_again = post_webhook(&env.app, &room_finished_payload(&voice_id)).await;
    assert_eq!(finished_again.status, StatusCode::OK);
    expect_no_event(&mut ws_a, "voice.state.updated", Duration::from_millis(250)).await;

    // Text channel rooms, unrelated rooms, unknown channels, unknown events and
    // malformed payloads all ack 200 and mutate nothing.
    let ignored_payloads = vec![
        joined_payload(&text_id, &a.id, "Alice", a_joined),
        joined_payload(&Uuid::now_v7().to_string(), &a.id, "Alice", a_joined),
        json!({
            "event": "participant_joined",
            "room": { "name": format!("call:{voice_id}") },
            "participant": { "identity": a.id }
        }),
        json!({
            "event": "participant_joined",
            "room": { "name": "lobby" },
            "participant": { "identity": a.id }
        }),
        json!({
            "event": "participant_joined",
            "room": { "name": "ch:not-a-uuid" },
            "participant": { "identity": a.id }
        }),
        json!({
            "event": "track_published",
            "room": { "name": format!("ch:{voice_id}") },
            "participant": { "identity": a.id }
        }),
        json!({ "event": "room_started", "room": { "name": format!("ch:{voice_id}") } }),
        json!({
            "event": "participant_joined",
            "room": { "name": format!("ch:{voice_id}") }
        }),
        json!({ "event": "unknown", "room": { "name": format!("ch:{voice_id}") } }),
        json!({}),
    ];
    for payload in &ignored_payloads {
        let response = post_webhook(&env.app, payload).await;
        assert_eq!(
            response.status,
            StatusCode::OK,
            "ignored webhook must still ack 200: {payload}"
        );
        assert_eq!(response.body, json!({ "received": true }));
    }
    expect_no_event(&mut ws_a, "voice.state.updated", Duration::from_millis(350)).await;
    let rest = participants_rest(&env.app, Some(&a.access), &voice_id).await;
    assert_eq!(rest.body["participants"], json!([]));
}

#[tokio::test]
async fn webhook_rejects_invalid_auth_without_mutating_state() {
    let env = start_env(|_| {}).await;
    let (owner, _community_id, voice_id, _text_id, _invite_code) = setup_community(&env.app).await;
    let payload = joined_payload(&voice_id, &owner.id, "Mallory", "2027-01-15T08:00:00Z");

    let now = Utc::now().timestamp();
    let expired = sign_webhook_with(
        Algorithm::HS256,
        TEST_LIVEKIT_API_SECRET,
        &json!({ "iss": TEST_LIVEKIT_API_KEY, "exp": now - 60 }),
    );
    let wrong_secret = sign_webhook_with(
        Algorithm::HS256,
        "some-other-livekit-secret-0123456789abcdef",
        &json!({ "iss": TEST_LIVEKIT_API_KEY, "exp": now + 60 }),
    );
    let wrong_issuer = sign_webhook_with(
        Algorithm::HS256,
        TEST_LIVEKIT_API_SECRET,
        &json!({ "iss": "wrongkey", "exp": now + 60 }),
    );
    let hs384 = sign_webhook_with(
        Algorithm::HS384,
        TEST_LIVEKIT_API_SECRET,
        &json!({ "iss": TEST_LIVEKIT_API_KEY, "exp": now + 60 }),
    );
    let missing_iss = sign_webhook_with(
        Algorithm::HS256,
        TEST_LIVEKIT_API_SECRET,
        &json!({ "exp": now + 60 }),
    );

    let cases: Vec<Option<String>> = vec![
        None,
        Some("Basic abc".to_owned()),
        Some("Bearer ".to_owned()),
        Some("Bearer not-a-jwt".to_owned()),
        Some(format!("Bearer {expired}")),
        Some(format!("Bearer {wrong_secret}")),
        Some(format!("Bearer {wrong_issuer}")),
        Some(format!("Bearer {hs384}")),
        Some(format!("Bearer {missing_iss}")),
    ];
    for authorization in &cases {
        let response = post_webhook_raw(&env.app, authorization.as_deref(), &payload).await;
        assert_eq!(
            response.status,
            StatusCode::UNAUTHORIZED,
            "authorization {authorization:?} must be rejected"
        );
        assert_eq!(sorted_keys(&response.body), vec!["error"]);
        assert_eq!(response.error_code(), "UNAUTHORIZED");
    }

    // No state mutation from any rejected request.
    let rest = participants_rest(&env.app, Some(&owner.access), &voice_id).await;
    assert_eq!(rest.status, StatusCode::OK);
    assert_eq!(rest.body["participants"], json!([]));
    assert!(
        env.voice_state
            .participants(Uuid::parse_str(&voice_id).unwrap())
            .is_empty()
    );
    assert!(env.media_admin.calls().is_empty());

    // Expiry boundary: exp == now is already expired; token without exp is accepted.
    let at_expiry = sign_webhook_with(
        Algorithm::HS256,
        TEST_LIVEKIT_API_SECRET,
        &json!({ "iss": TEST_LIVEKIT_API_KEY, "exp": now }),
    );
    let rejected = post_webhook_raw(&env.app, Some(&format!("Bearer {at_expiry}")), &payload).await;
    assert_eq!(rejected.status, StatusCode::UNAUTHORIZED);

    let no_exp = sign_webhook_with(
        Algorithm::HS256,
        TEST_LIVEKIT_API_SECRET,
        &json!({ "iss": TEST_LIVEKIT_API_KEY }),
    );
    let accepted = post_webhook_raw(&env.app, Some(&format!("Bearer {no_exp}")), &payload).await;
    assert_eq!(accepted.status, StatusCode::OK);
    assert_eq!(accepted.body, json!({ "received": true }));
    let rest = participants_rest(&env.app, Some(&owner.access), &voice_id).await;
    assert_eq!(rest.body["participants"].as_array().unwrap().len(), 1);

    // Verified but unparseable JSON body -> 400 envelope, no mutation.
    let token = valid_webhook_token();
    let request = Request::builder()
        .method(Method::POST)
        .uri("/internal/livekit/webhook")
        .header(header::CONTENT_TYPE, "application/webhook+json")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::from("{not-json"))
        .expect("request builds");
    let bad_body = send_with(&env.app, request).await;
    assert_eq!(bad_body.status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_body.error_code(), "BAD_REQUEST");
    let rest = participants_rest(&env.app, Some(&owner.access), &voice_id).await;
    assert_eq!(rest.body["participants"].as_array().unwrap().len(), 1);
}

// ---------------------------------------------------------------------------
// Ready snapshot
// ---------------------------------------------------------------------------

#[tokio::test]
async fn ready_includes_voice_states_for_callers_communities_only() {
    let env = start_env(|_| {}).await;
    let owner = new_user(&env.app).await;
    let other_owner = new_user(&env.app).await;

    // Community 1 (caller's): two voice channels with participants + one empty voice + text.
    let community1 = create_community_rest(&env.app, &owner.access, "Ready Voice One").await;
    let community1_id = community1["id"].as_str().unwrap().to_owned();
    let voice1 = create_channel_rest(
        &env.app,
        &owner.access,
        &community1_id,
        "voice-one",
        "voice",
    )
    .await;
    let voice2 = create_channel_rest(
        &env.app,
        &owner.access,
        &community1_id,
        "voice-two",
        "voice",
    )
    .await;
    let _empty_voice = create_channel_rest(
        &env.app,
        &owner.access,
        &community1_id,
        "voice-empty",
        "voice",
    )
    .await;
    let text =
        create_channel_rest(&env.app, &owner.access, &community1_id, "text-one", "text").await;

    // Community 2 (not caller's): voice channel with a participant.
    let community2 = create_community_rest(&env.app, &other_owner.access, "Other Voice").await;
    let community2_id = community2["id"].as_str().unwrap().to_owned();
    let voice3 = create_channel_rest(
        &env.app,
        &other_owner.access,
        &community2_id,
        "voice-three",
        "voice",
    )
    .await;

    let t1 = "2027-01-15T08:00:00Z";
    let t2 = "2027-01-15T07:00:00Z";
    let identity1 = Uuid::now_v7();
    let identity2 = Uuid::now_v7();
    let identity3 = Uuid::now_v7();
    assert_eq!(
        post_webhook(
            &env.app,
            &joined_payload(&voice1, &identity1.to_string(), "One", t1)
        )
        .await
        .status,
        StatusCode::OK
    );
    assert_eq!(
        post_webhook(
            &env.app,
            &joined_payload(&voice1, &identity2.to_string(), "Two", t2)
        )
        .await
        .status,
        StatusCode::OK
    );
    assert_eq!(
        post_webhook(
            &env.app,
            &joined_payload(&voice2, &identity1.to_string(), "One", t1)
        )
        .await
        .status,
        StatusCode::OK
    );
    assert_eq!(
        post_webhook(
            &env.app,
            &joined_payload(&voice3, &identity3.to_string(), "Three", t1)
        )
        .await
        .status,
        StatusCode::OK
    );
    // Text channel room events are ignored.
    assert_eq!(
        post_webhook(
            &env.app,
            &joined_payload(&text, &identity1.to_string(), "One", t1)
        )
        .await
        .status,
        StatusCode::OK
    );

    let (_ws, ready) = connect_and_ready(&env, &owner.access).await;
    let states = ready["voice_states"]
        .as_array()
        .expect("voice_states array");
    assert_eq!(
        states.len(),
        2,
        "only caller's non-empty voice channels: {states:?}"
    );

    let mut expected_order = vec![voice1.clone(), voice2.clone()];
    expected_order.sort();
    let actual_order: Vec<String> = states
        .iter()
        .map(|state| state["channel_id"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(
        actual_order, expected_order,
        "voice_states ordered channel_id ASC"
    );
    for state in states {
        assert_eq!(sorted_keys(state), vec!["channel_id", "participants"]);
        assert!(!state["participants"].as_array().unwrap().is_empty());
    }
    let state1 = states
        .iter()
        .find(|state| state["channel_id"] == voice1.as_str())
        .unwrap();
    let participants1 = state1["participants"].as_array().unwrap();
    assert_eq!(participants1.len(), 2);
    assert_eq!(participants1[0]["identity"], identity2.to_string());
    assert_eq!(participants1[0]["name"], "Two");
    assert_eq!(participants1[0]["user_id"], identity2.to_string());
    assert_eq!(participants1[1]["identity"], identity1.to_string());
    let state2 = states
        .iter()
        .find(|state| state["channel_id"] == voice2.as_str())
        .unwrap();
    assert_eq!(state2["participants"].as_array().unwrap().len(), 1);
    assert!(
        !states
            .iter()
            .any(|state| state["channel_id"] == voice3.as_str())
    );

    // User with no communities gets an empty voice_states array.
    let loner = new_user(&env.app).await;
    let (_ws, ready) = connect_and_ready(&env, &loner.access).await;
    assert_eq!(ready["voice_states"], json!([]));
    assert_eq!(ready["communities"], json!([]));

    // Leaving the last participant removes the channel from subsequent snapshots.
    assert_eq!(
        post_webhook(&env.app, &left_payload(&voice2, &identity1.to_string()))
            .await
            .status,
        StatusCode::OK
    );
    let (_ws, ready) = connect_and_ready(&env, &owner.access).await;
    let states = ready["voice_states"].as_array().unwrap();
    assert_eq!(states.len(), 1);
    assert_eq!(states[0]["channel_id"], voice1.as_str());
}

// ---------------------------------------------------------------------------
// Channel delete cleanup
// ---------------------------------------------------------------------------

#[tokio::test]
async fn deleting_voice_channel_clears_state_and_calls_media_admin_best_effort() {
    let env = start_env(|_| {}).await;
    let owner = new_user(&env.app).await;
    let community = create_community_rest(&env.app, &owner.access, "Delete Voice Club").await;
    let community_id = community["id"].as_str().unwrap().to_owned();
    let voice = create_channel_rest(
        &env.app,
        &owner.access,
        &community_id,
        "voice-gone",
        "voice",
    )
    .await;
    let other_voice = create_channel_rest(
        &env.app,
        &owner.access,
        &community_id,
        "voice-kept",
        "voice",
    )
    .await;
    let text =
        create_channel_rest(&env.app, &owner.access, &community_id, "text-gone", "text").await;

    let voice_uuid = Uuid::parse_str(&voice).unwrap();
    let other_voice_uuid = Uuid::parse_str(&other_voice).unwrap();
    let identity = owner.id.clone();
    let t = "2027-01-15T08:00:00Z";
    assert_eq!(
        post_webhook(&env.app, &joined_payload(&voice, &identity, "Alice", t))
            .await
            .status,
        StatusCode::OK
    );
    assert_eq!(
        post_webhook(
            &env.app,
            &joined_payload(&other_voice, &identity, "Alice", t)
        )
        .await
        .status,
        StatusCode::OK
    );
    assert_eq!(env.voice_state.participants(voice_uuid).len(), 1);
    assert_eq!(env.voice_state.participants(other_voice_uuid).len(), 1);
    assert!(env.media_admin.calls().is_empty());

    // Delete voice channel: 204, mock called with ch:<id>, only that state cleared.
    let deleted = delete_auth(&env.app, &format!("/v1/channels/{voice}"), &owner.access).await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT);
    assert!(deleted.raw.is_empty());
    assert_eq!(env.media_admin.calls(), vec![format!("ch:{voice}")]);
    assert!(env.voice_state.participants(voice_uuid).is_empty());
    assert_eq!(env.voice_state.participants(other_voice_uuid).len(), 1);

    // Late webhook for deleted channel is ignored with 200 and does not resurrect state.
    let late = post_webhook(&env.app, &joined_payload(&voice, &identity, "Alice", t)).await;
    assert_eq!(late.status, StatusCode::OK);
    assert_eq!(late.body, json!({ "received": true }));
    assert!(env.voice_state.participants(voice_uuid).is_empty());

    // Deleting a text channel must not call the media admin.
    let text_deleted = delete_auth(&env.app, &format!("/v1/channels/{text}"), &owner.access).await;
    assert_eq!(text_deleted.status, StatusCode::NO_CONTENT);
    assert_eq!(env.media_admin.calls(), vec![format!("ch:{voice}")]);

    // Media admin failure is logged and never fails REST: still 204 and state cleared.
    env.media_admin.set_fail(true);
    let failed_cleanup = delete_auth(
        &env.app,
        &format!("/v1/channels/{other_voice}"),
        &owner.access,
    )
    .await;
    assert_eq!(failed_cleanup.status, StatusCode::NO_CONTENT);
    assert!(failed_cleanup.raw.is_empty());
    assert_eq!(
        env.media_admin.calls(),
        vec![format!("ch:{voice}"), format!("ch:{other_voice}")]
    );
    assert!(env.voice_state.participants(other_voice_uuid).is_empty());
}
