//! Web session persistence tests: HttpOnly refresh cookies, cookie-only
//! refresh/logout with Origin checks, rotation/reuse, disabling flag, and CORS
//! credential behavior.

use std::net::SocketAddr;
use std::time::Duration;

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{HeaderMap, Method, Request, StatusCode, header},
};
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
const ALLOWED_ORIGIN: &str = "http://localhost:1420";
const CLEAR_COOKIE: &str =
    "vimto_refresh=; HttpOnly; Secure; SameSite=Lax; Path=/v1/auth; Max-Age=0";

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

async fn start_env(cookies_enabled: bool, tweak: impl FnOnce(&mut Config)) -> Router {
    let pool = pool().await;
    let mut config = test_config(tweak);
    config.web_session_cookies = cookies_enabled;
    let state = AppState::new(pool, &config);
    build_app(state, &config)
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

    fn set_cookies(&self) -> Vec<String> {
        self.headers
            .get_all(header::SET_COOKIE)
            .iter()
            .map(|value| {
                value
                    .to_str()
                    .expect("Set-Cookie should be ASCII")
                    .to_owned()
            })
            .collect()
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

async fn post_with(
    app: &Router,
    uri: &str,
    body: Option<Value>,
    bearer: Option<&str>,
    extra_headers: &[(&str, &str)],
) -> TestResponse {
    send_with(
        app,
        build_request(Method::POST, uri, body, bearer, extra_headers),
    )
    .await
}

async fn get_with_auth(app: &Router, uri: &str, token: Option<&str>) -> TestResponse {
    send_with(app, build_request(Method::GET, uri, None, token, &[])).await
}

fn unique_username() -> String {
    format!("u_{}", &Uuid::new_v4().simple().to_string()[..16])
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
    assert_eq!(body["expires_in"], 900);
}

async fn register_ok(app: &Router, username: &str) -> TestResponse {
    let response = post_json(
        app,
        "/v1/auth/register",
        json!({
            "username": username,
            "display_name": "Web Session Tester",
            "password": TEST_PASSWORD,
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
    response
}

async fn login_ok(app: &Router, username: &str) -> TestResponse {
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
    assert_token_response_shape(&response.body);
    response
}

struct LoggedIn {
    access: String,
    refresh: String,
    login: TestResponse,
}

async fn register_and_login(app: &Router) -> LoggedIn {
    let username = unique_username();
    let _ = register_ok(app, &username).await;
    let login = login_ok(app, &username).await;
    LoggedIn {
        access: login.body["access_token"]
            .as_str()
            .expect("access token")
            .to_owned(),
        refresh: login.body["refresh_token"]
            .as_str()
            .expect("refresh token")
            .to_owned(),
        login,
    }
}

fn expected_cookie(token: &str) -> String {
    format!("vimto_refresh={token}; HttpOnly; Secure; SameSite=Lax; Path=/v1/auth; Max-Age=2592000")
}

fn cookie_header(token: &str) -> String {
    format!("vimto_refresh={token}")
}

async fn refresh_cookie_only(app: &Router, cookie: &str, origin: Option<&str>) -> TestResponse {
    let mut headers = vec![("cookie", cookie)];
    if let Some(origin) = origin {
        headers.push(("origin", origin));
    }
    post_with(app, "/v1/auth/refresh", Some(json!({})), None, &headers).await
}

fn assert_refresh_token_shape(token: &str) {
    assert_eq!(
        token.len(),
        43,
        "opaque refresh token is 43 base64url chars"
    );
    assert!(
        token
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_'),
        "refresh token should be base64url without padding: {token:?}"
    );
}

// ---------------------------------------------------------------------------
// 1. Login cookie behavior + unaffected routes
// ---------------------------------------------------------------------------

#[tokio::test]
async fn login_sets_cookie_only_when_enabled_and_other_routes_do_not() {
    let enabled = start_env(true, |_| {}).await;
    let username = unique_username();
    let registered = register_ok(&enabled, &username).await;
    assert!(
        registered.set_cookies().is_empty(),
        "register sets no cookie"
    );

    // Failed login sets no cookie.
    let failed_login = post_json(
        &enabled,
        "/v1/auth/login",
        json!({ "username": &username, "password": "wrong-password-123" }),
    )
    .await;
    assert_eq!(failed_login.status, StatusCode::UNAUTHORIZED);
    assert!(failed_login.set_cookies().is_empty());

    // Successful login: JSON unchanged, refresh token also in HttpOnly cookie.
    let login = login_ok(&enabled, &username).await;
    assert_token_response_shape(&login.body);
    let token = login.body["refresh_token"]
        .as_str()
        .expect("refresh token")
        .to_owned();
    assert_refresh_token_shape(&token);
    assert_eq!(login.set_cookies(), vec![expected_cookie(&token)]);
    assert_eq!(login.cache_control(), Some("no-store"));
    let cookie = login.set_cookies().pop().unwrap();
    assert!(cookie.contains("HttpOnly"));
    assert!(cookie.contains("Secure"));
    assert!(cookie.contains("SameSite=Lax"));
    assert!(cookie.contains("Path=/v1/auth"));
    assert!(cookie.contains("Max-Age=2592000"));
    assert_eq!(cookie, expected_cookie(&token));

    // ws-ticket and other API routes set no auth cookie.
    let access = login.body["access_token"].as_str().unwrap();
    let ticket = post_with(&enabled, "/v1/auth/ws-ticket", None, Some(access), &[]).await;
    assert_eq!(ticket.status, StatusCode::OK);
    assert!(ticket.set_cookies().is_empty());
    let me = get_with_auth(&enabled, "/v1/users/me", Some(access)).await;
    assert_eq!(me.status, StatusCode::OK);
    assert!(me.set_cookies().is_empty());

    // Disabled config: successful login has no Set-Cookie.
    let disabled = start_env(false, |_| {}).await;
    let disabled_login = register_and_login(&disabled).await;
    assert!(disabled_login.login.set_cookies().is_empty());
    assert_refresh_token_shape(&disabled_login.refresh);
}

// ---------------------------------------------------------------------------
// 2. Cookie refresh rotation, reuse detection, family revocation, clearing
// ---------------------------------------------------------------------------

#[tokio::test]
async fn cookie_refresh_rotates_reuse_revokes_family_and_clears_stale_cookie() {
    let app = start_env(true, |_| {}).await;
    let session = register_and_login(&app).await;
    let token1 = session.refresh.clone();
    let cookie1 = cookie_header(&token1);

    let rotated = refresh_cookie_only(&app, &cookie1, Some(ALLOWED_ORIGIN)).await;
    assert_eq!(
        rotated.status,
        StatusCode::OK,
        "cookie refresh failed: {}",
        String::from_utf8_lossy(&rotated.raw)
    );
    assert_eq!(rotated.cache_control(), Some("no-store"));
    assert_token_response_shape(&rotated.body);
    let token2 = rotated.body["refresh_token"]
        .as_str()
        .expect("rotated refresh token")
        .to_owned();
    assert_refresh_token_shape(&token2);
    assert_ne!(token1, token2);
    assert_eq!(rotated.set_cookies(), vec![expected_cookie(&token2)]);
    assert_eq!(
        rotated
            .headers
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .and_then(|value| value.to_str().ok()),
        Some(ALLOWED_ORIGIN)
    );
    assert_eq!(
        rotated
            .headers
            .get(header::ACCESS_CONTROL_ALLOW_CREDENTIALS)
            .and_then(|value| value.to_str().ok()),
        Some("true")
    );
    let access2 = rotated.body["access_token"].as_str().unwrap();
    let me = get_with_auth(&app, "/v1/users/me", Some(access2)).await;
    assert_eq!(me.status, StatusCode::OK);

    // Reusing the old cookie token -> 401 + clearing Set-Cookie; kills family.
    let reuse = refresh_cookie_only(&app, &cookie1, Some(ALLOWED_ORIGIN)).await;
    assert_eq!(reuse.status, StatusCode::UNAUTHORIZED);
    assert_eq!(reuse.error_code(), "UNAUTHORIZED");
    assert_eq!(reuse.cache_control(), Some("no-store"));
    assert_eq!(reuse.set_cookies(), vec![CLEAR_COOKIE.to_owned()]);
    assert!(reuse.set_cookies()[0].contains("Max-Age=0"));

    // The rotated token is now revoked by reuse detection too -> 401 + clear.
    let cookie2 = cookie_header(&token2);
    let revoked = refresh_cookie_only(&app, &cookie2, Some(ALLOWED_ORIGIN)).await;
    assert_eq!(revoked.status, StatusCode::UNAUTHORIZED);
    assert_eq!(revoked.error_code(), "UNAUTHORIZED");
    assert_eq!(revoked.set_cookies(), vec![CLEAR_COOKIE.to_owned()]);

    // Invalid token from the body with cookies enabled also clears stale cookie.
    let fresh = register_and_login(&app).await;
    let body_invalid = post_with(
        &app,
        "/v1/auth/refresh",
        Some(json!({ "refresh_token": "definitely-not-a-valid-token" })),
        None,
        &[("cookie", &cookie_header(&fresh.refresh))],
    )
    .await;
    assert_eq!(body_invalid.status, StatusCode::UNAUTHORIZED);
    assert_eq!(body_invalid.error_code(), "UNAUTHORIZED");
    assert_eq!(body_invalid.set_cookies(), vec![CLEAR_COOKIE.to_owned()]);
}

// ---------------------------------------------------------------------------
// 3-4. Origin requirement, body-token precedence, body flow without Origin
// ---------------------------------------------------------------------------

#[tokio::test]
async fn cookie_refresh_requires_allowlisted_origin_and_body_token_wins() {
    let app = start_env(true, |_| {}).await;
    let session = register_and_login(&app).await;
    let token1 = session.refresh.clone();
    let cookie = cookie_header(&token1);

    // Missing Origin -> 401, no Set-Cookie, no rotation/revocation.
    let missing_origin = refresh_cookie_only(&app, &cookie, None).await;
    assert_eq!(missing_origin.status, StatusCode::UNAUTHORIZED);
    assert_eq!(missing_origin.error_code(), "UNAUTHORIZED");
    assert_eq!(missing_origin.error_message(), "Origin is not allowed");
    assert!(missing_origin.set_cookies().is_empty());

    // Disallowed Origin -> 401, no Set-Cookie, no rotation/revocation.
    let disallowed = refresh_cookie_only(&app, &cookie, Some("https://evil.example")).await;
    assert_eq!(disallowed.status, StatusCode::UNAUTHORIZED);
    assert_eq!(disallowed.error_code(), "UNAUTHORIZED");
    assert!(disallowed.set_cookies().is_empty());

    // Body token works without Origin even when a stale/bogus cookie is also
    // present: body token wins and (enabled) a rotated cookie is set.
    let body_wins = post_with(
        &app,
        "/v1/auth/refresh",
        Some(json!({ "refresh_token": &token1 })),
        None,
        &[("cookie", "vimto_refresh=bogus-cookie-value")],
    )
    .await;
    assert_eq!(body_wins.status, StatusCode::OK);
    assert_token_response_shape(&body_wins.body);
    let token2 = body_wins.body["refresh_token"]
        .as_str()
        .expect("rotated token")
        .to_owned();
    assert_ne!(token1, token2);
    assert_eq!(body_wins.set_cookies(), vec![expected_cookie(&token2)]);

    // Cookie refresh succeeds with an allowlisted origin (case-insensitive),
    // proving the earlier rejected Origin attempts did not invalidate state.
    let cookie_refresh =
        refresh_cookie_only(&app, &cookie_header(&token2), Some("HTTP://LOCALHOST:1420")).await;
    assert_eq!(cookie_refresh.status, StatusCode::OK);
    assert_token_response_shape(&cookie_refresh.body);
    let token3 = cookie_refresh.body["refresh_token"]
        .as_str()
        .expect("token3")
        .to_owned();
    assert_ne!(token2, token3);
    assert_eq!(cookie_refresh.set_cookies(), vec![expected_cookie(&token3)]);
}

// ---------------------------------------------------------------------------
// 5. Logout: cookie-only, no-token idempotency, Origin checks, body flow
// ---------------------------------------------------------------------------

#[tokio::test]
async fn logout_cookie_paths_origin_checks_and_idempotent_cookie_clearing() {
    let app = start_env(true, |_| {}).await;

    // Cookie-only logout with allowed Origin + body {} -> 204 + clear cookie.
    let session = register_and_login(&app).await;
    let cookie = cookie_header(&session.refresh);
    let logout = post_with(
        &app,
        "/v1/auth/logout",
        Some(json!({})),
        Some(&session.access),
        &[("cookie", &cookie), ("origin", ALLOWED_ORIGIN)],
    )
    .await;
    assert_eq!(logout.status, StatusCode::NO_CONTENT);
    assert!(logout.raw.is_empty());
    assert_eq!(logout.cache_control(), Some("no-store"));
    assert_eq!(logout.set_cookies(), vec![CLEAR_COOKIE.to_owned()]);
    // Revoked: old cookie refresh now 401 + clear.
    let after_logout = refresh_cookie_only(&app, &cookie, Some(ALLOWED_ORIGIN)).await;
    assert_eq!(after_logout.status, StatusCode::UNAUTHORIZED);
    assert_eq!(after_logout.set_cookies(), vec![CLEAR_COOKIE.to_owned()]);

    // Enabled with no token/cookie: 204 + clearing cookie (idempotent, no Origin).
    let session = register_and_login(&app).await;
    let logout_empty = post_with(
        &app,
        "/v1/auth/logout",
        Some(json!({})),
        Some(&session.access),
        &[],
    )
    .await;
    assert_eq!(logout_empty.status, StatusCode::NO_CONTENT);
    assert!(logout_empty.raw.is_empty());
    assert_eq!(logout_empty.set_cookies(), vec![CLEAR_COOKIE.to_owned()]);
    // That session's refresh token was not revoked (no token was presented).
    let still_valid =
        refresh_cookie_only(&app, &cookie_header(&session.refresh), Some(ALLOWED_ORIGIN)).await;
    assert_eq!(still_valid.status, StatusCode::OK);

    // Cookie-only logout without/disallowed Origin -> 401, no clear, no revoke.
    let session = register_and_login(&app).await;
    let cookie = cookie_header(&session.refresh);
    for origin in [None, Some("https://evil.example")] {
        let mut headers = vec![("cookie", cookie.as_str())];
        if let Some(origin) = origin {
            headers.push(("origin", origin));
        }
        let rejected = post_with(
            &app,
            "/v1/auth/logout",
            Some(json!({})),
            Some(&session.access),
            &headers,
        )
        .await;
        assert_eq!(rejected.status, StatusCode::UNAUTHORIZED);
        assert_eq!(rejected.error_code(), "UNAUTHORIZED");
        assert!(rejected.set_cookies().is_empty());
    }
    let still_usable = refresh_cookie_only(&app, &cookie, Some(ALLOWED_ORIGIN)).await;
    assert_eq!(still_usable.status, StatusCode::OK);

    // Body-token logout unchanged: body wins without Origin, revokes token;
    // enabled mode still clears cookie on the successful 204.
    let session = register_and_login(&app).await;
    let body_logout = post_with(
        &app,
        "/v1/auth/logout",
        Some(json!({ "refresh_token": &session.refresh })),
        Some(&session.access),
        &[("cookie", "vimto_refresh=other-cookie")],
    )
    .await;
    assert_eq!(body_logout.status, StatusCode::NO_CONTENT);
    assert!(body_logout.raw.is_empty());
    assert_eq!(body_logout.set_cookies(), vec![CLEAR_COOKIE.to_owned()]);
    let refresh_after = post_with(
        &app,
        "/v1/auth/refresh",
        Some(json!({ "refresh_token": &session.refresh })),
        None,
        &[],
    )
    .await;
    assert_eq!(refresh_after.status, StatusCode::UNAUTHORIZED);
    assert_eq!(refresh_after.set_cookies(), vec![CLEAR_COOKIE.to_owned()]);
}

// ---------------------------------------------------------------------------
// 6. Disabled config preservation + missing-field 400 pins
// ---------------------------------------------------------------------------

#[tokio::test]
async fn disabled_config_preserves_body_flows_and_missing_field_400s() {
    let app = start_env(false, |_| {}).await;
    let session = register_and_login(&app).await;
    assert!(session.login.set_cookies().is_empty());
    assert_eq!(session.login.cache_control(), Some("no-store"));

    // Body refresh works and sets no cookie.
    let refreshed = post_with(
        &app,
        "/v1/auth/refresh",
        Some(json!({ "refresh_token": &session.refresh })),
        None,
        &[],
    )
    .await;
    assert_eq!(refreshed.status, StatusCode::OK);
    assert_token_response_shape(&refreshed.body);
    assert!(refreshed.set_cookies().is_empty());
    let token2 = refreshed.body["refresh_token"].as_str().unwrap().to_owned();
    assert_ne!(session.refresh, token2);

    // Body logout works and sets no cookie; old token revoked.
    let logged_out = post_with(
        &app,
        "/v1/auth/logout",
        Some(json!({ "refresh_token": &token2 })),
        Some(&session.access),
        &[],
    )
    .await;
    assert_eq!(logged_out.status, StatusCode::NO_CONTENT);
    assert!(logged_out.raw.is_empty());
    assert!(logged_out.set_cookies().is_empty());
    let after_logout = post_with(
        &app,
        "/v1/auth/refresh",
        Some(json!({ "refresh_token": &token2 })),
        None,
        &[],
    )
    .await;
    assert_eq!(after_logout.status, StatusCode::UNAUTHORIZED);
    assert!(after_logout.set_cookies().is_empty());

    // Missing/empty refresh_token on refresh -> 400 BAD_REQUEST (preserved).
    let missing = post_with(&app, "/v1/auth/refresh", Some(json!({})), None, &[]).await;
    assert_eq!(missing.status, StatusCode::BAD_REQUEST);
    assert_eq!(missing.error_code(), "BAD_REQUEST");
    assert!(!missing.error_message().is_empty());
    assert!(missing.set_cookies().is_empty());
    let empty = post_with(
        &app,
        "/v1/auth/refresh",
        Some(json!({ "refresh_token": "" })),
        None,
        &[],
    )
    .await;
    assert_eq!(empty.status, StatusCode::BAD_REQUEST);
    assert_eq!(empty.error_code(), "BAD_REQUEST");
    assert!(empty.set_cookies().is_empty());

    // Cookies are ignored when disabled: valid cookie only + {} -> 400.
    let fresh = register_and_login(&app).await;
    let cookie = cookie_header(&fresh.refresh);
    let cookie_only = post_with(
        &app,
        "/v1/auth/refresh",
        Some(json!({})),
        None,
        &[("cookie", &cookie), ("origin", ALLOWED_ORIGIN)],
    )
    .await;
    assert_eq!(cookie_only.status, StatusCode::BAD_REQUEST);
    assert_eq!(cookie_only.error_code(), "BAD_REQUEST");
    assert!(cookie_only.set_cookies().is_empty());

    // Missing refresh_token on logout -> 400 BAD_REQUEST (preserved).
    let logout_missing = post_with(
        &app,
        "/v1/auth/logout",
        Some(json!({})),
        Some(&fresh.access),
        &[],
    )
    .await;
    assert_eq!(logout_missing.status, StatusCode::BAD_REQUEST);
    assert_eq!(logout_missing.error_code(), "BAD_REQUEST");
    assert!(logout_missing.set_cookies().is_empty());
    let logout_cookie_disabled = post_with(
        &app,
        "/v1/auth/logout",
        Some(json!({})),
        Some(&fresh.access),
        &[("cookie", &cookie), ("origin", ALLOWED_ORIGIN)],
    )
    .await;
    assert_eq!(logout_cookie_disabled.status, StatusCode::BAD_REQUEST);
    assert_eq!(logout_cookie_disabled.error_code(), "BAD_REQUEST");
    assert!(logout_cookie_disabled.set_cookies().is_empty());
}

// ---------------------------------------------------------------------------
// 7. Enabled no-token 401 (refresh) + empty cookie handling
// ---------------------------------------------------------------------------

#[tokio::test]
async fn enabled_refresh_without_any_token_returns_401() {
    let app = start_env(true, |_| {}).await;
    let _session = register_and_login(&app).await;

    for (body, cookie) in [
        (json!({}), None),
        (json!({ "refresh_token": "" }), None),
        (json!({ "refresh_token": null }), None),
        (json!({}), Some("vimto_refresh=")),
        (json!({}), Some("theme=dark")),
    ] {
        let mut headers = Vec::new();
        if let Some(cookie) = cookie {
            headers.push(("cookie", cookie));
        }
        let response = post_with(&app, "/v1/auth/refresh", Some(body), None, &headers).await;
        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
        assert_eq!(response.error_code(), "UNAUTHORIZED");
        assert!(response.set_cookies().is_empty());
    }
}
