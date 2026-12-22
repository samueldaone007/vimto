//! DB-backed integration tests for Phase 2: communities, memberships/roles,
//! invite codes, and channels.
//!
//! Uses the real PostgreSQL database from `DATABASE_URL` (or the root `.env`)
//! and exercises the router in-process with `tower::ServiceExt::oneshot`.
//! Usernames carry a random suffix so tests are parallel-safe.

use std::net::SocketAddr;
use std::time::Duration;

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{HeaderMap, Method, Request, StatusCode, header},
};
use chrono::{DateTime, Utc};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::{PgPool, postgres::PgPoolOptions};
use tokio::sync::OnceCell;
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
const INVITE_ALPHABET: &str = "ABCDEFGHJKMNPQRSTUVWXYZ23456789";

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
    // Migrations run once per test binary; each test then gets its own pool so
    // connections are never shared across separate Tokio test runtimes.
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
    // Effectively disable limits for functional tests; the join rate-limit
    // test lowers `join_per_ip`.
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

async fn test_app_with(tweak: impl FnOnce(&mut Config)) -> Router {
    let pool = pool().await;
    let config = test_config(tweak);
    let state = AppState::new(pool, &config);
    build_app(state, &config)
}

async fn test_app() -> Router {
    test_app_with(|_| {}).await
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

fn register_payload(username: &str) -> Value {
    json!({
        "username": username,
        "display_name": "Phase Two Tester",
        "password": TEST_PASSWORD,
        "registration_code": TEST_REGISTRATION_CODE,
    })
}

async fn register_ok(app: &Router, username: &str) -> Value {
    let response = post_json(app, "/v1/auth/register", register_payload(username)).await;
    assert_eq!(
        response.status,
        StatusCode::CREATED,
        "register failed: {}",
        String::from_utf8_lossy(&response.raw)
    );
    response.body["user"].clone()
}

async fn login_ok(app: &Router, username: &str) -> Value {
    let response = post_json(
        app,
        "/v1/auth/login",
        json!({ "username": username, "password": TEST_PASSWORD }),
    )
    .await;
    assert_eq!(
        response.status,
        StatusCode::OK,
        "login failed: {}",
        String::from_utf8_lossy(&response.raw)
    );
    response.body
}

struct TestUser {
    id: String,
    access: String,
}

/// Register and log in a fresh unique user.
async fn new_user(app: &Router) -> TestUser {
    let username = unique_username();
    let registered = register_ok(app, &username).await;
    let login = login_ok(app, &username).await;
    TestUser {
        id: registered["id"].as_str().expect("user id").to_owned(),
        access: login["access_token"]
            .as_str()
            .expect("access token")
            .to_owned(),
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
    assert!(Uuid::parse_str(user["id"].as_str().expect("id string")).is_ok());
    assert!(
        DateTime::parse_from_rfc3339(user["created_at"].as_str().expect("created_at string"))
            .is_ok()
    );
    assert!(!user.to_string().contains("password"));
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
    assert!(Uuid::parse_str(community["id"].as_str().expect("community id")).is_ok());
    assert!(Uuid::parse_str(community["owner_id"].as_str().expect("owner id")).is_ok());
    assert!(
        DateTime::parse_from_rfc3339(community["created_at"].as_str().expect("created_at")).is_ok()
    );
    assert!(matches!(
        community["role"].as_str(),
        Some("owner" | "admin" | "member")
    ));
    if let Some(code) = community["invite_code"].as_str() {
        assert_eq!(code.len(), 8);
        assert!(code.chars().all(|ch| INVITE_ALPHABET.contains(ch)));
    } else {
        assert!(community["invite_code"].is_null());
    }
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
    assert!(Uuid::parse_str(channel["id"].as_str().expect("channel id")).is_ok());
    assert!(Uuid::parse_str(channel["community_id"].as_str().expect("community id")).is_ok());
    assert!(
        DateTime::parse_from_rfc3339(channel["created_at"].as_str().expect("created_at")).is_ok()
    );
    assert!(matches!(channel["kind"].as_str(), Some("text" | "voice")));
    assert!(channel["position"].as_i64().is_some());
}

fn assert_member_shape(member: &Value) {
    assert_eq!(sorted_keys(member), vec!["joined_at", "role", "user"]);
    assert_public_user_shape(&member["user"]);
    assert!(matches!(
        member["role"].as_str(),
        Some("owner" | "admin" | "member")
    ));
    assert!(DateTime::parse_from_rfc3339(member["joined_at"].as_str().expect("joined_at")).is_ok());
}

fn assert_retry_after(response: &TestResponse, max: u64) {
    let retry_after = response.retry_after();
    assert!(
        (1..=max).contains(&retry_after),
        "unexpected Retry-After: {retry_after}"
    );
}

async fn create_community(app: &Router, token: &str, name: &str) -> Value {
    let response = post_auth(app, "/v1/communities", json!({ "name": name }), token).await;
    assert_eq!(
        response.status,
        StatusCode::CREATED,
        "create community failed: {}",
        String::from_utf8_lossy(&response.raw)
    );
    assert_eq!(sorted_keys(&response.body), vec!["community"]);
    assert_community_shape(&response.body["community"]);
    response.body["community"].clone()
}

async fn join_ok(app: &Router, token: &str, code: &str) -> Value {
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
    assert_eq!(sorted_keys(&response.body), vec!["community"]);
    assert_community_shape(&response.body["community"]);
    response.body["community"].clone()
}

async fn list_channels(app: &Router, token: &str, community_id: &str) -> Vec<Value> {
    let response = get_with_auth(
        app,
        &format!("/v1/communities/{community_id}/channels"),
        Some(token),
    )
    .await;
    assert_eq!(
        response.status,
        StatusCode::OK,
        "list channels failed: {}",
        String::from_utf8_lossy(&response.raw)
    );
    let channels = response.body["channels"]
        .as_array()
        .expect("channels array")
        .clone();
    for channel in &channels {
        assert_channel_shape(channel);
    }
    channels
}

async fn list_members(app: &Router, token: &str, community_id: &str) -> Vec<Value> {
    let response = get_with_auth(
        app,
        &format!("/v1/communities/{community_id}/members"),
        Some(token),
    )
    .await;
    assert_eq!(
        response.status,
        StatusCode::OK,
        "list members failed: {}",
        String::from_utf8_lossy(&response.raw)
    );
    let members = response.body["members"]
        .as_array()
        .expect("members array")
        .clone();
    for member in &members {
        assert_member_shape(member);
    }
    // Verify joined_at ASC, user_id ASC ordering.
    let keys: Vec<(DateTime<Utc>, String)> = members
        .iter()
        .map(|member| {
            (
                DateTime::parse_from_rfc3339(member["joined_at"].as_str().unwrap())
                    .unwrap()
                    .with_timezone(&Utc),
                member["user"]["id"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    let mut sorted = keys.clone();
    sorted.sort();
    assert_eq!(
        keys, sorted,
        "members must be ordered by joined_at, user_id"
    );
    members
}

fn role_of(members: &[Value], user_id: &str) -> Option<String> {
    members
        .iter()
        .find(|member| member["user"]["id"] == user_id)
        .and_then(|member| member["role"].as_str().map(str::to_owned))
}

#[tokio::test]
async fn community_creation_defaults_visibility_and_non_member_isolation() {
    let app = test_app().await;
    let a = new_user(&app).await;
    let b = new_user(&app).await;

    // Tokenless requests are rejected with the standard 401 envelope.
    let unauth_list = get_with_auth(&app, "/v1/communities", None).await;
    assert_eq!(unauth_list.status, StatusCode::UNAUTHORIZED);
    assert_eq!(unauth_list.error_code(), "UNAUTHORIZED");
    let unauth_create = post_json(&app, "/v1/communities", json!({ "name": "Nope" })).await;
    assert_eq!(unauth_create.status, StatusCode::UNAUTHORIZED);

    // Create a community with all optional fields.
    let created = post_auth(
        &app,
        "/v1/communities",
        json!({
            "name": "  Game Night  ",
            "description": "Fun times",
            "icon_url": "https://example.com/icon.png",
        }),
        &a.access,
    )
    .await;
    assert_eq!(created.status, StatusCode::CREATED);
    assert_eq!(sorted_keys(&created.body), vec!["community"]);
    assert_eq!(
        created
            .headers
            .get(header::CACHE_CONTROL)
            .and_then(|value| value.to_str().ok()),
        Some("no-store")
    );
    let community = &created.body["community"];
    assert_community_shape(community);
    assert_eq!(community["name"], "Game Night");
    assert_eq!(community["description"], "Fun times");
    assert_eq!(community["icon_url"], "https://example.com/icon.png");
    assert_eq!(community["owner_id"], a.id.as_str());
    assert_eq!(community["role"], "owner");
    let code = community["invite_code"]
        .as_str()
        .expect("owner sees invite code")
        .to_owned();
    let community_id = community["id"].as_str().unwrap().to_owned();

    // Owner's list contains the community with role owner and invite code.
    let list_a = get_with_auth(&app, "/v1/communities", Some(&a.access)).await;
    assert_eq!(list_a.status, StatusCode::OK);
    assert_eq!(sorted_keys(&list_a.body), vec!["communities"]);
    let communities = list_a.body["communities"].as_array().unwrap();
    assert_eq!(communities.len(), 1);
    assert_eq!(communities[0]["id"], community_id.as_str());
    assert_eq!(communities[0]["role"], "owner");
    assert_eq!(communities[0]["invite_code"], code.as_str());
    assert_community_shape(&communities[0]);

    // GET detail for owner.
    let get_a = get_with_auth(
        &app,
        &format!("/v1/communities/{community_id}"),
        Some(&a.access),
    )
    .await;
    assert_eq!(get_a.status, StatusCode::OK);
    assert_eq!(sorted_keys(&get_a.body), vec!["community"]);
    assert_eq!(get_a.body["community"]["role"], "owner");
    assert_eq!(get_a.body["community"]["invite_code"], code.as_str());
    assert_community_shape(&get_a.body["community"]);

    // Default channels: general (text, 0) then lounge (voice, 0).
    let channels = list_channels(&app, &a.access, &community_id).await;
    assert_eq!(channels.len(), 2);
    assert_eq!(channels[0]["name"], "general");
    assert_eq!(channels[0]["kind"], "text");
    assert_eq!(channels[0]["position"], 0);
    assert!(channels[0]["topic"].is_null());
    assert_eq!(channels[0]["community_id"], community_id.as_str());
    assert_eq!(channels[1]["name"], "lounge");
    assert_eq!(channels[1]["kind"], "voice");
    assert_eq!(channels[1]["position"], 0);
    let general_id = channels[0]["id"].as_str().unwrap().to_owned();
    let lounge_id = channels[1]["id"].as_str().unwrap().to_owned();

    // B has no memberships.
    let list_b = get_with_auth(&app, "/v1/communities", Some(&b.access)).await;
    assert_eq!(list_b.status, StatusCode::OK);
    assert!(list_b.body["communities"].as_array().unwrap().is_empty());

    // Non-member B gets 404 NOT_FOUND on every community/channel route,
    // hiding existence.
    let cases: Vec<(Method, String, Option<Value>)> = vec![
        (Method::GET, format!("/v1/communities/{community_id}"), None),
        (
            Method::PATCH,
            format!("/v1/communities/{community_id}"),
            Some(json!({ "name": "Hacked" })),
        ),
        (
            Method::DELETE,
            format!("/v1/communities/{community_id}"),
            None,
        ),
        (
            Method::POST,
            format!("/v1/communities/{community_id}/invite/rotate"),
            None,
        ),
        (
            Method::GET,
            format!("/v1/communities/{community_id}/members"),
            None,
        ),
        (
            Method::PATCH,
            format!("/v1/communities/{community_id}/members/{}", a.id),
            Some(json!({ "role": "member" })),
        ),
        (
            Method::DELETE,
            format!("/v1/communities/{community_id}/members/{}", a.id),
            None,
        ),
        (
            Method::GET,
            format!("/v1/communities/{community_id}/channels"),
            None,
        ),
        (
            Method::POST,
            format!("/v1/communities/{community_id}/channels"),
            Some(json!({ "name": "nope", "kind": "text" })),
        ),
        (
            Method::PATCH,
            format!("/v1/channels/{general_id}"),
            Some(json!({ "name": "nope" })),
        ),
        (Method::DELETE, format!("/v1/channels/{lounge_id}"), None),
    ];
    for (method, uri, body) in cases {
        let response = send_with(
            &app,
            build_request(method.clone(), &uri, body, Some(&b.access), default_ip()),
        )
        .await;
        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "{method} {uri} should hide the resource from non-members"
        );
        assert_eq!(response.error_code(), "NOT_FOUND");
    }

    // The default channels still exist and are unchanged after B's attempts.
    let channels_after = list_channels(&app, &a.access, &community_id).await;
    assert_eq!(channels_after.len(), 2);
    assert_eq!(channels_after[0]["name"], "general");
    assert_eq!(channels_after[1]["name"], "lounge");
}

#[tokio::test]
async fn community_list_shows_only_memberships_with_role_based_invite_visibility() {
    let app = test_app().await;
    let a = new_user(&app).await;
    let b = new_user(&app).await;
    let c = new_user(&app).await;

    // A owns Alpha; B owns Beta.
    let alpha = create_community(&app, &a.access, "Alpha").await;
    let beta = create_community(&app, &b.access, "Beta").await;
    let alpha_id = alpha["id"].as_str().unwrap().to_owned();
    let beta_id = beta["id"].as_str().unwrap().to_owned();
    let alpha_code = alpha["invite_code"].as_str().unwrap().to_owned();
    let beta_code = beta["invite_code"].as_str().unwrap().to_owned();

    // B joins Alpha as member; A joins Beta as member.
    let b_join = join_ok(&app, &b.access, &alpha_code).await;
    assert_eq!(b_join["role"], "member");
    assert!(b_join["invite_code"].is_null());
    let a_join = join_ok(&app, &a.access, &beta_code).await;
    assert_eq!(a_join["role"], "member");
    assert!(a_join["invite_code"].is_null());

    // A: Alpha (owner, invite visible) joined before Beta (member, hidden).
    let list_a = get_with_auth(&app, "/v1/communities", Some(&a.access)).await;
    let a_communities = list_a.body["communities"].as_array().unwrap();
    assert_eq!(a_communities.len(), 2);
    assert_eq!(a_communities[0]["id"], alpha_id.as_str());
    assert_eq!(a_communities[0]["role"], "owner");
    assert_eq!(a_communities[0]["invite_code"], alpha_code.as_str());
    assert_eq!(a_communities[1]["id"], beta_id.as_str());
    assert_eq!(a_communities[1]["role"], "member");
    assert!(a_communities[1]["invite_code"].is_null());

    // B: Beta (owner, invite visible) then Alpha (member, hidden).
    let list_b = get_with_auth(&app, "/v1/communities", Some(&b.access)).await;
    let b_communities = list_b.body["communities"].as_array().unwrap();
    assert_eq!(b_communities.len(), 2);
    assert_eq!(b_communities[0]["id"], beta_id.as_str());
    assert_eq!(b_communities[0]["role"], "owner");
    assert_eq!(b_communities[0]["invite_code"], beta_code.as_str());
    assert_eq!(b_communities[1]["id"], alpha_id.as_str());
    assert_eq!(b_communities[1]["role"], "member");
    assert!(b_communities[1]["invite_code"].is_null());

    // C has no memberships and cannot read either community.
    let list_c = get_with_auth(&app, "/v1/communities", Some(&c.access)).await;
    assert!(list_c.body["communities"].as_array().unwrap().is_empty());
    for id in [&alpha_id, &beta_id] {
        let response = get_with_auth(&app, &format!("/v1/communities/{id}"), Some(&c.access)).await;
        assert_eq!(response.status, StatusCode::NOT_FOUND);
        assert_eq!(response.error_code(), "NOT_FOUND");
    }

    // C joins Alpha as member and sees no invite code.
    let c_join = join_ok(&app, &c.access, &alpha_code).await;
    assert_eq!(c_join["role"], "member");
    assert!(c_join["invite_code"].is_null());
    let list_c = get_with_auth(&app, "/v1/communities", Some(&c.access)).await;
    let c_communities = list_c.body["communities"].as_array().unwrap();
    assert_eq!(c_communities.len(), 1);
    assert_eq!(c_communities[0]["id"], alpha_id.as_str());
    assert_eq!(c_communities[0]["role"], "member");
    assert!(c_communities[0]["invite_code"].is_null());
}

#[tokio::test]
async fn join_invite_rotation_visibility_and_member_permissions() {
    let app = test_app().await;
    let a = new_user(&app).await;
    let b = new_user(&app).await;
    let c = new_user(&app).await;

    let community = create_community(&app, &a.access, "Club").await;
    let community_id = community["id"].as_str().unwrap().to_owned();
    let old_code = community["invite_code"].as_str().unwrap().to_owned();

    // Unknown invite code -> 404 "Invalid invite code".
    let unknown = post_auth(
        &app,
        "/v1/communities/join",
        json!({ "invite_code": "ZZZZZZZZ" }),
        &b.access,
    )
    .await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
    assert_eq!(unknown.error_code(), "NOT_FOUND");
    assert_eq!(unknown.error_message(), "Invalid invite code");
    let empty = post_auth(
        &app,
        "/v1/communities/join",
        json!({ "invite_code": "   " }),
        &b.access,
    )
    .await;
    assert_eq!(empty.status, StatusCode::NOT_FOUND);
    assert_eq!(empty.error_message(), "Invalid invite code");

    // B joins with lowercase, padded code -> member, invite_code hidden.
    let joined = post_auth(
        &app,
        "/v1/communities/join",
        json!({ "invite_code": format!("  {}  ", old_code.to_lowercase()) }),
        &b.access,
    )
    .await;
    assert_eq!(joined.status, StatusCode::OK);
    assert_eq!(sorted_keys(&joined.body), vec!["community"]);
    let joined_community = &joined.body["community"];
    assert_community_shape(joined_community);
    assert_eq!(joined_community["id"], community_id.as_str());
    assert_eq!(joined_community["name"], "Club");
    assert_eq!(joined_community["owner_id"], a.id.as_str());
    assert_eq!(joined_community["role"], "member");
    assert!(joined_community["invite_code"].is_null());

    // B's list and detail show member with no invite code.
    let list_b = get_with_auth(&app, "/v1/communities", Some(&b.access)).await;
    let communities_b = list_b.body["communities"].as_array().unwrap();
    assert_eq!(communities_b.len(), 1);
    assert_eq!(communities_b[0]["role"], "member");
    assert!(communities_b[0]["invite_code"].is_null());
    let detail_b = get_with_auth(
        &app,
        &format!("/v1/communities/{community_id}"),
        Some(&b.access),
    )
    .await;
    assert_eq!(detail_b.status, StatusCode::OK);
    assert_eq!(detail_b.body["community"]["role"], "member");
    assert!(detail_b.body["community"]["invite_code"].is_null());

    // Joining again -> 409 "Already a member".
    let rejoin = post_auth(
        &app,
        "/v1/communities/join",
        json!({ "invite_code": &old_code }),
        &b.access,
    )
    .await;
    assert_eq!(rejoin.status, StatusCode::CONFLICT);
    assert_eq!(rejoin.error_code(), "CONFLICT");
    assert_eq!(rejoin.error_message(), "Already a member");

    // Members list is visible to regular members: A owner, B member.
    let members = list_members(&app, &b.access, &community_id).await;
    assert_eq!(members.len(), 2);
    assert_eq!(role_of(&members, &a.id).as_deref(), Some("owner"));
    assert_eq!(role_of(&members, &b.id).as_deref(), Some("member"));

    // B (regular member) is forbidden from management actions.
    let forbidden: Vec<(Method, String, Option<Value>)> = vec![
        (
            Method::PATCH,
            format!("/v1/communities/{community_id}"),
            Some(json!({ "name": "Member Edit" })),
        ),
        (
            Method::DELETE,
            format!("/v1/communities/{community_id}"),
            None,
        ),
        (
            Method::POST,
            format!("/v1/communities/{community_id}/invite/rotate"),
            None,
        ),
        (
            Method::PATCH,
            format!("/v1/communities/{community_id}/members/{}", a.id),
            Some(json!({ "role": "member" })),
        ),
        (
            Method::DELETE,
            format!("/v1/communities/{community_id}/members/{}", a.id),
            None,
        ),
        (
            Method::POST,
            format!("/v1/communities/{community_id}/channels"),
            Some(json!({ "name": "member-room", "kind": "text" })),
        ),
    ];
    for (method, uri, body) in forbidden {
        let response = send_with(
            &app,
            build_request(method.clone(), &uri, body, Some(&b.access), default_ip()),
        )
        .await;
        assert_eq!(
            response.status,
            StatusCode::FORBIDDEN,
            "{method} {uri} should be forbidden for a member"
        );
        assert_eq!(response.error_code(), "FORBIDDEN");
    }
    // Member B also cannot patch/delete existing channels.
    let channels = list_channels(&app, &b.access, &community_id).await;
    let general_id = channels[0]["id"].as_str().unwrap().to_owned();
    let lounge_id = channels[1]["id"].as_str().unwrap().to_owned();
    let patch_channel_b = patch_auth(
        &app,
        &format!("/v1/channels/{general_id}"),
        json!({ "name": "member-edit" }),
        &b.access,
    )
    .await;
    assert_eq!(patch_channel_b.status, StatusCode::FORBIDDEN);
    let delete_channel_b = delete_auth(&app, &format!("/v1/channels/{lounge_id}"), &b.access).await;
    assert_eq!(delete_channel_b.status, StatusCode::FORBIDDEN);

    // A (owner) rotates the invite code.
    let rotated = post_auth(
        &app,
        &format!("/v1/communities/{community_id}/invite/rotate"),
        json!({}),
        &a.access,
    )
    .await;
    assert_eq!(rotated.status, StatusCode::OK);
    let rotated_community = &rotated.body["community"];
    assert_community_shape(rotated_community);
    assert_eq!(rotated_community["role"], "owner");
    let new_code = rotated_community["invite_code"]
        .as_str()
        .expect("rotated invite code")
        .to_owned();
    assert_ne!(new_code, old_code);
    assert_eq!(new_code.len(), 8);
    assert!(new_code.chars().all(|ch| INVITE_ALPHABET.contains(ch)));

    // Old code stops working immediately; new code works for C.
    let old_attempt = post_auth(
        &app,
        "/v1/communities/join",
        json!({ "invite_code": &old_code }),
        &c.access,
    )
    .await;
    assert_eq!(old_attempt.status, StatusCode::NOT_FOUND);
    assert_eq!(old_attempt.error_message(), "Invalid invite code");

    let c_joined = post_auth(
        &app,
        "/v1/communities/join",
        json!({ "invite_code": format!("  {}  ", new_code.to_lowercase()) }),
        &c.access,
    )
    .await;
    assert_eq!(c_joined.status, StatusCode::OK);
    assert_eq!(c_joined.body["community"]["role"], "member");
    assert!(c_joined.body["community"]["invite_code"].is_null());

    let members = list_members(&app, &a.access, &community_id).await;
    assert_eq!(members.len(), 3);
    assert_eq!(role_of(&members, &a.id).as_deref(), Some("owner"));
    assert_eq!(role_of(&members, &b.id).as_deref(), Some("member"));
    assert_eq!(role_of(&members, &c.id).as_deref(), Some("member"));
}

#[tokio::test]
async fn community_update_admin_permissions_and_delete_cascade() {
    let app = test_app().await;
    let pool = pool().await;
    let a = new_user(&app).await;
    let b = new_user(&app).await;
    let c = new_user(&app).await;

    let community = create_community(&app, &a.access, "Original").await;
    let community_id = community["id"].as_str().unwrap().to_owned();
    let code = community["invite_code"].as_str().unwrap().to_owned();
    join_ok(&app, &b.access, &code).await;
    join_ok(&app, &c.access, &code).await;
    let channels = list_channels(&app, &a.access, &community_id).await;
    let general_id = channels[0]["id"].as_str().unwrap().to_owned();

    // Owner updates all fields.
    let uri = format!("/v1/communities/{community_id}");
    let updated = patch_auth(
        &app,
        &uri,
        json!({
            "name": "  Renamed  ",
            "description": "New desc",
            "icon_url": "https://example.com/new.png",
        }),
        &a.access,
    )
    .await;
    assert_eq!(updated.status, StatusCode::OK);
    assert_community_shape(&updated.body["community"]);
    assert_eq!(updated.body["community"]["name"], "Renamed");
    assert_eq!(updated.body["community"]["description"], "New desc");
    assert_eq!(
        updated.body["community"]["icon_url"],
        "https://example.com/new.png"
    );
    assert_eq!(updated.body["community"]["role"], "owner");
    assert_eq!(updated.body["community"]["invite_code"], code.as_str());

    // Omitted fields stay unchanged.
    let partial = patch_auth(&app, &uri, json!({ "name": "Renamed 2" }), &a.access).await;
    assert_eq!(partial.status, StatusCode::OK);
    assert_eq!(partial.body["community"]["name"], "Renamed 2");
    assert_eq!(partial.body["community"]["description"], "New desc");
    assert_eq!(
        partial.body["community"]["icon_url"],
        "https://example.com/new.png"
    );

    // Explicit null clears description and icon_url.
    let cleared = patch_auth(
        &app,
        &uri,
        json!({ "description": null, "icon_url": null }),
        &a.access,
    )
    .await;
    assert_eq!(cleared.status, StatusCode::OK);
    assert_eq!(cleared.body["community"]["name"], "Renamed 2");
    assert!(cleared.body["community"]["description"].is_null());
    assert!(cleared.body["community"]["icon_url"].is_null());

    // Validation edges for PATCH.
    let bad_updates = [
        json!({ "name": "" }),
        json!({ "name": "   " }),
        json!({ "name": "x".repeat(65) }),
        json!({ "description": "d".repeat(513) }),
        json!({ "icon_url": "ftp://example.com/i.png" }),
        json!({ "icon_url": "javascript:alert(1)" }),
        json!({ "icon_url": format!("https://example.com/{}", "a".repeat(512)) }),
    ];
    for payload in bad_updates {
        let response = patch_auth(&app, &uri, payload, &a.access).await;
        assert_eq!(response.status, StatusCode::BAD_REQUEST);
        assert_eq!(response.error_code(), "BAD_REQUEST");
    }

    // Owner promotes B to admin.
    let promoted = patch_auth(
        &app,
        &format!("/v1/communities/{community_id}/members/{}", b.id),
        json!({ "role": "admin" }),
        &a.access,
    )
    .await;
    assert_eq!(promoted.status, StatusCode::OK);
    assert_eq!(sorted_keys(&promoted.body), vec!["member"]);
    assert_member_shape(&promoted.body["member"]);
    assert_eq!(promoted.body["member"]["user"]["id"], b.id.as_str());
    assert_eq!(promoted.body["member"]["role"], "admin");

    // Admin B can update the community and sees role admin + invite code.
    let by_admin = patch_auth(&app, &uri, json!({ "name": "Admin Edit" }), &b.access).await;
    assert_eq!(by_admin.status, StatusCode::OK);
    assert_eq!(by_admin.body["community"]["name"], "Admin Edit");
    assert_eq!(by_admin.body["community"]["role"], "admin");
    assert!(by_admin.body["community"]["invite_code"].as_str().is_some());

    // Admin B can rotate the invite code.
    let rotated = post_auth(
        &app,
        &format!("/v1/communities/{community_id}/invite/rotate"),
        json!({}),
        &b.access,
    )
    .await;
    assert_eq!(rotated.status, StatusCode::OK);
    assert_eq!(rotated.body["community"]["role"], "admin");
    let rotated_code = rotated.body["community"]["invite_code"]
        .as_str()
        .expect("new code")
        .to_owned();
    assert_ne!(rotated_code, code);
    let outsider = new_user(&app).await;
    let old_code_attempt = post_auth(
        &app,
        "/v1/communities/join",
        json!({ "invite_code": &code }),
        &outsider.access,
    )
    .await;
    assert_eq!(old_code_attempt.status, StatusCode::NOT_FOUND);

    // Admin B can create, update, and delete channels.
    let created = post_auth(
        &app,
        &format!("/v1/communities/{community_id}/channels"),
        json!({ "name": "admin-room", "kind": "text" }),
        &b.access,
    )
    .await;
    assert_eq!(created.status, StatusCode::CREATED);
    let admin_channel_id = created.body["channel"]["id"].as_str().unwrap().to_owned();
    let patched = patch_auth(
        &app,
        &format!("/v1/channels/{admin_channel_id}"),
        json!({ "topic": "managed by admin" }),
        &b.access,
    )
    .await;
    assert_eq!(patched.status, StatusCode::OK);
    assert_eq!(patched.body["channel"]["topic"], "managed by admin");
    let deleted = delete_auth(&app, &format!("/v1/channels/{admin_channel_id}"), &b.access).await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT);

    // Admin B cannot delete the community; member C cannot manage it.
    let delete_by_admin = delete_auth(&app, &uri, &b.access).await;
    assert_eq!(delete_by_admin.status, StatusCode::FORBIDDEN);
    assert_eq!(delete_by_admin.error_code(), "FORBIDDEN");
    let patch_by_member = patch_auth(&app, &uri, json!({ "name": "Nope" }), &c.access).await;
    assert_eq!(patch_by_member.status, StatusCode::FORBIDDEN);
    let channel_by_member = post_auth(
        &app,
        &format!("/v1/communities/{community_id}/channels"),
        json!({ "name": "nope", "kind": "text" }),
        &c.access,
    )
    .await;
    assert_eq!(channel_by_member.status, StatusCode::FORBIDDEN);

    // Owner deletes the community.
    let deleted_community = delete_auth(&app, &uri, &a.access).await;
    assert_eq!(deleted_community.status, StatusCode::NO_CONTENT);
    assert!(deleted_community.raw.is_empty());

    // Lists no longer include it, for every role.
    for token in [&a.access, &b.access, &c.access] {
        let list = get_with_auth(&app, "/v1/communities", Some(token)).await;
        assert_eq!(list.status, StatusCode::OK);
        assert!(
            list.body["communities"]
                .as_array()
                .unwrap()
                .iter()
                .all(|community| community["id"] != community_id.as_str())
        );
    }

    // All community-scoped routes now return 404; the old channel is gone too.
    assert_eq!(
        get_with_auth(&app, &uri, Some(&a.access)).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        get_with_auth(&app, &format!("{uri}/members"), Some(&a.access))
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        get_with_auth(&app, &format!("{uri}/channels"), Some(&a.access))
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        patch_auth(
            &app,
            &format!("/v1/channels/{general_id}"),
            json!({ "name": "ghost" }),
            &a.access
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );

    // Cascade audit: community, memberships, and channels are all gone.
    let community_uuid = Uuid::parse_str(&community_id).unwrap();
    let community_rows: i64 = sqlx::query_scalar("SELECT count(*) FROM communities WHERE id = $1")
        .bind(community_uuid)
        .fetch_one(&pool)
        .await
        .unwrap();
    let member_rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM community_members WHERE community_id = $1")
            .bind(community_uuid)
            .fetch_one(&pool)
            .await
            .unwrap();
    let channel_rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM channels WHERE community_id = $1")
            .bind(community_uuid)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((community_rows, member_rows, channel_rows), (0, 0, 0));
}

#[tokio::test]
async fn channel_ordering_crud_duplicates_permissions_and_validation() {
    let app = test_app().await;
    let a = new_user(&app).await;
    let b = new_user(&app).await;
    let c = new_user(&app).await;

    let community = create_community(&app, &a.access, "Channels Test").await;
    let community_id = community["id"].as_str().unwrap().to_owned();
    let code = community["invite_code"].as_str().unwrap().to_owned();
    join_ok(&app, &b.access, &code).await; // B: member
    let channels_uri = format!("/v1/communities/{community_id}/channels");

    // Default channels first.
    let defaults = list_channels(&app, &a.access, &community_id).await;
    assert_eq!(defaults.len(), 2);
    assert_eq!(defaults[0]["name"], "general");
    assert_eq!(defaults[0]["kind"], "text");
    assert_eq!(defaults[1]["name"], "lounge");
    assert_eq!(defaults[1]["kind"], "voice");

    // Create channels: default position = max(position in kind) + 1, or 0.
    let c1 = post_auth(
        &app,
        &channels_uri,
        json!({ "name": "  General-2 ", "kind": "text" }),
        &a.access,
    )
    .await;
    assert_eq!(c1.status, StatusCode::CREATED);
    assert_eq!(sorted_keys(&c1.body), vec!["channel"]);
    assert_channel_shape(&c1.body["channel"]);
    assert_eq!(c1.body["channel"]["name"], "general-2");
    assert_eq!(c1.body["channel"]["kind"], "text");
    assert_eq!(c1.body["channel"]["position"], 1);
    assert!(c1.body["channel"]["topic"].is_null());
    let c1_id = c1.body["channel"]["id"].as_str().unwrap().to_owned();

    let c2 = post_auth(
        &app,
        &channels_uri,
        json!({ "name": "random", "kind": "text", "topic": "hello", "position": 5 }),
        &a.access,
    )
    .await;
    assert_eq!(c2.status, StatusCode::CREATED);
    assert_eq!(c2.body["channel"]["position"], 5);
    assert_eq!(c2.body["channel"]["topic"], "hello");
    let c2_id = c2.body["channel"]["id"].as_str().unwrap().to_owned();

    let c3 = post_auth(
        &app,
        &channels_uri,
        json!({ "name": "music", "kind": "voice" }),
        &a.access,
    )
    .await;
    assert_eq!(c3.status, StatusCode::CREATED);
    assert_eq!(c3.body["channel"]["kind"], "voice");
    assert_eq!(c3.body["channel"]["position"], 1);
    let c3_id = c3.body["channel"]["id"].as_str().unwrap().to_owned();

    // Ordering: text channels first, then voice, each by position ASC.
    let ordered = list_channels(&app, &a.access, &community_id).await;
    let names: Vec<&str> = ordered
        .iter()
        .map(|channel| channel["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        vec!["general", "general-2", "random", "lounge", "music"]
    );
    let kinds: Vec<&str> = ordered
        .iter()
        .map(|channel| channel["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, vec!["text", "text", "text", "voice", "voice"]);

    // Duplicate names (case-insensitive via citext) -> 409 CONFLICT.
    for payload in [
        json!({ "name": "GENERAL", "kind": "voice" }),
        json!({ "name": "Random", "kind": "text" }),
        json!({ "name": "MUSIC", "kind": "voice" }),
    ] {
        let duplicate = post_auth(&app, &channels_uri, payload, &a.access).await;
        assert_eq!(duplicate.status, StatusCode::CONFLICT);
        assert_eq!(duplicate.error_code(), "CONFLICT");
    }

    // PATCH channel: rename, set topic, change position.
    let patched = patch_auth(
        &app,
        &format!("/v1/channels/{c1_id}"),
        json!({ "name": "  Renamed-Channel ", "topic": "new topic", "position": 3 }),
        &a.access,
    )
    .await;
    assert_eq!(patched.status, StatusCode::OK);
    assert_eq!(sorted_keys(&patched.body), vec!["channel"]);
    assert_channel_shape(&patched.body["channel"]);
    assert_eq!(patched.body["channel"]["name"], "renamed-channel");
    assert_eq!(patched.body["channel"]["topic"], "new topic");
    assert_eq!(patched.body["channel"]["position"], 3);
    assert_eq!(patched.body["channel"]["kind"], "text");
    assert_eq!(
        patched.body["channel"]["community_id"],
        community_id.as_str()
    );

    // Omitted fields stay unchanged; explicit null clears topic only.
    let partial = patch_auth(
        &app,
        &format!("/v1/channels/{c1_id}"),
        json!({ "position": 2 }),
        &a.access,
    )
    .await;
    assert_eq!(partial.status, StatusCode::OK);
    assert_eq!(partial.body["channel"]["name"], "renamed-channel");
    assert_eq!(partial.body["channel"]["topic"], "new topic");
    assert_eq!(partial.body["channel"]["position"], 2);

    let cleared = patch_auth(
        &app,
        &format!("/v1/channels/{c1_id}"),
        json!({ "topic": null }),
        &a.access,
    )
    .await;
    assert_eq!(cleared.status, StatusCode::OK);
    assert_eq!(cleared.body["channel"]["name"], "renamed-channel");
    assert!(cleared.body["channel"]["topic"].is_null());
    assert_eq!(cleared.body["channel"]["position"], 2);

    // Duplicate rename -> 409; invalid updates -> 400.
    let duplicate_rename = patch_auth(
        &app,
        &format!("/v1/channels/{c2_id}"),
        json!({ "name": "GENERAL" }),
        &a.access,
    )
    .await;
    assert_eq!(duplicate_rename.status, StatusCode::CONFLICT);
    assert_eq!(duplicate_rename.error_code(), "CONFLICT");

    let bad_updates = [
        json!({ "name": "" }),
        json!({ "name": "   " }),
        json!({ "name": "bad name" }),
        json!({ "name": "bad.name" }),
        json!({ "name": "x".repeat(33) }),
        json!({ "topic": "t".repeat(257) }),
        json!({ "position": -1 }),
        json!({ "position": 1001 }),
    ];
    for payload in bad_updates {
        let response = patch_auth(&app, &format!("/v1/channels/{c2_id}"), payload, &a.access).await;
        assert_eq!(response.status, StatusCode::BAD_REQUEST);
        assert_eq!(response.error_code(), "BAD_REQUEST");
    }

    // Member B cannot manage channels (403); non-member C gets 404.
    let member_patch = patch_auth(
        &app,
        &format!("/v1/channels/{c2_id}"),
        json!({ "name": "member-edit" }),
        &b.access,
    )
    .await;
    assert_eq!(member_patch.status, StatusCode::FORBIDDEN);
    let member_delete = delete_auth(&app, &format!("/v1/channels/{c2_id}"), &b.access).await;
    assert_eq!(member_delete.status, StatusCode::FORBIDDEN);
    let outsider_patch = patch_auth(
        &app,
        &format!("/v1/channels/{c2_id}"),
        json!({ "name": "outsider-edit" }),
        &c.access,
    )
    .await;
    assert_eq!(outsider_patch.status, StatusCode::NOT_FOUND);
    let outsider_delete = delete_auth(&app, &format!("/v1/channels/{c2_id}"), &c.access).await;
    assert_eq!(outsider_delete.status, StatusCode::NOT_FOUND);

    // Delete channel: disappears from listings; further mutations -> 404.
    let deleted = delete_auth(&app, &format!("/v1/channels/{c3_id}"), &a.access).await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT);
    assert!(deleted.raw.is_empty());
    let after_delete = list_channels(&app, &a.access, &community_id).await;
    let names_after: Vec<&str> = after_delete
        .iter()
        .map(|channel| channel["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names_after,
        vec!["general", "renamed-channel", "random", "lounge"]
    );
    assert_eq!(
        patch_auth(
            &app,
            &format!("/v1/channels/{c3_id}"),
            json!({ "name": "ghost" }),
            &a.access
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        delete_auth(&app, &format!("/v1/channels/{c3_id}"), &a.access)
            .await
            .status,
        StatusCode::NOT_FOUND
    );

    // Path ID errors.
    let invalid_channel = patch_auth(
        &app,
        "/v1/channels/not-a-uuid",
        json!({ "name": "x" }),
        &a.access,
    )
    .await;
    assert_eq!(invalid_channel.status, StatusCode::BAD_REQUEST);
    assert_eq!(invalid_channel.error_code(), "BAD_REQUEST");
    assert_eq!(invalid_channel.error_message(), "Invalid channel ID");
    let unknown_channel =
        delete_auth(&app, &format!("/v1/channels/{}", Uuid::now_v7()), &a.access).await;
    assert_eq!(unknown_channel.status, StatusCode::NOT_FOUND);
    assert_eq!(unknown_channel.error_code(), "NOT_FOUND");

    // Validation / default-position edges in a separate community.
    let edge = create_community(&app, &a.access, "Channel Edges").await;
    let edge_id = edge["id"].as_str().unwrap().to_owned();
    let edge_uri = format!("/v1/communities/{edge_id}/channels");

    for payload in [
        json!({ "name": "", "kind": "text" }),
        json!({ "name": "   ", "kind": "text" }),
        json!({ "name": "x".repeat(33), "kind": "text" }),
        json!({ "name": "bad name", "kind": "text" }),
        json!({ "name": "bad.name", "kind": "text" }),
        json!({ "name": "bad!", "kind": "text" }),
        json!({ "name": "ok", "kind": "video" }),
        json!({ "name": "ok" }),
        json!({ "kind": "text" }),
        json!({ "name": "ok", "kind": "text", "topic": "t".repeat(257) }),
        json!({ "name": "ok", "kind": "text", "position": -1 }),
        json!({ "name": "ok", "kind": "text", "position": 1001 }),
    ] {
        let response = post_auth(&app, &edge_uri, payload, &a.access).await;
        assert_eq!(response.status, StatusCode::BAD_REQUEST);
        assert_eq!(response.error_code(), "BAD_REQUEST");
    }

    // Boundaries: 32-char name, 256-char topic, position 1000 accepted.
    let max_channel = post_auth(
        &app,
        &edge_uri,
        json!({
            "name": format!("  {}  ", "A".repeat(32)),
            "kind": "text",
            "topic": "t".repeat(256),
            "position": 1000,
        }),
        &a.access,
    )
    .await;
    assert_eq!(max_channel.status, StatusCode::CREATED);
    assert_eq!(max_channel.body["channel"]["name"], "a".repeat(32));
    assert_eq!(max_channel.body["channel"]["topic"], "t".repeat(256));
    assert_eq!(max_channel.body["channel"]["position"], 1000);

    // Default position would be 1001 -> 400.
    let overflow = post_auth(
        &app,
        &edge_uri,
        json!({ "name": "overflow", "kind": "text" }),
        &a.access,
    )
    .await;
    assert_eq!(overflow.status, StatusCode::BAD_REQUEST);
    assert_eq!(overflow.error_code(), "BAD_REQUEST");
}

#[tokio::test]
async fn member_role_rules_leave_kick_and_ownership_transfer() {
    let app = test_app().await;
    let pool = pool().await;
    let a = new_user(&app).await;
    let b = new_user(&app).await;
    let c = new_user(&app).await;
    let d = new_user(&app).await;

    let community = create_community(&app, &a.access, "Role Rules").await;
    let community_id = community["id"].as_str().unwrap().to_owned();
    let code = community["invite_code"].as_str().unwrap().to_owned();
    join_ok(&app, &b.access, &code).await;
    join_ok(&app, &c.access, &code).await;
    join_ok(&app, &d.access, &code).await;

    let member_uri = |user_id: &str| format!("/v1/communities/{community_id}/members/{user_id}");
    let set_role = |token: String, target: String, role: &'static str| {
        let app = app.clone();
        let uri = member_uri(&target);
        async move { patch_auth(&app, &uri, json!({ "role": role }), &token).await }
    };

    // A regular member cannot change roles (403).
    let member_change = set_role(c.access.clone(), c.id.clone(), "admin").await;
    assert_eq!(member_change.status, StatusCode::FORBIDDEN);
    assert_eq!(member_change.error_code(), "FORBIDDEN");

    // Owner promotes B to admin.
    let promoted = set_role(a.access.clone(), b.id.clone(), "admin").await;
    assert_eq!(promoted.status, StatusCode::OK);
    assert_eq!(sorted_keys(&promoted.body), vec!["member"]);
    assert_member_shape(&promoted.body["member"]);
    assert_eq!(promoted.body["member"]["user"]["id"], b.id.as_str());
    assert_eq!(promoted.body["member"]["role"], "admin");

    // Admin B cannot modify the owner (even to owner) or change own role.
    assert_eq!(
        set_role(b.access.clone(), a.id.clone(), "member")
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        set_role(b.access.clone(), a.id.clone(), "owner")
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        set_role(b.access.clone(), b.id.clone(), "member")
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    // Admin self same-role is a 200 no-op.
    let self_noop = set_role(b.access.clone(), b.id.clone(), "admin").await;
    assert_eq!(self_noop.status, StatusCode::OK);
    assert_eq!(self_noop.body["member"]["role"], "admin");

    // Admin B cannot assign owner; can set admin/member on non-owner targets.
    assert_eq!(
        set_role(b.access.clone(), c.id.clone(), "owner")
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    let c_admin = set_role(b.access.clone(), c.id.clone(), "admin").await;
    assert_eq!(c_admin.status, StatusCode::OK);
    assert_eq!(c_admin.body["member"]["role"], "admin");
    let c_member = set_role(b.access.clone(), c.id.clone(), "member").await;
    assert_eq!(c_member.status, StatusCode::OK);
    assert_eq!(c_member.body["member"]["role"], "member");
    // Admin B may also demote another admin (D promoted by owner below).
    let d_admin_by_owner = set_role(a.access.clone(), d.id.clone(), "admin").await;
    assert_eq!(d_admin_by_owner.status, StatusCode::OK);
    assert_eq!(d_admin_by_owner.body["member"]["role"], "admin");
    let d_member_by_admin = set_role(b.access.clone(), d.id.clone(), "member").await;
    assert_eq!(d_member_by_admin.status, StatusCode::OK);
    assert_eq!(d_member_by_admin.body["member"]["role"], "member");

    // Target not a member -> 404 for owner and admin.
    let ghost = Uuid::now_v7().to_string();
    assert_eq!(
        set_role(a.access.clone(), ghost.clone(), "admin")
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        set_role(b.access.clone(), ghost, "admin").await.status,
        StatusCode::NOT_FOUND
    );

    // Owner cannot change their own role directly (400), but same role no-op.
    for role in ["admin", "member"] {
        let self_change = set_role(a.access.clone(), a.id.clone(), role).await;
        assert_eq!(self_change.status, StatusCode::BAD_REQUEST);
        assert_eq!(self_change.error_code(), "BAD_REQUEST");
    }
    let owner_noop = set_role(a.access.clone(), a.id.clone(), "owner").await;
    assert_eq!(owner_noop.status, StatusCode::OK);
    assert_eq!(owner_noop.body["member"]["role"], "owner");

    // Owner may set admin/member on non-owner members.
    let d_promoted = set_role(a.access.clone(), d.id.clone(), "admin").await;
    assert_eq!(d_promoted.status, StatusCode::OK);
    assert_eq!(d_promoted.body["member"]["role"], "admin");
    let d_demoted = set_role(a.access.clone(), d.id.clone(), "member").await;
    assert_eq!(d_demoted.status, StatusCode::OK);
    assert_eq!(d_demoted.body["member"]["role"], "member");

    // Bad role payloads / invalid UUID path -> 400.
    let bad_role = patch_auth(
        &app,
        &member_uri(&b.id),
        json!({ "role": "superadmin" }),
        &a.access,
    )
    .await;
    assert_eq!(bad_role.status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_role.error_code(), "BAD_REQUEST");
    let missing_role = patch_auth(&app, &member_uri(&b.id), json!({}), &a.access).await;
    assert_eq!(missing_role.status, StatusCode::BAD_REQUEST);
    let invalid_user_path = patch_auth(
        &app,
        &format!("/v1/communities/{community_id}/members/not-a-uuid"),
        json!({ "role": "admin" }),
        &a.access,
    )
    .await;
    assert_eq!(invalid_user_path.status, StatusCode::BAD_REQUEST);
    assert_eq!(invalid_user_path.error_message(), "Invalid user ID");

    // ---- Leaving and kicking ----
    // Owner cannot leave.
    let owner_leave = delete_auth(&app, &member_uri(&a.id), &a.access).await;
    assert_eq!(owner_leave.status, StatusCode::BAD_REQUEST);
    assert_eq!(owner_leave.error_code(), "BAD_REQUEST");
    assert_eq!(
        owner_leave.error_message(),
        "Owner cannot leave; transfer ownership or delete the community"
    );

    // Member D cannot kick others.
    let member_kick = delete_auth(&app, &member_uri(&a.id), &d.access).await;
    assert_eq!(member_kick.status, StatusCode::FORBIDDEN);

    // Admin B kicks member C (allowed); C loses access.
    let admin_kick_member = delete_auth(&app, &member_uri(&c.id), &b.access).await;
    assert_eq!(admin_kick_member.status, StatusCode::NO_CONTENT);
    assert!(admin_kick_member.raw.is_empty());
    assert_eq!(
        get_with_auth(
            &app,
            &format!("/v1/communities/{community_id}"),
            Some(&c.access)
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );

    // Admin B cannot kick the owner.
    let admin_kick_owner = delete_auth(&app, &member_uri(&a.id), &b.access).await;
    assert_eq!(admin_kick_owner.status, StatusCode::FORBIDDEN);

    // Admin B cannot kick another admin.
    let d_promoted_again = set_role(a.access.clone(), d.id.clone(), "admin").await;
    assert_eq!(d_promoted_again.status, StatusCode::OK);
    let admin_kick_admin = delete_auth(&app, &member_uri(&d.id), &b.access).await;
    assert_eq!(admin_kick_admin.status, StatusCode::FORBIDDEN);
    // Owner A can kick admin D.
    let owner_kick_admin = delete_auth(&app, &member_uri(&d.id), &a.access).await;
    assert_eq!(owner_kick_admin.status, StatusCode::NO_CONTENT);
    assert_eq!(
        get_with_auth(
            &app,
            &format!("/v1/communities/{community_id}"),
            Some(&d.access)
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );

    // D rejoins as member and leaves on their own (member self-leave allowed).
    join_ok(&app, &d.access, &code).await;
    let d_leave = delete_auth(&app, &member_uri(&d.id), &d.access).await;
    assert_eq!(d_leave.status, StatusCode::NO_CONTENT);
    assert_eq!(
        get_with_auth(
            &app,
            &format!("/v1/communities/{community_id}"),
            Some(&d.access)
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );

    // Admin B leaves on their own (admin self-leave allowed), then rejoins.
    let b_leave = delete_auth(&app, &member_uri(&b.id), &b.access).await;
    assert_eq!(b_leave.status, StatusCode::NO_CONTENT);
    assert_eq!(
        get_with_auth(
            &app,
            &format!("/v1/communities/{community_id}"),
            Some(&b.access)
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    let rejoined = join_ok(&app, &b.access, &code).await;
    assert_eq!(rejoined["role"], "member");
    assert_eq!(
        set_role(a.access.clone(), b.id.clone(), "admin")
            .await
            .status,
        StatusCode::OK
    );

    // Owner A kicks admin B (allowed).
    let owner_kick_admin_b = delete_auth(&app, &member_uri(&b.id), &a.access).await;
    assert_eq!(owner_kick_admin_b.status, StatusCode::NO_CONTENT);
    assert_eq!(
        get_with_auth(
            &app,
            &format!("/v1/communities/{community_id}"),
            Some(&b.access)
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );

    // B rejoins as member, then A transfers ownership to B.
    join_ok(&app, &b.access, &code).await;
    let transfer = set_role(a.access.clone(), b.id.clone(), "owner").await;
    assert_eq!(transfer.status, StatusCode::OK);
    assert_eq!(transfer.body["member"]["user"]["id"], b.id.as_str());
    assert_eq!(transfer.body["member"]["role"], "owner");

    // A is now admin; B is owner; communities.owner_id updated.
    let members = list_members(&app, &b.access, &community_id).await;
    assert_eq!(members.len(), 2);
    assert_eq!(role_of(&members, &a.id).as_deref(), Some("admin"));
    assert_eq!(role_of(&members, &b.id).as_deref(), Some("owner"));

    let view_a = get_with_auth(
        &app,
        &format!("/v1/communities/{community_id}"),
        Some(&a.access),
    )
    .await;
    assert_eq!(view_a.status, StatusCode::OK);
    assert_eq!(view_a.body["community"]["role"], "admin");
    assert!(view_a.body["community"]["invite_code"].as_str().is_some());
    assert_eq!(view_a.body["community"]["owner_id"], b.id.as_str());

    let view_b = get_with_auth(
        &app,
        &format!("/v1/communities/{community_id}"),
        Some(&b.access),
    )
    .await;
    assert_eq!(view_b.status, StatusCode::OK);
    assert_eq!(view_b.body["community"]["role"], "owner");
    assert!(view_b.body["community"]["invite_code"].as_str().is_some());
    assert_eq!(view_b.body["community"]["owner_id"], b.id.as_str());

    let community_uuid = Uuid::parse_str(&community_id).unwrap();
    let owner_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM community_members WHERE community_id = $1 AND role = 'owner'",
    )
    .bind(community_uuid)
    .fetch_one(&pool)
    .await
    .unwrap();
    let db_owner: Uuid = sqlx::query_scalar("SELECT owner_id FROM communities WHERE id = $1")
        .bind(community_uuid)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(owner_rows, 1);
    assert_eq!(db_owner.to_string(), b.id);

    // Old owner (now admin) cannot assign owner or modify the new owner.
    // D rejoins as a member target first.
    join_ok(&app, &d.access, &code).await;
    let admin_assign_owner = set_role(a.access.clone(), d.id.clone(), "owner").await;
    assert_eq!(admin_assign_owner.status, StatusCode::FORBIDDEN);
    let admin_modify_owner = set_role(a.access.clone(), b.id.clone(), "member").await;
    assert_eq!(admin_modify_owner.status, StatusCode::FORBIDDEN);

    // New owner B cannot leave either.
    let new_owner_leave = delete_auth(&app, &member_uri(&b.id), &b.access).await;
    assert_eq!(new_owner_leave.status, StatusCode::BAD_REQUEST);
    assert_eq!(
        new_owner_leave.error_message(),
        "Owner cannot leave; transfer ownership or delete the community"
    );

    // Admin A leaves on their own; community still has owner B and member D.
    let a_leave = delete_auth(&app, &member_uri(&a.id), &a.access).await;
    assert_eq!(a_leave.status, StatusCode::NO_CONTENT);
    let members_after = list_members(&app, &b.access, &community_id).await;
    assert_eq!(members_after.len(), 2);
    assert_eq!(role_of(&members_after, &b.id).as_deref(), Some("owner"));
    assert_eq!(role_of(&members_after, &d.id).as_deref(), Some("member"));
    assert!(role_of(&members_after, &a.id).is_none());

    // Owner B kicks member D.
    let owner_kick_member = delete_auth(&app, &member_uri(&d.id), &b.access).await;
    assert_eq!(owner_kick_member.status, StatusCode::NO_CONTENT);
    let final_members = list_members(&app, &b.access, &community_id).await;
    assert_eq!(final_members.len(), 1);
    assert_eq!(role_of(&final_members, &b.id).as_deref(), Some("owner"));
}

#[tokio::test]
async fn concurrent_duplicate_channel_creation_yields_one_created_one_conflict() {
    let app = test_app().await;
    let a = new_user(&app).await;
    let community = create_community(&app, &a.access, "Channel Race").await;
    let community_id = community["id"].as_str().unwrap().to_owned();
    let uri = format!("/v1/communities/{community_id}/channels");

    let (first, second) = tokio::join!(
        post_auth(
            &app,
            &uri,
            json!({ "name": "Race", "kind": "text" }),
            &a.access
        ),
        post_auth(
            &app,
            &uri,
            json!({ "name": "race", "kind": "text" }),
            &a.access
        ),
    );

    let created = [first.status, second.status]
        .iter()
        .filter(|status| **status == StatusCode::CREATED)
        .count();
    let conflicts = [first.status, second.status]
        .iter()
        .filter(|status| **status == StatusCode::CONFLICT)
        .count();
    assert_eq!(created, 1, "exactly one channel creation must succeed");
    assert_eq!(conflicts, 1, "the duplicate creation must conflict");
    let conflict = if first.status == StatusCode::CONFLICT {
        &first
    } else {
        &second
    };
    assert_eq!(conflict.error_code(), "CONFLICT");

    let channels = list_channels(&app, &a.access, &community_id).await;
    assert_eq!(channels.len(), 3, "general + lounge + one race channel");
    let race_channels: Vec<&Value> = channels
        .iter()
        .filter(|channel| channel["name"] == "race")
        .collect();
    assert_eq!(race_channels.len(), 1);
    assert_eq!(race_channels[0]["kind"], "text");
}

#[tokio::test]
async fn concurrent_join_by_same_user_yields_one_success_one_conflict() {
    let app = test_app().await;
    let a = new_user(&app).await;
    let b = new_user(&app).await;
    let community = create_community(&app, &a.access, "Join Race").await;
    let community_id = community["id"].as_str().unwrap().to_owned();
    let code = community["invite_code"].as_str().unwrap().to_owned();

    let body = json!({ "invite_code": &code });
    let (first, second) = tokio::join!(
        post_auth(&app, "/v1/communities/join", body.clone(), &b.access),
        post_auth(&app, "/v1/communities/join", body, &b.access),
    );

    let ok_count = [first.status, second.status]
        .iter()
        .filter(|status| **status == StatusCode::OK)
        .count();
    let conflict_count = [first.status, second.status]
        .iter()
        .filter(|status| **status == StatusCode::CONFLICT)
        .count();
    assert_eq!(ok_count, 1, "exactly one concurrent join must succeed");
    assert_eq!(conflict_count, 1, "the duplicate join must conflict");
    let conflict = if first.status == StatusCode::CONFLICT {
        &first
    } else {
        &second
    };
    assert_eq!(conflict.error_code(), "CONFLICT");
    assert_eq!(conflict.error_message(), "Already a member");

    let members = list_members(&app, &a.access, &community_id).await;
    assert_eq!(members.len(), 2);
    assert_eq!(role_of(&members, &a.id).as_deref(), Some("owner"));
    assert_eq!(role_of(&members, &b.id).as_deref(), Some("member"));
}

#[tokio::test]
async fn join_rate_limit_returns_429_with_retry_after() {
    let app = test_app_with(|config| {
        config.rate_limits.join_per_ip = RateLimitConfig::new(2, 300);
    })
    .await;
    let a = new_user(&app).await;
    let b = new_user(&app).await;
    let community = create_community(&app, &a.access, "Join Limit").await;
    let code = community["invite_code"].as_str().unwrap().to_owned();

    // Two invalid-code attempts consume the join bucket.
    for _ in 0..2 {
        let response = post_auth(
            &app,
            "/v1/communities/join",
            json!({ "invite_code": "WRONG234" }),
            &b.access,
        )
        .await;
        assert_eq!(response.status, StatusCode::NOT_FOUND);
        assert_eq!(response.error_message(), "Invalid invite code");
    }

    // Third attempt from the same IP is limited even with the valid code.
    let limited = post_auth(
        &app,
        "/v1/communities/join",
        json!({ "invite_code": &code }),
        &b.access,
    )
    .await;
    assert_eq!(limited.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(limited.error_code(), "TOO_MANY_REQUESTS");
    assert_retry_after(&limited, 300);

    // Another IP has its own bucket and can join with the valid code.
    let other_ip = SocketAddr::from(([10, 0, 0, 4], 40_000));
    let other = send_with(
        &app,
        build_request(
            Method::POST,
            "/v1/communities/join",
            Some(json!({ "invite_code": &code })),
            Some(&b.access),
            other_ip,
        ),
    )
    .await;
    assert_eq!(other.status, StatusCode::OK);
    assert_eq!(other.body["community"]["role"], "member");
}

#[tokio::test]
async fn validation_path_errors_bad_enums_and_tokenless_matrix() {
    let app = test_app().await;
    let a = new_user(&app).await;
    let any_community = Uuid::now_v7();
    let any_user = Uuid::now_v7();
    let any_channel = Uuid::now_v7();

    // Tokenless requests across every Phase 2 route -> 401 UNAUTHORIZED.
    let tokenless_cases: Vec<(Method, String, Option<Value>)> = vec![
        (Method::GET, "/v1/communities".to_owned(), None),
        (
            Method::POST,
            "/v1/communities".to_owned(),
            Some(json!({ "name": "Nope" })),
        ),
        (
            Method::GET,
            format!("/v1/communities/{any_community}"),
            None,
        ),
        (
            Method::PATCH,
            format!("/v1/communities/{any_community}"),
            Some(json!({ "name": "Nope" })),
        ),
        (
            Method::DELETE,
            format!("/v1/communities/{any_community}"),
            None,
        ),
        (
            Method::POST,
            "/v1/communities/join".to_owned(),
            Some(json!({ "invite_code": "ABCD2345" })),
        ),
        (
            Method::POST,
            format!("/v1/communities/{any_community}/invite/rotate"),
            None,
        ),
        (
            Method::GET,
            format!("/v1/communities/{any_community}/members"),
            None,
        ),
        (
            Method::PATCH,
            format!("/v1/communities/{any_community}/members/{any_user}"),
            Some(json!({ "role": "admin" })),
        ),
        (
            Method::DELETE,
            format!("/v1/communities/{any_community}/members/{any_user}"),
            None,
        ),
        (
            Method::GET,
            format!("/v1/communities/{any_community}/channels"),
            None,
        ),
        (
            Method::POST,
            format!("/v1/communities/{any_community}/channels"),
            Some(json!({ "name": "room", "kind": "text" })),
        ),
        (
            Method::PATCH,
            format!("/v1/channels/{any_channel}"),
            Some(json!({ "name": "room" })),
        ),
        (Method::DELETE, format!("/v1/channels/{any_channel}"), None),
    ];
    for (method, uri, body) in tokenless_cases {
        let response = send_with(
            &app,
            build_request(method.clone(), &uri, body, None, default_ip()),
        )
        .await;
        assert_eq!(
            response.status,
            StatusCode::UNAUTHORIZED,
            "{method} {uri} must require auth"
        );
        assert_eq!(response.error_code(), "UNAUTHORIZED");
    }

    // Malformed UUID path params -> 400 BAD_REQUEST with specific messages.
    let bad_id_cases: Vec<(Method, String, Option<Value>, &str)> = vec![
        (
            Method::GET,
            "/v1/communities/not-a-uuid".to_owned(),
            None,
            "Invalid community ID",
        ),
        (
            Method::PATCH,
            "/v1/communities/not-a-uuid".to_owned(),
            Some(json!({})),
            "Invalid community ID",
        ),
        (
            Method::DELETE,
            "/v1/communities/not-a-uuid".to_owned(),
            None,
            "Invalid community ID",
        ),
        (
            Method::POST,
            "/v1/communities/not-a-uuid/invite/rotate".to_owned(),
            None,
            "Invalid community ID",
        ),
        (
            Method::GET,
            "/v1/communities/not-a-uuid/members".to_owned(),
            None,
            "Invalid community ID",
        ),
        (
            Method::PATCH,
            format!("/v1/communities/not-a-uuid/members/{any_user}"),
            Some(json!({ "role": "admin" })),
            "Invalid community ID",
        ),
        (
            Method::DELETE,
            format!("/v1/communities/not-a-uuid/members/{any_user}"),
            None,
            "Invalid community ID",
        ),
        (
            Method::GET,
            "/v1/communities/not-a-uuid/channels".to_owned(),
            None,
            "Invalid community ID",
        ),
        (
            Method::POST,
            "/v1/communities/not-a-uuid/channels".to_owned(),
            Some(json!({ "name": "room", "kind": "text" })),
            "Invalid community ID",
        ),
        (
            Method::PATCH,
            format!("/v1/communities/{any_community}/members/not-a-uuid"),
            Some(json!({ "role": "admin" })),
            "Invalid user ID",
        ),
        (
            Method::DELETE,
            format!("/v1/communities/{any_community}/members/not-a-uuid"),
            None,
            "Invalid user ID",
        ),
        (
            Method::PATCH,
            "/v1/channels/not-a-uuid".to_owned(),
            Some(json!({})),
            "Invalid channel ID",
        ),
        (
            Method::DELETE,
            "/v1/channels/not-a-uuid".to_owned(),
            None,
            "Invalid channel ID",
        ),
    ];
    for (method, uri, body, expected_message) in bad_id_cases {
        let response = send_with(
            &app,
            build_request(method.clone(), &uri, body, Some(&a.access), default_ip()),
        )
        .await;
        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "{method} {uri} should reject malformed UUID"
        );
        assert_eq!(response.error_code(), "BAD_REQUEST");
        assert_eq!(response.error_message(), expected_message);
    }

    // Create community validation edges.
    let bad_creates = [
        json!({}),
        json!({ "name": "" }),
        json!({ "name": "   " }),
        json!({ "name": "x".repeat(65) }),
        json!({ "name": "ok", "description": "d".repeat(513) }),
        json!({ "name": "ok", "icon_url": "ftp://example.com/i.png" }),
        json!({ "name": "ok", "icon_url": "javascript:alert(1)" }),
        json!({ "name": "ok", "icon_url": format!("https://example.com/{}", "a".repeat(512)) }),
    ];
    for payload in bad_creates {
        let response = post_auth(&app, "/v1/communities", payload, &a.access).await;
        assert_eq!(response.status, StatusCode::BAD_REQUEST);
        assert_eq!(response.error_code(), "BAD_REQUEST");
    }

    // Malformed JSON still uses the 400 envelope.
    let mut malformed = Request::builder()
        .method(Method::POST)
        .uri("/v1/communities")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::AUTHORIZATION, format!("Bearer {}", a.access))
        .body(Body::from("{"))
        .expect("request builds");
    malformed.extensions_mut().insert(ConnectInfo(default_ip()));
    let malformed = send_with(&app, malformed).await;
    assert_eq!(malformed.status, StatusCode::BAD_REQUEST);
    assert_eq!(malformed.error_code(), "BAD_REQUEST");

    // Exact upper boundaries accepted.
    let boundary = post_auth(
        &app,
        "/v1/communities",
        json!({
            "name": format!("  {}  ", "x".repeat(64)),
            "description": "d".repeat(512),
        }),
        &a.access,
    )
    .await;
    assert_eq!(boundary.status, StatusCode::CREATED);
    assert_eq!(boundary.body["community"]["name"], "x".repeat(64));
    assert_eq!(boundary.body["community"]["description"], "d".repeat(512));
    assert!(boundary.body["community"]["invite_code"].as_str().is_some());

    // Enum validation errors on an existing community (bad role / bad kind).
    let community = create_community(&app, &a.access, "Enum Checks").await;
    let community_id = community["id"].as_str().unwrap().to_owned();
    let member_uri = format!("/v1/communities/{community_id}/members/{}", a.id);
    let bad_role = patch_auth(
        &app,
        &member_uri,
        json!({ "role": "superadmin" }),
        &a.access,
    )
    .await;
    assert_eq!(bad_role.status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_role.error_code(), "BAD_REQUEST");
    let missing_role = patch_auth(&app, &member_uri, json!({}), &a.access).await;
    assert_eq!(missing_role.status, StatusCode::BAD_REQUEST);
    let null_role = patch_auth(&app, &member_uri, json!({ "role": null }), &a.access).await;
    assert_eq!(null_role.status, StatusCode::BAD_REQUEST);
    let channel_uri = format!("/v1/communities/{community_id}/channels");
    for payload in [
        json!({ "name": "room", "kind": "video" }),
        json!({ "name": "room" }),
    ] {
        let response = post_auth(&app, &channel_uri, payload, &a.access).await;
        assert_eq!(response.status, StatusCode::BAD_REQUEST);
        assert_eq!(response.error_code(), "BAD_REQUEST");
    }

    // Unknown resources return 404.
    let unknown_member = patch_auth(
        &app,
        &format!("/v1/communities/{community_id}/members/{}", Uuid::now_v7()),
        json!({ "role": "admin" }),
        &a.access,
    )
    .await;
    assert_eq!(unknown_member.status, StatusCode::NOT_FOUND);
    assert_eq!(unknown_member.error_code(), "NOT_FOUND");
    assert_eq!(unknown_member.error_message(), "Member not found");
    let unknown_community = get_with_auth(
        &app,
        &format!("/v1/communities/{}", Uuid::now_v7()),
        Some(&a.access),
    )
    .await;
    assert_eq!(unknown_community.status, StatusCode::NOT_FOUND);
    assert_eq!(unknown_community.error_code(), "NOT_FOUND");
    let unknown_community_delete = delete_auth(
        &app,
        &format!("/v1/communities/{}", Uuid::now_v7()),
        &a.access,
    )
    .await;
    assert_eq!(unknown_community_delete.status, StatusCode::NOT_FOUND);
    let _ = any_user;
    let _ = any_channel;
}
