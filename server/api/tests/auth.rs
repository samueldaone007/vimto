//! DB-backed integration tests for Phase 1 auth, sessions, profiles, and rate
//! limits.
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
    http::{HeaderMap, HeaderValue, Method, Request, StatusCode, header},
};
use chrono::{DateTime, Utc};
use http_body_util::BodyExt;
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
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
use vimto_auth::tokens::{encode_access_token, hash_refresh_token};

const TEST_REGISTRATION_CODE: &str = "test-registration-code-123";
const TEST_JWT_SECRET: &str = "test-jwt-secret-that-is-at-least-32-bytes-long";
const TEST_LIVEKIT_URL: &str = "ws://127.0.0.1:7880";
const TEST_LIVEKIT_API_KEY: &str = "devkey";
const TEST_LIVEKIT_API_SECRET: &str = "vimto_dev_livekit_secret_0123456789abcdef";
const TEST_PASSWORD: &str = "correct-horse-battery";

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

#[allow(clippy::too_many_arguments)]
fn build_request(
    method: Method,
    uri: &str,
    body: Option<Value>,
    bearer: Option<&str>,
    user_agent: Option<&str>,
    ip: SocketAddr,
) -> Request<Body> {
    let mut builder = Request::builder().method(method).uri(uri);
    if body.is_some() {
        builder = builder.header(header::CONTENT_TYPE, "application/json");
    }
    if let Some(token) = bearer {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    if let Some(user_agent) = user_agent {
        builder = builder.header(header::USER_AGENT, user_agent);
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
        build_request(Method::POST, uri, Some(body), None, None, default_ip()),
    )
    .await
}

async fn post_auth(app: &Router, uri: &str, body: Value, token: &str) -> TestResponse {
    send_with(
        app,
        build_request(
            Method::POST,
            uri,
            Some(body),
            Some(token),
            None,
            default_ip(),
        ),
    )
    .await
}

async fn get_with_auth(app: &Router, uri: &str, token: Option<&str>) -> TestResponse {
    send_with(
        app,
        build_request(Method::GET, uri, None, token, None, default_ip()),
    )
    .await
}

async fn patch_auth(app: &Router, uri: &str, body: Value, token: &str) -> TestResponse {
    send_with(
        app,
        build_request(
            Method::PATCH,
            uri,
            Some(body),
            Some(token),
            None,
            default_ip(),
        ),
    )
    .await
}

async fn get_with_authorization(app: &Router, uri: &str, authorization: &str) -> TestResponse {
    let mut request = Request::builder()
        .method(Method::GET)
        .uri(uri)
        .header(header::AUTHORIZATION, authorization)
        .body(Body::empty())
        .expect("request should build");
    request.extensions_mut().insert(ConnectInfo(default_ip()));
    send_with(app, request).await
}

fn register_payload(username: &str) -> Value {
    json!({
        "username": username,
        "display_name": "Ada Lovelace",
        "password": TEST_PASSWORD,
        "registration_code": TEST_REGISTRATION_CODE,
    })
}

async fn register_ok(app: &Router, username: &str, password: &str) -> Value {
    let response = post_json(
        app,
        "/v1/auth/register",
        json!({
            "username": username,
            "display_name": "Ada Lovelace",
            "password": password,
            "registration_code": TEST_REGISTRATION_CODE,
        }),
    )
    .await;
    assert_eq!(
        response.status,
        StatusCode::CREATED,
        "register failed: {}",
        String::from_utf8_lossy(&response.raw)
    );
    response.body["user"].clone()
}

async fn login_ok(app: &Router, username: &str, password: &str) -> Value {
    let response = post_json(
        app,
        "/v1/auth/login",
        json!({ "username": username, "password": password }),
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
    let text = user.to_string();
    assert!(!text.contains("password"));
    assert!(!text.contains("$argon2"));
}

fn assert_token_response_shape(body: &Value) {
    assert_eq!(
        sorted_keys(body),
        vec![
            "access_token",
            "expires_in",
            "refresh_token",
            "token_type",
            "user"
        ]
    );
    assert_eq!(body["token_type"], "Bearer");
    assert_public_user_shape(&body["user"]);
}

#[tokio::test]
async fn register_login_refresh_reuse_revokes_family_and_logout_revokes_session() {
    let app = test_app().await;
    let pool = pool().await;
    let username = unique_username();

    // Register: username normalized (trim + lowercase), display name trimmed.
    let register = post_json(
        &app,
        "/v1/auth/register",
        json!({
            "username": format!("  {}  ", username.to_uppercase()),
            "display_name": "  Ada Lovelace  ",
            "password": TEST_PASSWORD,
            // Uppercased + padded like the desktop client; should still match.
            "registration_code": format!("  {}  ", TEST_REGISTRATION_CODE.to_uppercase()),
        }),
    )
    .await;
    assert_eq!(register.status, StatusCode::CREATED);
    assert_eq!(register.body["user"]["username"], username.as_str());
    assert_eq!(register.body["user"]["display_name"], "Ada Lovelace");
    assert!(register.body["user"]["avatar_url"].is_null());
    assert!(register.body["user"]["bio"].is_null());
    assert_public_user_shape(&register.body["user"]);
    assert_eq!(sorted_keys(&register.body), vec!["user"]);
    assert!(
        register
            .headers
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.starts_with("application/json"))
    );
    let user_id = register.body["user"]["id"]
        .as_str()
        .expect("user id")
        .to_owned();

    // Login with differing casing/whitespace and a User-Agent.
    let login = send_with(
        &app,
        build_request(
            Method::POST,
            "/v1/auth/login",
            Some(json!({
                "username": format!("  {}  ", username.to_uppercase()),
                "password": TEST_PASSWORD,
            })),
            None,
            Some("vimto-test-agent/1.0"),
            default_ip(),
        ),
    )
    .await;
    assert_eq!(login.status, StatusCode::OK);
    assert_token_response_shape(&login.body);
    assert_eq!(login.body["expires_in"], 900);
    assert_eq!(login.body["user"]["id"], user_id.as_str());
    assert!(!login.body["access_token"].as_str().unwrap().is_empty());
    let access1 = login.body["access_token"].as_str().unwrap().to_owned();
    let refresh1 = login.body["refresh_token"].as_str().unwrap().to_owned();

    // User-Agent was stored on the initial refresh-token row.
    let stored_agent: Option<String> =
        sqlx::query_scalar("SELECT user_agent FROM refresh_tokens WHERE token_hash = $1")
            .bind(hash_refresh_token(&refresh1).to_vec())
            .fetch_one(&pool)
            .await
            .expect("refresh row should exist");
    assert_eq!(stored_agent.as_deref(), Some("vimto-test-agent/1.0"));

    // Refresh rotates to a brand-new pair.
    let refreshed = post_json(
        &app,
        "/v1/auth/refresh",
        json!({ "refresh_token": refresh1 }),
    )
    .await;
    assert_eq!(refreshed.status, StatusCode::OK);
    assert_token_response_shape(&refreshed.body);
    assert_eq!(refreshed.body["user"]["id"], user_id.as_str());
    let access2 = refreshed.body["access_token"].as_str().unwrap().to_owned();
    let refresh2 = refreshed.body["refresh_token"].as_str().unwrap().to_owned();
    assert_ne!(access2, access1);
    assert_ne!(refresh2, refresh1);
    assert_eq!(refreshed.body["expires_in"], 900);

    // Old access token stays valid until expiry; new access works too.
    let me_old = get_with_auth(&app, "/v1/users/me", Some(&access1)).await;
    assert_eq!(me_old.status, StatusCode::OK);
    assert_eq!(me_old.body["user"]["id"], user_id.as_str());
    let me_new = get_with_auth(&app, "/v1/users/me", Some(&access2)).await;
    assert_eq!(me_new.status, StatusCode::OK);

    // Rotation bookkeeping in the database.
    #[derive(sqlx::FromRow)]
    struct RotationRow {
        id: Uuid,
        family_id: Uuid,
        revoked_at: Option<DateTime<Utc>>,
        last_used_at: Option<DateTime<Utc>>,
        replaced_by: Option<Uuid>,
        user_agent: Option<String>,
    }
    let old_row = sqlx::query_as::<_, RotationRow>(
        "SELECT id, family_id, revoked_at, last_used_at, replaced_by, user_agent \
         FROM refresh_tokens WHERE token_hash = $1",
    )
    .bind(hash_refresh_token(&refresh1).to_vec())
    .fetch_one(&pool)
    .await
    .expect("old refresh row");
    let new_row = sqlx::query_as::<_, RotationRow>(
        "SELECT id, family_id, revoked_at, last_used_at, replaced_by, user_agent \
         FROM refresh_tokens WHERE token_hash = $1",
    )
    .bind(hash_refresh_token(&refresh2).to_vec())
    .fetch_one(&pool)
    .await
    .expect("new refresh row");
    assert!(old_row.revoked_at.is_some());
    assert!(old_row.last_used_at.is_some());
    assert_eq!(old_row.replaced_by, Some(new_row.id));
    assert_eq!(old_row.family_id, new_row.family_id);
    assert!(new_row.revoked_at.is_none());
    // Rotation carries the original User-Agent onto the replacement row.
    assert_eq!(old_row.user_agent.as_deref(), Some("vimto-test-agent/1.0"));
    assert_eq!(new_row.user_agent.as_deref(), Some("vimto-test-agent/1.0"));

    // Reusing the old (rotated) refresh token fails AND kills the family.
    let reuse = post_json(
        &app,
        "/v1/auth/refresh",
        json!({ "refresh_token": refresh1 }),
    )
    .await;
    assert_eq!(reuse.status, StatusCode::UNAUTHORIZED);
    assert_eq!(reuse.error_code(), "UNAUTHORIZED");

    let after_reuse = post_json(
        &app,
        "/v1/auth/refresh",
        json!({ "refresh_token": refresh2 }),
    )
    .await;
    assert_eq!(after_reuse.status, StatusCode::UNAUTHORIZED);
    assert_eq!(after_reuse.error_code(), "UNAUTHORIZED");

    let active_in_family: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM refresh_tokens WHERE family_id = $1 AND revoked_at IS NULL",
    )
    .bind(old_row.family_id)
    .fetch_one(&pool)
    .await
    .expect("count");
    assert_eq!(active_in_family, 0);

    // A fresh login starts a new family and can be logged out.
    let login2 = login_ok(&app, &username, TEST_PASSWORD).await;
    let access3 = login2["access_token"].as_str().unwrap().to_owned();
    let refresh3 = login2["refresh_token"].as_str().unwrap().to_owned();
    assert_ne!(refresh3, refresh1);
    assert_ne!(refresh3, refresh2);

    let logout = post_auth(
        &app,
        "/v1/auth/logout",
        json!({ "refresh_token": refresh3 }),
        &access3,
    )
    .await;
    assert_eq!(logout.status, StatusCode::NO_CONTENT);
    assert!(logout.raw.is_empty(), "204 must have an empty body");
    assert!(logout.body.is_null());

    let refresh_after_logout = post_json(
        &app,
        "/v1/auth/refresh",
        json!({ "refresh_token": refresh3 }),
    )
    .await;
    assert_eq!(refresh_after_logout.status, StatusCode::UNAUTHORIZED);
    assert_eq!(refresh_after_logout.error_code(), "UNAUTHORIZED");

    // Logout is idempotent for an already-revoked or unknown token.
    let logout_again = post_auth(
        &app,
        "/v1/auth/logout",
        json!({ "refresh_token": refresh3 }),
        &access3,
    )
    .await;
    assert_eq!(logout_again.status, StatusCode::NO_CONTENT);
    let logout_unknown = post_auth(
        &app,
        "/v1/auth/logout",
        json!({ "refresh_token": "not-a-real-refresh-token" }),
        &access3,
    )
    .await;
    assert_eq!(logout_unknown.status, StatusCode::NO_CONTENT);

    // Access token survives logout until its own expiry.
    let me_after_logout = get_with_auth(&app, "/v1/users/me", Some(&access3)).await;
    assert_eq!(me_after_logout.status, StatusCode::OK);
}

#[tokio::test]
async fn logout_requires_auth_and_cannot_revoke_another_users_token() {
    let app = test_app().await;
    let username_a = unique_username();
    let username_b = unique_username();
    register_ok(&app, &username_a, TEST_PASSWORD).await;
    register_ok(&app, &username_b, TEST_PASSWORD).await;

    let login_a = login_ok(&app, &username_a, TEST_PASSWORD).await;
    let login_b = login_ok(&app, &username_b, TEST_PASSWORD).await;
    let access_a = login_a["access_token"].as_str().unwrap();
    let refresh_b = login_b["refresh_token"].as_str().unwrap();

    // Logout without auth -> 401.
    let unauth = post_json(
        &app,
        "/v1/auth/logout",
        json!({ "refresh_token": refresh_b }),
    )
    .await;
    assert_eq!(unauth.status, StatusCode::UNAUTHORIZED);
    assert_eq!(unauth.error_code(), "UNAUTHORIZED");

    // A presenting B's refresh token gets an idempotent 204 but B's token
    // remains usable.
    let foreign = post_auth(
        &app,
        "/v1/auth/logout",
        json!({ "refresh_token": refresh_b }),
        access_a,
    )
    .await;
    assert_eq!(foreign.status, StatusCode::NO_CONTENT);

    let refresh_b_resp = post_json(
        &app,
        "/v1/auth/refresh",
        json!({ "refresh_token": refresh_b }),
    )
    .await;
    assert_eq!(refresh_b_resp.status, StatusCode::OK);
}

#[tokio::test]
async fn duplicate_username_with_different_casing_returns_conflict() {
    let app = test_app().await;
    let pool = pool().await;
    let username = unique_username();
    register_ok(&app, &username, TEST_PASSWORD).await;

    let duplicate = post_json(
        &app,
        "/v1/auth/register",
        json!({
            "username": format!("  {}  ", username.to_uppercase()),
            "display_name": "Another Person",
            "password": "another-password-123",
            "registration_code": TEST_REGISTRATION_CODE,
        }),
    )
    .await;
    assert_eq!(duplicate.status, StatusCode::CONFLICT);
    assert_eq!(duplicate.error_code(), "CONFLICT");
    assert_eq!(duplicate.error_message(), "Username is already taken");

    let count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM users WHERE username = $1::text::citext")
            .bind(username.as_str())
            .fetch_one(&pool)
            .await
            .expect("count");
    assert_eq!(count, 1);
}

#[tokio::test]
async fn wrong_or_missing_registration_code_returns_forbidden_and_creates_nobody() {
    let app = test_app().await;
    let pool = pool().await;
    let username = unique_username();

    let cases = [
        json!({
            "username": username,
            "display_name": "Ada",
            "password": TEST_PASSWORD,
            "registration_code": "definitely-wrong",
        }),
        json!({
            "username": username,
            "display_name": "Ada",
            "password": TEST_PASSWORD,
            "registration_code": "",
        }),
        json!({
            "username": username,
            "display_name": "Ada",
            "password": TEST_PASSWORD,
            "registration_code": null,
        }),
        json!({
            "username": username,
            "display_name": "Ada",
            "password": TEST_PASSWORD,
        }),
    ];
    for payload in cases {
        let response = post_json(&app, "/v1/auth/register", payload).await;
        assert_eq!(response.status, StatusCode::FORBIDDEN);
        assert_eq!(response.error_code(), "FORBIDDEN");
        assert_eq!(response.error_message(), "Invalid registration code");
    }

    let count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM users WHERE username = $1::text::citext")
            .bind(username.as_str())
            .fetch_one(&pool)
            .await
            .expect("count");
    assert_eq!(count, 0);
}

#[tokio::test]
async fn registration_and_json_validation_errors_use_bad_request_envelope() {
    let app = test_app().await;
    let username = unique_username();

    let cases = [
        json!({
            "username": "ab",
            "display_name": "Ada",
            "password": TEST_PASSWORD,
            "registration_code": TEST_REGISTRATION_CODE,
        }),
        json!({
            "username": &"a".repeat(33),
            "display_name": "Ada",
            "password": TEST_PASSWORD,
            "registration_code": TEST_REGISTRATION_CODE,
        }),
        json!({
            "username": "Bad Name!",
            "display_name": "Ada",
            "password": TEST_PASSWORD,
            "registration_code": TEST_REGISTRATION_CODE,
        }),
        json!({
            "username": &username,
            "display_name": "   ",
            "password": TEST_PASSWORD,
            "registration_code": TEST_REGISTRATION_CODE,
        }),
        json!({
            "username": &username,
            "display_name": "Ada",
            "password": "short",
            "registration_code": TEST_REGISTRATION_CODE,
        }),
        json!({
            "username": &username,
            "display_name": "Ada",
            "registration_code": TEST_REGISTRATION_CODE,
        }),
    ];
    for payload in cases {
        let response = post_json(&app, "/v1/auth/register", payload).await;
        assert_eq!(response.status, StatusCode::BAD_REQUEST);
        assert_eq!(response.error_code(), "BAD_REQUEST");
        assert!(!response.error_message().is_empty());
    }

    // Malformed JSON still uses the envelope with 400.
    let malformed = Request::builder()
        .method(Method::POST)
        .uri("/v1/auth/register")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from("{"))
        .expect("request builds");
    let malformed = send_with(&app, malformed).await;
    assert_eq!(malformed.status, StatusCode::BAD_REQUEST);
    assert_eq!(malformed.error_code(), "BAD_REQUEST");

    // Unknown /v1 routes fall back to the 404 envelope.
    let unknown = get_with_auth(&app, "/v1/does-not-exist", None).await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
    assert_eq!(unknown.error_code(), "NOT_FOUND");
}

#[tokio::test]
async fn login_returns_same_401_for_unknown_user_and_wrong_password() {
    let app = test_app().await;
    let username = unique_username();
    register_ok(&app, &username, TEST_PASSWORD).await;

    let wrong_password = post_json(
        &app,
        "/v1/auth/login",
        json!({ "username": &username, "password": "wrong-password-123" }),
    )
    .await;
    let unknown_user = post_json(
        &app,
        "/v1/auth/login",
        json!({ "username": unique_username(), "password": TEST_PASSWORD }),
    )
    .await;

    for response in [wrong_password, unknown_user] {
        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
        assert_eq!(response.error_code(), "UNAUTHORIZED");
        assert_eq!(response.error_message(), "Invalid username or password");
    }
}

#[tokio::test]
async fn register_rate_limit_returns_429_with_retry_after() {
    let app = test_app_with(|config| {
        config.rate_limits.register_per_ip = RateLimitConfig::new(2, 3600);
    })
    .await;

    for _ in 0..2 {
        let response = post_json(
            &app,
            "/v1/auth/register",
            register_payload(&unique_username()),
        )
        .await;
        assert_eq!(response.status, StatusCode::CREATED);
    }

    // Send the limited request from the Vite dev origin so we can also verify
    // the Retry-After header is exposed to cross-origin JS.
    let mut limited_request = build_request(
        Method::POST,
        "/v1/auth/register",
        Some(register_payload(&unique_username())),
        None,
        None,
        default_ip(),
    );
    limited_request.headers_mut().insert(
        header::ORIGIN,
        HeaderValue::from_static("http://localhost:1420"),
    );
    let limited = send_with(&app, limited_request).await;
    assert_eq!(limited.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(limited.error_code(), "TOO_MANY_REQUESTS");
    let retry_after = limited.retry_after();
    assert!(
        (1..=3600).contains(&retry_after),
        "unexpected Retry-After: {retry_after}"
    );
    let exposed = limited
        .headers
        .get(header::ACCESS_CONTROL_EXPOSE_HEADERS)
        .expect("CORS should expose headers on the actual response")
        .to_str()
        .expect("expose-headers should be ASCII")
        .to_ascii_lowercase();
    assert!(
        exposed.split(',').any(|name| name.trim() == "retry-after"),
        "Retry-After should be exposed cross-origin, got {exposed:?}"
    );

    // A different client IP has its own bucket.
    let other_ip = SocketAddr::from(([10, 0, 0, 2], 40_000));
    let other = send_with(
        &app,
        build_request(
            Method::POST,
            "/v1/auth/register",
            Some(register_payload(&unique_username())),
            None,
            None,
            other_ip,
        ),
    )
    .await;
    assert_eq!(other.status, StatusCode::CREATED);
}

#[tokio::test]
async fn login_rate_limit_per_ip_returns_429_with_retry_after() {
    let app = test_app_with(|config| {
        config.rate_limits.login_per_ip = RateLimitConfig::new(2, 300);
    })
    .await;

    for _ in 0..2 {
        let response = post_json(
            &app,
            "/v1/auth/login",
            json!({ "username": unique_username(), "password": TEST_PASSWORD }),
        )
        .await;
        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }

    let limited = post_json(
        &app,
        "/v1/auth/login",
        json!({ "username": unique_username(), "password": TEST_PASSWORD }),
    )
    .await;
    assert_eq!(limited.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(limited.error_code(), "TOO_MANY_REQUESTS");
    let retry_after = limited.retry_after();
    assert!(
        (1..=300).contains(&retry_after),
        "unexpected Retry-After: {retry_after}"
    );

    let other_ip = SocketAddr::from(([10, 0, 0, 3], 40_000));
    let other = send_with(
        &app,
        build_request(
            Method::POST,
            "/v1/auth/login",
            Some(json!({ "username": unique_username(), "password": TEST_PASSWORD })),
            None,
            None,
            other_ip,
        ),
    )
    .await;
    assert_eq!(other.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn login_rate_limit_per_username_is_case_insensitive() {
    let app = test_app_with(|config| {
        config.rate_limits.login_per_username = RateLimitConfig::new(2, 300);
    })
    .await;
    let username = unique_username();

    for candidate in [username.clone(), format!("  {}  ", username.to_uppercase())] {
        let response = post_json(
            &app,
            "/v1/auth/login",
            json!({ "username": candidate, "password": TEST_PASSWORD }),
        )
        .await;
        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }

    let limited = post_json(
        &app,
        "/v1/auth/login",
        json!({ "username": username.to_uppercase(), "password": TEST_PASSWORD }),
    )
    .await;
    assert_eq!(limited.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(limited.error_code(), "TOO_MANY_REQUESTS");
    let retry_after = limited.retry_after();
    assert!(
        (1..=300).contains(&retry_after),
        "unexpected Retry-After: {retry_after}"
    );

    // Another username from the same IP is unaffected by the username bucket.
    let other = post_json(
        &app,
        "/v1/auth/login",
        json!({ "username": unique_username(), "password": TEST_PASSWORD }),
    )
    .await;
    assert_eq!(other.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn refresh_rate_limit_returns_429_with_retry_after() {
    let app = test_app_with(|config| {
        config.rate_limits.refresh_per_ip = RateLimitConfig::new(1, 300);
    })
    .await;
    let username = unique_username();
    register_ok(&app, &username, TEST_PASSWORD).await;
    let login = login_ok(&app, &username, TEST_PASSWORD).await;
    let refresh = login["refresh_token"].as_str().unwrap();

    let first = post_json(
        &app,
        "/v1/auth/refresh",
        json!({ "refresh_token": refresh }),
    )
    .await;
    assert_eq!(first.status, StatusCode::OK);

    let limited = post_json(
        &app,
        "/v1/auth/refresh",
        json!({ "refresh_token": refresh }),
    )
    .await;
    assert_eq!(limited.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(limited.error_code(), "TOO_MANY_REQUESTS");
    let retry_after = limited.retry_after();
    assert!(
        (1..=300).contains(&retry_after),
        "unexpected Retry-After: {retry_after}"
    );
}

#[tokio::test]
async fn profile_routes_authenticate_validate_update_and_clear_fields() {
    let app = test_app().await;
    let username = unique_username();
    let registered = register_ok(&app, &username, TEST_PASSWORD).await;
    let user_id = Uuid::parse_str(registered["id"].as_str().unwrap()).unwrap();
    let login = login_ok(&app, &username, TEST_PASSWORD).await;
    let access = login["access_token"].as_str().unwrap().to_owned();
    let refresh = login["refresh_token"].as_str().unwrap().to_owned();

    // Missing/invalid/expired/wrong-secret tokens and refresh tokens used as
    // access tokens all return 401 UNAUTHORIZED.
    let missing = get_with_auth(&app, "/v1/users/me", None).await;
    assert_eq!(missing.status, StatusCode::UNAUTHORIZED);
    assert_eq!(missing.error_code(), "UNAUTHORIZED");

    let invalid = get_with_auth(&app, "/v1/users/me", Some("not-a-jwt")).await;
    assert_eq!(invalid.status, StatusCode::UNAUTHORIZED);
    assert_eq!(invalid.error_code(), "UNAUTHORIZED");

    let wrong_secret = encode_access_token(
        user_id,
        "another-secret-that-is-at-least-32-bytes",
        Duration::from_secs(900),
        Utc::now(),
    )
    .expect("encode");
    let wrong_secret_resp = get_with_auth(&app, "/v1/users/me", Some(&wrong_secret)).await;
    assert_eq!(wrong_secret_resp.status, StatusCode::UNAUTHORIZED);

    let expired = encode_access_token(
        user_id,
        TEST_JWT_SECRET,
        Duration::from_secs(60),
        Utc::now() - chrono::Duration::seconds(120),
    )
    .expect("encode");
    let expired_resp = get_with_auth(&app, "/v1/users/me", Some(&expired)).await;
    assert_eq!(expired_resp.status, StatusCode::UNAUTHORIZED);

    let refresh_as_access = get_with_auth(&app, "/v1/users/me", Some(&refresh)).await;
    assert_eq!(refresh_as_access.status, StatusCode::UNAUTHORIZED);

    // Valid access token.
    let me = get_with_auth(&app, "/v1/users/me", Some(&access)).await;
    assert_eq!(me.status, StatusCode::OK);
    assert_eq!(me.body["user"]["id"], user_id.to_string());
    assert_eq!(me.body["user"]["username"], username.as_str());
    assert_public_user_shape(&me.body["user"]);

    // Set all optional fields.
    let updated = patch_auth(
        &app,
        "/v1/users/me",
        json!({
            "display_name": "  Grace Hopper  ",
            "bio": "Compiler pioneer",
            "avatar_url": "https://example.com/grace.png",
        }),
        &access,
    )
    .await;
    assert_eq!(updated.status, StatusCode::OK);
    assert_eq!(updated.body["user"]["display_name"], "Grace Hopper");
    assert_eq!(updated.body["user"]["bio"], "Compiler pioneer");
    assert_eq!(
        updated.body["user"]["avatar_url"],
        "https://example.com/grace.png"
    );
    assert_public_user_shape(&updated.body["user"]);

    // Omitted fields stay unchanged.
    let partial = patch_auth(
        &app,
        "/v1/users/me",
        json!({ "display_name": "Rear Admiral Grace" }),
        &access,
    )
    .await;
    assert_eq!(partial.status, StatusCode::OK);
    assert_eq!(partial.body["user"]["display_name"], "Rear Admiral Grace");
    assert_eq!(partial.body["user"]["bio"], "Compiler pioneer");
    assert_eq!(
        partial.body["user"]["avatar_url"],
        "https://example.com/grace.png"
    );

    // Explicit null clears avatar_url and bio, leaving display_name alone.
    let cleared = patch_auth(
        &app,
        "/v1/users/me",
        json!({ "avatar_url": null, "bio": null }),
        &access,
    )
    .await;
    assert_eq!(cleared.status, StatusCode::OK);
    assert_eq!(cleared.body["user"]["display_name"], "Rear Admiral Grace");
    assert!(cleared.body["user"]["avatar_url"].is_null());
    assert!(cleared.body["user"]["bio"].is_null());

    // Boundary values and validation errors.
    let max_bio = "b".repeat(280);
    let bio_ok = patch_auth(&app, "/v1/users/me", json!({ "bio": max_bio }), &access).await;
    assert_eq!(bio_ok.status, StatusCode::OK);
    assert_eq!(bio_ok.body["user"]["bio"], max_bio);

    let invalid_updates = [
        json!({ "bio": "b".repeat(281) }),
        json!({ "display_name": "   " }),
        json!({ "display_name": "x".repeat(65) }),
        json!({ "avatar_url": "ftp://example.com/a.png" }),
        json!({ "avatar_url": "javascript:alert(1)" }),
        json!({ "avatar_url": format!("https://example.com/{}", "a".repeat(512)) }),
    ];
    for payload in invalid_updates {
        let response = patch_auth(&app, "/v1/users/me", payload, &access).await;
        assert_eq!(response.status, StatusCode::BAD_REQUEST);
        assert_eq!(response.error_code(), "BAD_REQUEST");
    }

    // Unauthenticated PATCH is rejected.
    let patch_unauth = send_with(
        &app,
        build_request(
            Method::PATCH,
            "/v1/users/me",
            Some(json!({ "display_name": "Nobody" })),
            None,
            None,
            default_ip(),
        ),
    )
    .await;
    assert_eq!(patch_unauth.status, StatusCode::UNAUTHORIZED);

    // Public profile lookup for another user, self, unknown, and bad id.
    let other_username = unique_username();
    let other = register_ok(&app, &other_username, TEST_PASSWORD).await;
    let other_id = other["id"].as_str().unwrap();

    let fetched = get_with_auth(&app, &format!("/v1/users/{other_id}"), Some(&access)).await;
    assert_eq!(fetched.status, StatusCode::OK);
    assert_eq!(fetched.body["user"]["id"], other_id);
    assert_eq!(fetched.body["user"]["username"], other_username.as_str());
    assert_public_user_shape(&fetched.body["user"]);

    let self_fetch = get_with_auth(&app, &format!("/v1/users/{user_id}"), Some(&access)).await;
    assert_eq!(self_fetch.status, StatusCode::OK);
    assert_eq!(self_fetch.body["user"]["username"], username.as_str());

    let unknown = get_with_auth(
        &app,
        &format!("/v1/users/{}", Uuid::now_v7()),
        Some(&access),
    )
    .await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
    assert_eq!(unknown.error_code(), "NOT_FOUND");

    let bad_id = get_with_auth(&app, "/v1/users/not-a-uuid", Some(&access)).await;
    assert_eq!(bad_id.status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_id.error_code(), "BAD_REQUEST");

    let unauth_fetch = get_with_auth(&app, &format!("/v1/users/{other_id}"), None).await;
    assert_eq!(unauth_fetch.status, StatusCode::UNAUTHORIZED);

    // Responses are JSON, never HTML, and never expose credential material.
    for response in [&me, &updated, &fetched] {
        let content_type = response
            .headers
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default();
        assert!(content_type.starts_with("application/json"));
        let raw = String::from_utf8_lossy(&response.raw);
        assert!(!raw.contains("password"));
        assert!(!raw.contains("$argon2"));
    }
}

#[tokio::test]
async fn database_stores_only_argon2id_password_hash_and_sha256_refresh_hashes() {
    let app = test_app().await;
    let pool = pool().await;
    let username = unique_username();
    let password = "audit-password-123";
    let registered = register_ok(&app, &username, password).await;
    let user_id = Uuid::parse_str(registered["id"].as_str().unwrap()).unwrap();

    let login = send_with(
        &app,
        build_request(
            Method::POST,
            "/v1/auth/login",
            Some(json!({ "username": &username, "password": password })),
            None,
            Some("audit-agent/2.0"),
            default_ip(),
        ),
    )
    .await;
    assert_eq!(login.status, StatusCode::OK);
    let refresh = login.body["refresh_token"].as_str().unwrap().to_owned();

    let password_hash: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_one(&pool)
        .await
        .expect("user row");
    assert!(password_hash.starts_with("$argon2id$"));
    assert_ne!(password_hash, password);
    assert!(!password_hash.contains(password));

    let rows: Vec<(Vec<u8>, Option<String>)> =
        sqlx::query_as("SELECT token_hash, user_agent FROM refresh_tokens WHERE user_id = $1")
            .bind(user_id)
            .fetch_all(&pool)
            .await
            .expect("refresh rows");
    assert_eq!(rows.len(), 1);
    let (stored_hash, user_agent) = &rows[0];
    let expected_hash: [u8; 32] = Sha256::digest(refresh.as_bytes()).into();
    assert_eq!(stored_hash.len(), 32);
    assert_eq!(stored_hash.as_slice(), expected_hash.as_slice());
    assert_eq!(
        stored_hash.as_slice(),
        hash_refresh_token(&refresh).as_slice()
    );
    assert_ne!(stored_hash.as_slice(), refresh.as_bytes());
    assert_eq!(user_agent.as_deref(), Some("audit-agent/2.0"));

    // No row stores the plaintext refresh token bytes.
    let plaintext_rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM refresh_tokens WHERE token_hash = $1")
            .bind(refresh.as_bytes().to_vec())
            .fetch_one(&pool)
            .await
            .expect("count");
    assert_eq!(plaintext_rows, 0);
}

#[tokio::test]
async fn expired_and_unknown_refresh_tokens_are_rejected() {
    let app = test_app().await;
    let pool = pool().await;
    let username = unique_username();
    register_ok(&app, &username, TEST_PASSWORD).await;
    let login = login_ok(&app, &username, TEST_PASSWORD).await;
    let refresh = login["refresh_token"].as_str().unwrap().to_owned();

    sqlx::query(
        "UPDATE refresh_tokens SET expires_at = now() - interval '1 minute' WHERE token_hash = $1",
    )
    .bind(hash_refresh_token(&refresh).to_vec())
    .execute(&pool)
    .await
    .expect("expire token");

    let expired = post_json(
        &app,
        "/v1/auth/refresh",
        json!({ "refresh_token": refresh }),
    )
    .await;
    assert_eq!(expired.status, StatusCode::UNAUTHORIZED);
    assert_eq!(expired.error_code(), "UNAUTHORIZED");

    let unknown = post_json(
        &app,
        "/v1/auth/refresh",
        json!({ "refresh_token": "unknown-refresh-token-value" }),
    )
    .await;
    assert_eq!(unknown.status, StatusCode::UNAUTHORIZED);
    assert_eq!(unknown.error_code(), "UNAUTHORIZED");
}

#[tokio::test]
async fn login_rate_limit_counts_failures_not_successes_per_username() {
    let app = test_app_with(|config| {
        config.rate_limits.login_per_username = RateLimitConfig::new(5, 300);
        config.rate_limits.login_per_ip = RateLimitConfig::new(10_000, 300);
    })
    .await;
    let username = unique_username();
    register_ok(&app, &username, TEST_PASSWORD).await;

    // Successful logins never consume username slots, even above the limit.
    for _ in 0..3 {
        let ok = post_json(
            &app,
            "/v1/auth/login",
            json!({ "username": &username, "password": TEST_PASSWORD }),
        )
        .await;
        assert_eq!(ok.status, StatusCode::OK);
    }

    // Four failures stay under the limit of five.
    for _ in 0..4 {
        let fail = post_json(
            &app,
            "/v1/auth/login",
            json!({ "username": &username, "password": "wrong-password-123" }),
        )
        .await;
        assert_eq!(fail.status, StatusCode::UNAUTHORIZED);
        assert_eq!(fail.error_message(), "Invalid username or password");
    }

    // A user can still log in successfully after fewer than the limit of
    // failures, and that success does not add a slot.
    let ok_after_failures = post_json(
        &app,
        "/v1/auth/login",
        json!({ "username": &username, "password": TEST_PASSWORD }),
    )
    .await;
    assert_eq!(ok_after_failures.status, StatusCode::OK);

    // The fifth failure exhausts the bucket.
    let fifth_failure = post_json(
        &app,
        "/v1/auth/login",
        json!({ "username": &username, "password": "wrong-password-123" }),
    )
    .await;
    assert_eq!(fifth_failure.status, StatusCode::UNAUTHORIZED);

    // While exhausted, even correct credentials are blocked with 429.
    let blocked = post_json(
        &app,
        "/v1/auth/login",
        json!({ "username": &username, "password": TEST_PASSWORD }),
    )
    .await;
    assert_eq!(blocked.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(blocked.error_code(), "TOO_MANY_REQUESTS");
    let retry_after = blocked.retry_after();
    assert!(
        (1..=300).contains(&retry_after),
        "unexpected Retry-After: {retry_after}"
    );

    // Other usernames (and the IP bucket, set high) are unaffected.
    let other = post_json(
        &app,
        "/v1/auth/login",
        json!({ "username": unique_username(), "password": TEST_PASSWORD }),
    )
    .await;
    assert_eq!(other.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn login_ip_rate_limit_counts_failures_not_successes() {
    let app = test_app_with(|config| {
        config.rate_limits.login_per_ip = RateLimitConfig::new(2, 300);
        config.rate_limits.login_per_username = RateLimitConfig::new(10_000, 300);
    })
    .await;
    let username = unique_username();
    register_ok(&app, &username, TEST_PASSWORD).await;

    // More successful logins than the IP limit consume no IP slots.
    for _ in 0..3 {
        let ok = post_json(
            &app,
            "/v1/auth/login",
            json!({ "username": &username, "password": TEST_PASSWORD }),
        )
        .await;
        assert_eq!(ok.status, StatusCode::OK);
    }

    // Two failed logins for distinct usernames fill the IP bucket.
    for _ in 0..2 {
        let fail = post_json(
            &app,
            "/v1/auth/login",
            json!({ "username": unique_username(), "password": TEST_PASSWORD }),
        )
        .await;
        assert_eq!(fail.status, StatusCode::UNAUTHORIZED);
    }

    let limited = post_json(
        &app,
        "/v1/auth/login",
        json!({ "username": unique_username(), "password": TEST_PASSWORD }),
    )
    .await;
    assert_eq!(limited.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(limited.error_code(), "TOO_MANY_REQUESTS");
    let retry_after = limited.retry_after();
    assert!(
        (1..=300).contains(&retry_after),
        "unexpected Retry-After: {retry_after}"
    );

    // Even correct credentials from the same IP are blocked while exhausted.
    let blocked_correct = post_json(
        &app,
        "/v1/auth/login",
        json!({ "username": &username, "password": TEST_PASSWORD }),
    )
    .await;
    assert_eq!(blocked_correct.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(blocked_correct.error_code(), "TOO_MANY_REQUESTS");
}

#[tokio::test]
async fn oversized_login_inputs_return_generic_401_before_auth_work() {
    let app = test_app().await;
    let username = unique_username();
    register_ok(&app, &username, TEST_PASSWORD).await;

    let long_username = "a".repeat(33);
    let response = post_json(
        &app,
        "/v1/auth/login",
        json!({ "username": long_username, "password": TEST_PASSWORD }),
    )
    .await;
    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    assert_eq!(response.error_code(), "UNAUTHORIZED");
    assert_eq!(response.error_message(), "Invalid username or password");

    let long_password = "p".repeat(129);
    let response = post_json(
        &app,
        "/v1/auth/login",
        json!({ "username": &username, "password": long_password }),
    )
    .await;
    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    assert_eq!(response.error_code(), "UNAUTHORIZED");
    assert_eq!(response.error_message(), "Invalid username or password");

    // Boundary sizes (32-byte username, 128-char password) are not rejected
    // by the early bounds; wrong credentials still yield the same generic 401.
    let boundary = post_json(
        &app,
        "/v1/auth/login",
        json!({ "username": &username, "password": "p".repeat(128) }),
    )
    .await;
    assert_eq!(boundary.status, StatusCode::UNAUTHORIZED);
    assert_eq!(boundary.error_message(), "Invalid username or password");

    // The real account is unaffected.
    let ok = login_ok(&app, &username, TEST_PASSWORD).await;
    assert_eq!(ok["user"]["username"], username.as_str());
}

#[tokio::test]
async fn cache_control_no_store_applies_to_all_v1_responses_only() {
    let app = test_app().await;

    // Operational probes outside /v1 are unchanged.
    let health = get_with_auth(&app, "/healthz", None).await;
    assert_eq!(health.status, StatusCode::OK);
    assert!(health.headers.get(header::CACHE_CONTROL).is_none());

    let ready = get_with_auth(&app, "/readyz", None).await;
    assert_eq!(ready.status, StatusCode::OK);
    assert!(ready.headers.get(header::CACHE_CONTROL).is_none());

    // Error response under /v1.
    let failed_login = post_json(
        &app,
        "/v1/auth/login",
        json!({ "username": unique_username(), "password": TEST_PASSWORD }),
    )
    .await;
    assert_eq!(failed_login.status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        failed_login
            .headers
            .get(header::CACHE_CONTROL)
            .and_then(|value| value.to_str().ok()),
        Some("no-store")
    );

    // Token-bearing success response under /v1.
    let username = unique_username();
    register_ok(&app, &username, TEST_PASSWORD).await;
    let login = send_with(
        &app,
        build_request(
            Method::POST,
            "/v1/auth/login",
            Some(json!({ "username": &username, "password": TEST_PASSWORD })),
            None,
            None,
            default_ip(),
        ),
    )
    .await;
    assert_eq!(login.status, StatusCode::OK);
    assert_eq!(
        login
            .headers
            .get(header::CACHE_CONTROL)
            .and_then(|value| value.to_str().ok()),
        Some("no-store")
    );

    // Nested /v1 fallback 404 also carries the header.
    let unknown = get_with_auth(&app, "/v1/does-not-exist", Some("unused")).await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
    assert_eq!(unknown.error_code(), "NOT_FOUND");
    assert_eq!(
        unknown
            .headers
            .get(header::CACHE_CONTROL)
            .and_then(|value| value.to_str().ok()),
        Some("no-store")
    );
}

#[tokio::test]
async fn reuse_of_multihop_family_token_revokes_current_family_token() {
    let app = test_app().await;
    let pool = pool().await;
    let username = unique_username();
    register_ok(&app, &username, TEST_PASSWORD).await;
    let login = login_ok(&app, &username, TEST_PASSWORD).await;
    let t1 = login["refresh_token"].as_str().unwrap().to_owned();

    let r2 = post_json(&app, "/v1/auth/refresh", json!({ "refresh_token": &t1 })).await;
    assert_eq!(r2.status, StatusCode::OK);
    let t2 = r2.body["refresh_token"].as_str().unwrap().to_owned();
    let r3 = post_json(&app, "/v1/auth/refresh", json!({ "refresh_token": &t2 })).await;
    assert_eq!(r3.status, StatusCode::OK);
    let t3 = r3.body["refresh_token"].as_str().unwrap().to_owned();
    assert_ne!(t1, t2);
    assert_ne!(t2, t3);
    assert_ne!(t1, t3);

    let family_id: Uuid =
        sqlx::query_scalar("SELECT family_id FROM refresh_tokens WHERE token_hash = $1")
            .bind(hash_refresh_token(&t1).to_vec())
            .fetch_one(&pool)
            .await
            .expect("family id");

    // Reusing the oldest chain token revokes the whole family, including the
    // current head T3.
    let reuse = post_json(&app, "/v1/auth/refresh", json!({ "refresh_token": &t1 })).await;
    assert_eq!(reuse.status, StatusCode::UNAUTHORIZED);
    assert_eq!(reuse.error_code(), "UNAUTHORIZED");

    let current = post_json(&app, "/v1/auth/refresh", json!({ "refresh_token": &t3 })).await;
    assert_eq!(current.status, StatusCode::UNAUTHORIZED);
    assert_eq!(current.error_code(), "UNAUTHORIZED");

    let active: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM refresh_tokens WHERE family_id = $1 AND revoked_at IS NULL",
    )
    .bind(family_id)
    .fetch_one(&pool)
    .await
    .expect("count");
    assert_eq!(active, 0);
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM refresh_tokens WHERE family_id = $1")
        .bind(family_id)
        .fetch_one(&pool)
        .await
        .expect("count");
    assert_eq!(total, 3);
}

#[tokio::test]
async fn concurrent_refresh_of_same_token_yields_one_winner_and_revokes_family() {
    let app = test_app().await;
    let pool = pool().await;
    let username = unique_username();
    register_ok(&app, &username, TEST_PASSWORD).await;
    let login = login_ok(&app, &username, TEST_PASSWORD).await;
    let t1 = login["refresh_token"].as_str().unwrap().to_owned();

    let body = json!({ "refresh_token": &t1 });
    let (first, second) = tokio::join!(
        post_json(&app, "/v1/auth/refresh", body.clone()),
        post_json(&app, "/v1/auth/refresh", body),
    );

    let ok_count = [first.status, second.status]
        .iter()
        .filter(|status| **status == StatusCode::OK)
        .count();
    let unauthorized_count = [first.status, second.status]
        .iter()
        .filter(|status| **status == StatusCode::UNAUTHORIZED)
        .count();
    assert_eq!(ok_count, 1, "exactly one concurrent refresh must win");
    assert_eq!(
        unauthorized_count, 1,
        "the losing concurrent refresh must get 401"
    );

    let winner = if first.status == StatusCode::OK {
        &first
    } else {
        &second
    };
    let t2 = winner.body["refresh_token"]
        .as_str()
        .expect("winner refresh token")
        .to_owned();

    // The reuse detection triggered by the loser also revokes the winner's
    // newly issued token.
    let after = post_json(&app, "/v1/auth/refresh", json!({ "refresh_token": &t2 })).await;
    assert_eq!(after.status, StatusCode::UNAUTHORIZED);
    assert_eq!(after.error_code(), "UNAUTHORIZED");

    let family_id: Uuid =
        sqlx::query_scalar("SELECT family_id FROM refresh_tokens WHERE token_hash = $1")
            .bind(hash_refresh_token(&t1).to_vec())
            .fetch_one(&pool)
            .await
            .expect("family id");
    let active: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM refresh_tokens WHERE family_id = $1 AND revoked_at IS NULL",
    )
    .bind(family_id)
    .fetch_one(&pool)
    .await
    .expect("count");
    assert_eq!(active, 0);
}

#[tokio::test]
async fn replay_racing_legitimate_rotation_leaves_no_family_token_usable() {
    let app = test_app().await;
    let pool = pool().await;
    let username = unique_username();
    register_ok(&app, &username, TEST_PASSWORD).await;
    let login = login_ok(&app, &username, TEST_PASSWORD).await;
    let t1 = login["refresh_token"].as_str().unwrap().to_owned();

    let rotated = post_json(&app, "/v1/auth/refresh", json!({ "refresh_token": &t1 })).await;
    assert_eq!(rotated.status, StatusCode::OK);
    let t2 = rotated.body["refresh_token"].as_str().unwrap().to_owned();

    let family_id: Uuid =
        sqlx::query_scalar("SELECT family_id FROM refresh_tokens WHERE token_hash = $1")
            .bind(hash_refresh_token(&t1).to_vec())
            .fetch_one(&pool)
            .await
            .expect("family id");

    // Legitimate rotation of T2 races a replay of the already-rotated T1.
    let (legit, replay) = tokio::join!(
        post_json(&app, "/v1/auth/refresh", json!({ "refresh_token": &t2 })),
        post_json(&app, "/v1/auth/refresh", json!({ "refresh_token": &t1 })),
    );
    assert_eq!(
        replay.status,
        StatusCode::UNAUTHORIZED,
        "replayed T1 must always be rejected"
    );
    assert_eq!(replay.error_code(), "UNAUTHORIZED");
    assert!(
        matches!(legit.status, StatusCode::OK | StatusCode::UNAUTHORIZED),
        "legitimate rotation may win or lose the lock race, got {}",
        legit.status
    );

    // Whichever ordering won, no family token issued or presented remains
    // usable afterwards.
    if legit.status == StatusCode::OK {
        let t3 = legit.body["refresh_token"]
            .as_str()
            .expect("winner refresh token")
            .to_owned();
        let t3_attempt = post_json(&app, "/v1/auth/refresh", json!({ "refresh_token": &t3 })).await;
        assert_eq!(t3_attempt.status, StatusCode::UNAUTHORIZED);
    }
    for token in [&t1, &t2] {
        let attempt = post_json(&app, "/v1/auth/refresh", json!({ "refresh_token": token })).await;
        assert_eq!(attempt.status, StatusCode::UNAUTHORIZED);
    }

    let active: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM refresh_tokens WHERE family_id = $1 AND revoked_at IS NULL",
    )
    .bind(family_id)
    .fetch_one(&pool)
    .await
    .expect("count");
    assert_eq!(active, 0);
}

#[tokio::test]
async fn wrong_typ_jwt_and_authorization_header_variants() {
    let app = test_app().await;
    let username = unique_username();
    let registered = register_ok(&app, &username, TEST_PASSWORD).await;
    let user_id = Uuid::parse_str(registered["id"].as_str().unwrap()).unwrap();
    let login = login_ok(&app, &username, TEST_PASSWORD).await;
    let access = login["access_token"].as_str().unwrap().to_owned();

    // A correctly signed token with typ "refresh" is rejected over HTTP.
    let now = Utc::now().timestamp();
    let claims = json!({
        "sub": user_id.to_string(),
        "iat": now,
        "exp": now + 900,
        "iss": "vimto",
        "jti": Uuid::new_v4().to_string(),
        "typ": "refresh",
    });
    let wrong_typ = encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(TEST_JWT_SECRET.as_bytes()),
    )
    .expect("encode wrong typ token");
    let wrong_typ_resp =
        get_with_authorization(&app, "/v1/users/me", &format!("Bearer {wrong_typ}")).await;
    assert_eq!(wrong_typ_resp.status, StatusCode::UNAUTHORIZED);
    assert_eq!(wrong_typ_resp.error_code(), "UNAUTHORIZED");

    // Unsupported schemes and malformed values are rejected.
    for header_value in [
        "Basic dXNlcjpwYXNz".to_owned(),
        format!("Token {access}"),
        format!("Bearer {access} extra"),
        "Bearer".to_owned(),
        "Bearer ".to_owned(),
    ] {
        let response = get_with_authorization(&app, "/v1/users/me", &header_value).await;
        assert_eq!(
            response.status,
            StatusCode::UNAUTHORIZED,
            "header {header_value:?} should be rejected"
        );
        assert_eq!(response.error_code(), "UNAUTHORIZED");
    }

    // Current logic accepts case-insensitive scheme names and extra spaces
    // after the scheme.
    for header_value in [
        format!("bearer {access}"),
        format!("BEARER {access}"),
        format!("Bearer   {access}"),
    ] {
        let response = get_with_authorization(&app, "/v1/users/me", &header_value).await;
        assert_eq!(
            response.status,
            StatusCode::OK,
            "header {header_value:?} should be accepted"
        );
        assert_eq!(response.body["user"]["id"], user_id.to_string());
    }
}

#[tokio::test]
async fn logout_leaves_other_same_user_sessions_and_ignores_rotated_tokens() {
    let app = test_app().await;
    let username = unique_username();
    register_ok(&app, &username, TEST_PASSWORD).await;
    let session_a = login_ok(&app, &username, TEST_PASSWORD).await;
    let session_b = login_ok(&app, &username, TEST_PASSWORD).await;

    let access_a = session_a["access_token"].as_str().unwrap().to_owned();
    let refresh_a = session_a["refresh_token"].as_str().unwrap().to_owned();
    let access_b = session_b["access_token"].as_str().unwrap().to_owned();
    let refresh_b = session_b["refresh_token"].as_str().unwrap().to_owned();

    // Logging out session A revokes only A's family; B (same user, different
    // login/family) stays active.
    let logout_a = post_auth(
        &app,
        "/v1/auth/logout",
        json!({ "refresh_token": &refresh_a }),
        &access_a,
    )
    .await;
    assert_eq!(logout_a.status, StatusCode::NO_CONTENT);

    let refresh_a_after = post_json(
        &app,
        "/v1/auth/refresh",
        json!({ "refresh_token": &refresh_a }),
    )
    .await;
    assert_eq!(refresh_a_after.status, StatusCode::UNAUTHORIZED);

    let refresh_b_rotated = post_json(
        &app,
        "/v1/auth/refresh",
        json!({ "refresh_token": &refresh_b }),
    )
    .await;
    assert_eq!(refresh_b_rotated.status, StatusCode::OK);
    let refresh_b_current = refresh_b_rotated.body["refresh_token"]
        .as_str()
        .unwrap()
        .to_owned();

    // Logging out with the already-rotated B token is a no-op: the current B
    // token remains usable.
    let logout_stale_b = post_auth(
        &app,
        "/v1/auth/logout",
        json!({ "refresh_token": &refresh_b }),
        &access_b,
    )
    .await;
    assert_eq!(logout_stale_b.status, StatusCode::NO_CONTENT);

    let refresh_b_current_resp = post_json(
        &app,
        "/v1/auth/refresh",
        json!({ "refresh_token": &refresh_b_current }),
    )
    .await;
    assert_eq!(refresh_b_current_resp.status, StatusCode::OK);
}

#[tokio::test]
async fn patch_ignores_unknown_fields_and_null_display_name_leaves_it_unchanged() {
    let app = test_app().await;
    let username = unique_username();
    let registered = register_ok(&app, &username, TEST_PASSWORD).await;
    let user_id = registered["id"].as_str().unwrap().to_owned();
    let login = login_ok(&app, &username, TEST_PASSWORD).await;
    let access = login["access_token"].as_str().unwrap().to_owned();
    let other_id = Uuid::now_v7().to_string();

    // Mass-assignment guard: credential and identity fields are ignored.
    let patched = patch_auth(
        &app,
        "/v1/users/me",
        json!({
            "display_name": "Safe Name",
            "bio": "kept bio",
            "password": "hacked-password-123",
            "password_hash": "$argon2id$hacked",
            "username": "hijacked",
            "id": other_id,
            "created_at": "2000-01-01T00:00:00Z",
            "updated_at": "2000-01-01T00:00:00Z",
        }),
        &access,
    )
    .await;
    assert_eq!(patched.status, StatusCode::OK);
    assert_eq!(patched.body["user"]["id"], user_id.as_str());
    assert_eq!(patched.body["user"]["username"], username.as_str());
    assert_eq!(patched.body["user"]["display_name"], "Safe Name");
    assert_eq!(patched.body["user"]["bio"], "kept bio");
    assert_public_user_shape(&patched.body["user"]);

    // Explicit `display_name: null` is treated like an omitted field
    // (unchanged); only bio/avatar_url can be cleared via null.
    let null_display = patch_auth(
        &app,
        "/v1/users/me",
        json!({ "display_name": null, "avatar_url": null }),
        &access,
    )
    .await;
    assert_eq!(null_display.status, StatusCode::OK);
    assert_eq!(null_display.body["user"]["display_name"], "Safe Name");
    assert_eq!(null_display.body["user"]["bio"], "kept bio");
    assert!(null_display.body["user"]["avatar_url"].is_null());

    // Password hash was not overwritten: the original password works and the
    // injected password does not.
    let original_login = login_ok(&app, &username, TEST_PASSWORD).await;
    assert_eq!(original_login["user"]["id"], user_id.as_str());
    let injected_login = post_json(
        &app,
        "/v1/auth/login",
        json!({ "username": &username, "password": "hacked-password-123" }),
    )
    .await;
    assert_eq!(injected_login.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn oversized_body_returns_400_bad_request_envelope() {
    let app = test_app().await;

    // Valid JSON just over the 1 MiB body limit.
    let mut body = Vec::with_capacity(1024 * 1024 + 256);
    body.extend_from_slice(br#"{"username":"big","display_name":"Big","password":""#);
    body.extend(std::iter::repeat_n(b'p', 1024 * 1024));
    body.extend_from_slice(br#"","registration_code":"x"}"#);
    assert!(body.len() > 1024 * 1024);

    let mut request = Request::builder()
        .method(Method::POST)
        .uri("/v1/auth/register")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body))
        .expect("request should build");
    request.extensions_mut().insert(ConnectInfo(default_ip()));
    let response = send_with(&app, request).await;

    // Pins current behavior: body-limit rejections are mapped to the 400
    // envelope by the JSON extractor (not 413).
    assert_eq!(response.status, StatusCode::BAD_REQUEST);
    assert_eq!(response.error_code(), "BAD_REQUEST");
    assert!(!response.error_message().is_empty());
    assert_eq!(
        response
            .headers
            .get(header::CACHE_CONTROL)
            .and_then(|value| value.to_str().ok()),
        Some("no-store")
    );
}
