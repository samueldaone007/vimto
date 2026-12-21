//! Integration tests for the Phase 0 operational endpoints.
//!
//! The router is exercised in-process with `tower::ServiceExt::oneshot`; the
//! pool is lazy and points at a closed port so no database is required.

use std::time::Duration;

use axum::{
    Router,
    body::Body,
    http::{HeaderMap, HeaderValue, Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;
use vimto_api::{AppState, build_app, config::Config};

/// Port 1 is never a PostgreSQL server, so readiness must fail fast.
const UNREACHABLE_DATABASE_URL: &str = "postgres://vimto:vimto@127.0.0.1:1/vimto";

fn test_config() -> Config {
    Config::from_lookup(|key| match key {
        "DATABASE_URL" => Some(UNREACHABLE_DATABASE_URL.to_owned()),
        "VIMTO_REGISTRATION_CODE" => Some("test-registration-code".to_owned()),
        "VIMTO_JWT_SECRET" => Some("0123456789abcdef0123456789abcdef".to_owned()),
        "LIVEKIT_URL" => Some("ws://127.0.0.1:7880".to_owned()),
        "LIVEKIT_API_KEY" => Some("devkey".to_owned()),
        "LIVEKIT_API_SECRET" => Some("vimto_dev_livekit_secret_0123456789abcdef".to_owned()),
        _ => None,
    })
    .expect("test configuration should be valid")
}

fn test_app() -> Router {
    let config = test_config();
    let pool = PgPoolOptions::new()
        .acquire_timeout(Duration::from_millis(500))
        .connect_lazy(UNREACHABLE_DATABASE_URL)
        .expect("lazy pool should be constructible without a database");
    let state = AppState::new(pool, &config);
    build_app(state, &config)
}

async fn send(app: &Router, request: Request<Body>) -> (StatusCode, HeaderMap, Value) {
    let response = app
        .clone()
        .oneshot(request)
        .await
        .expect("router should respond without a service error");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("response body should be readable")
        .to_bytes();
    let body = serde_json::from_slice(&bytes).unwrap_or_else(|error| {
        panic!(
            "response body should be JSON ({error}): {:?}",
            String::from_utf8_lossy(&bytes)
        )
    });
    (status, headers, body)
}

fn get(uri: &str) -> Request<Body> {
    Request::builder()
        .method(Method::GET)
        .uri(uri)
        .body(Body::empty())
        .expect("request should build")
}

#[tokio::test]
async fn healthz_reports_healthy_without_database() {
    let (status, _headers, body) = send(&test_app(), get("/healthz")).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["application"], "vimto");
    assert_eq!(body["status"], "healthy");
    assert_eq!(body["version"], env!("CARGO_PKG_VERSION"));
}

#[tokio::test]
async fn readyz_reports_unavailable_when_database_is_unreachable() {
    let (status, _headers, body) = send(&test_app(), get("/readyz")).await;

    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["status"], "unavailable");
    assert_eq!(body["database"], "unavailable");
    assert!(body.get("error").is_none());
}

#[tokio::test]
async fn unknown_route_returns_not_found_envelope() {
    let (status, _headers, body) = send(&test_app(), get("/does-not-exist")).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "NOT_FOUND");
    assert!(
        body["error"]["message"]
            .as_str()
            .is_some_and(|message| !message.is_empty()),
        "error envelope should carry a message: {body}"
    );
}

#[tokio::test]
async fn cors_preflight_allows_default_local_origin() {
    let origin = "http://localhost:1420";
    let request = Request::builder()
        .method(Method::OPTIONS)
        .uri("/healthz")
        .header(header::ORIGIN, origin)
        .header(header::ACCESS_CONTROL_REQUEST_METHOD, "GET")
        .body(Body::empty())
        .expect("request should build");

    let response = test_app()
        .oneshot(request)
        .await
        .expect("preflight should not fail at the service level");

    assert!(
        response.status().is_success(),
        "preflight should succeed, got {}",
        response.status()
    );
    assert_eq!(
        response.headers().get(header::ACCESS_CONTROL_ALLOW_ORIGIN),
        Some(&HeaderValue::from_static(origin))
    );
    assert_eq!(
        response
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_CREDENTIALS),
        Some(&HeaderValue::from_static("true"))
    );
}

#[tokio::test]
async fn cors_preflight_rejects_unknown_origin() {
    let request = Request::builder()
        .method(Method::OPTIONS)
        .uri("/healthz")
        .header(header::ORIGIN, "https://evil.example.com")
        .header(header::ACCESS_CONTROL_REQUEST_METHOD, "GET")
        .body(Body::empty())
        .expect("request should build");

    let response = test_app()
        .oneshot(request)
        .await
        .expect("preflight should not fail at the service level");

    assert_eq!(
        response.headers().get(header::ACCESS_CONTROL_ALLOW_ORIGIN),
        None
    );
}
