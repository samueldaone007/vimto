//! Environment-driven configuration for the Vimto API server.
//!
//! Configuration is parsed in [`Config::from_lookup`], which takes a key/value
//! lookup closure rather than reading the process environment directly. That
//! keeps [`Config::from_env`] a thin wrapper and makes every parsing rule
//! unit-testable without mutating global process state.

use std::{
    fmt,
    net::{IpAddr, SocketAddr},
    str::FromStr,
    time::Duration,
};

use axum::http::HeaderValue;
use thiserror::Error;

use crate::rate_limit::RateLimits;

/// Environment variable holding the bind address.
pub const HOST_ENV: &str = "VIMTO_HOST";
/// Environment variable holding the bind port.
pub const PORT_ENV: &str = "VIMTO_PORT";
/// Environment variable selecting the runtime environment.
pub const ENVIRONMENT_ENV: &str = "VIMTO_ENV";
/// Environment variable holding the PostgreSQL connection string.
pub const DATABASE_URL_ENV: &str = "DATABASE_URL";
/// Environment variable holding the comma-separated CORS allow-list.
pub const CORS_ORIGINS_ENV: &str = "VIMTO_CORS_ORIGINS";
/// Environment variable holding the required platform registration code.
pub const REGISTRATION_CODE_ENV: &str = "VIMTO_REGISTRATION_CODE";
/// Environment variable holding the HS256 JWT signing secret.
pub const JWT_SECRET_ENV: &str = "VIMTO_JWT_SECRET";
/// Environment variable overriding the access-token TTL (seconds).
pub const ACCESS_TOKEN_TTL_SECS_ENV: &str = "VIMTO_ACCESS_TOKEN_TTL_SECS";
/// Environment variable overriding the refresh-token TTL (days).
pub const REFRESH_TOKEN_TTL_DAYS_ENV: &str = "VIMTO_REFRESH_TOKEN_TTL_DAYS";
/// Environment variable overriding the WebSocket ticket TTL (seconds).
pub const WS_TICKET_TTL_SECS_ENV: &str = "VIMTO_WS_TICKET_TTL_SECS";
/// Environment variable overriding the presence offline grace window (seconds).
pub const PRESENCE_GRACE_SECS_ENV: &str = "VIMTO_PRESENCE_GRACE_SECS";
/// Environment variable holding the public LiveKit URL (`ws://` or `wss://`).
pub const LIVEKIT_URL_ENV: &str = "LIVEKIT_URL";
/// Environment variable holding the LiveKit API key.
pub const LIVEKIT_API_KEY_ENV: &str = "LIVEKIT_API_KEY";
/// Environment variable holding the LiveKit API secret.
pub const LIVEKIT_API_SECRET_ENV: &str = "LIVEKIT_API_SECRET";
/// Environment variable overriding the LiveKit join-token TTL (seconds).
pub const VOICE_TOKEN_TTL_SECS_ENV: &str = "VIMTO_VOICE_TOKEN_TTL_SECS";
/// Environment variable overriding the 1:1 call ring timeout (seconds).
pub const CALL_RING_TIMEOUT_SECS_ENV: &str = "VIMTO_CALL_RING_TIMEOUT_SECS";
/// Environment variable enabling HttpOnly web session refresh cookies
/// (`true`/`1` enabled; `false`/`0`/unset/blank disabled; default disabled).
pub const WEB_SESSION_COOKIES_ENV: &str = "VIMTO_WEB_SESSION_COOKIES";
/// VAPID public key (base64url 65-byte uncompressed P-256 point).
pub const VAPID_PUBLIC_KEY_ENV: &str = "VAPID_PUBLIC_KEY";
/// VAPID private key (base64url raw 32-byte P-256 scalar).
pub const VAPID_PRIVATE_KEY_ENV: &str = "VAPID_PRIVATE_KEY";
/// VAPID contact URI (`mailto:...` or `https://...`).
pub const VAPID_SUBJECT_ENV: &str = "VAPID_SUBJECT";

/// Default bind address (loopback only).
pub const DEFAULT_HOST: &str = "127.0.0.1";
/// Default bind port.
pub const DEFAULT_PORT: u16 = 8080;
/// Default runtime environment.
pub const DEFAULT_ENVIRONMENT: Environment = Environment::Development;
/// Default CORS origins: the Tauri dev server plus packaged Tauri webviews.
pub const DEFAULT_CORS_ORIGINS: &str =
    "http://localhost:1420,tauri://localhost,https://tauri.localhost,http://tauri.localhost";
/// Default access-token lifetime (15 minutes).
pub const DEFAULT_ACCESS_TOKEN_TTL_SECS: u64 = 900;
/// Maximum access-token lifetime (1 hour).
pub const MAX_ACCESS_TOKEN_TTL_SECS: u64 = 3600;
/// Default refresh-token lifetime (30 days).
pub const DEFAULT_REFRESH_TOKEN_TTL_DAYS: u64 = 30;
/// Maximum refresh-token lifetime (365 days).
pub const MAX_REFRESH_TOKEN_TTL_DAYS: u64 = 365;
/// Minimum accepted HS256 signing-secret length in bytes.
pub const MIN_JWT_SECRET_BYTES: usize = 32;
/// Default WebSocket ticket lifetime (seconds).
pub const DEFAULT_WS_TICKET_TTL_SECS: u64 = 60;
/// Minimum WebSocket ticket lifetime (seconds).
pub const MIN_WS_TICKET_TTL_SECS: u64 = 5;
/// Maximum WebSocket ticket lifetime (seconds).
pub const MAX_WS_TICKET_TTL_SECS: u64 = 300;
/// Default presence offline grace window (seconds).
pub const DEFAULT_PRESENCE_GRACE_SECS: u64 = 30;
/// Minimum presence grace window (seconds).
pub const MIN_PRESENCE_GRACE_SECS: u64 = 1;
/// Maximum presence grace window (seconds).
pub const MAX_PRESENCE_GRACE_SECS: u64 = 300;
/// Default server WebSocket ping interval.
pub const DEFAULT_WS_PING_INTERVAL: Duration = Duration::from_secs(25);
/// Default time without any inbound frame before a WebSocket is closed.
pub const DEFAULT_WS_PONG_TIMEOUT: Duration = Duration::from_secs(75);
/// Default coalescing window per `(user_id, channel_id)` for `typing.start`
/// broadcasts (internal, test-overridable; no environment variable).
pub const DEFAULT_TYPING_COALESCE_WINDOW: Duration = Duration::from_secs(3);
/// Default LiveKit join-token lifetime (seconds).
pub const DEFAULT_VOICE_TOKEN_TTL_SECS: u64 = 600;
/// Minimum LiveKit join-token lifetime (seconds).
pub const MIN_VOICE_TOKEN_TTL_SECS: u64 = 30;
/// Maximum LiveKit join-token lifetime (seconds).
pub const MAX_VOICE_TOKEN_TTL_SECS: u64 = 3600;
/// Minimum accepted LiveKit API secret length in bytes.
pub const MIN_LIVEKIT_API_SECRET_BYTES: usize = 32;
/// Default 1:1 call ring timeout (seconds).
pub const DEFAULT_CALL_RING_TIMEOUT_SECS: u64 = 30;
/// Minimum 1:1 call ring timeout (seconds).
pub const MIN_CALL_RING_TIMEOUT_SECS: u64 = 5;
/// Maximum 1:1 call ring timeout (seconds).
pub const MAX_CALL_RING_TIMEOUT_SECS: u64 = 120;

/// Runtime environment the server is running in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Environment {
    /// Local development and tests.
    Development,
    /// Deployed production environment.
    Production,
}

impl Environment {
    /// Lowercase name used in logs and environment variables.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Development => "development",
            Self::Production => "production",
        }
    }
}

impl fmt::Display for Environment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Environment {
    type Err = ConfigError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "development" => Ok(Self::Development),
            "production" => Ok(Self::Production),
            _ => Err(ConfigError::InvalidEnvironment(value.to_owned())),
        }
    }
}

/// Errors produced while loading or validating [`Config`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ConfigError {
    /// `VIMTO_HOST` is not a valid IP address.
    #[error("VIMTO_HOST must be a valid IP address, got {0:?}")]
    InvalidHost(String),
    /// `VIMTO_PORT` is not a valid TCP port.
    #[error("VIMTO_PORT must be an integer between 0 and 65535, got {0:?}")]
    InvalidPort(String),
    /// `VIMTO_ENV` is neither `development` nor `production`.
    #[error("VIMTO_ENV must be one of `development` or `production`, got {0:?}")]
    InvalidEnvironment(String),
    /// `DATABASE_URL` is missing or blank.
    #[error("DATABASE_URL must be set and must not be empty")]
    MissingDatabaseUrl,
    /// `VIMTO_CORS_ORIGINS` contains an entry that is not a valid header value.
    #[error("VIMTO_CORS_ORIGINS contains an invalid origin: {0:?}")]
    InvalidCorsOrigin(String),
    /// `VIMTO_ENV=production` requires an explicit CORS allowlist.
    #[error("VIMTO_CORS_ORIGINS must be set explicitly when VIMTO_ENV=production")]
    MissingProductionCorsOrigins,
    /// `VIMTO_REGISTRATION_CODE` is missing or blank.
    #[error("VIMTO_REGISTRATION_CODE must be set and must not be empty")]
    MissingRegistrationCode,
    /// `VIMTO_JWT_SECRET` is missing, blank, or shorter than 32 bytes.
    #[error("VIMTO_JWT_SECRET must be set and at least {MIN_JWT_SECRET_BYTES} characters long")]
    InvalidJwtSecret,
    /// `VIMTO_ACCESS_TOKEN_TTL_SECS` is not an integer in `1..=3600`.
    #[error(
        "VIMTO_ACCESS_TOKEN_TTL_SECS must be an integer between 1 and {MAX_ACCESS_TOKEN_TTL_SECS}, got {0:?}"
    )]
    InvalidAccessTokenTtl(String),
    /// `VIMTO_REFRESH_TOKEN_TTL_DAYS` is not an integer in `1..=365`.
    #[error(
        "VIMTO_REFRESH_TOKEN_TTL_DAYS must be an integer between 1 and {MAX_REFRESH_TOKEN_TTL_DAYS}, got {0:?}"
    )]
    InvalidRefreshTokenTtl(String),
    /// `VIMTO_WS_TICKET_TTL_SECS` is not an integer in `5..=300`.
    #[error(
        "VIMTO_WS_TICKET_TTL_SECS must be an integer between {MIN_WS_TICKET_TTL_SECS} and {MAX_WS_TICKET_TTL_SECS}, got {0:?}"
    )]
    InvalidWsTicketTtl(String),
    /// `VIMTO_PRESENCE_GRACE_SECS` is not an integer in `1..=300`.
    #[error(
        "VIMTO_PRESENCE_GRACE_SECS must be an integer between {MIN_PRESENCE_GRACE_SECS} and {MAX_PRESENCE_GRACE_SECS}, got {0:?}"
    )]
    InvalidPresenceGrace(String),
    /// `LIVEKIT_URL` is missing, blank, or not a `ws://`/`wss://` URL with a host.
    #[error("LIVEKIT_URL must be set to a ws:// or wss:// URL with a host, got {0:?}")]
    InvalidLivekitUrl(String),
    /// `LIVEKIT_API_KEY` is missing or blank.
    #[error("LIVEKIT_API_KEY must be set and must not be empty")]
    MissingLivekitApiKey,
    /// `LIVEKIT_API_SECRET` is missing, blank, or shorter than 32 bytes.
    #[error(
        "LIVEKIT_API_SECRET must be set and at least {MIN_LIVEKIT_API_SECRET_BYTES} characters long"
    )]
    InvalidLivekitApiSecret,
    /// `VIMTO_VOICE_TOKEN_TTL_SECS` is not an integer in `30..=3600`.
    #[error(
        "VIMTO_VOICE_TOKEN_TTL_SECS must be an integer between {MIN_VOICE_TOKEN_TTL_SECS} and {MAX_VOICE_TOKEN_TTL_SECS}, got {0:?}"
    )]
    InvalidVoiceTokenTtl(String),
    /// `VIMTO_CALL_RING_TIMEOUT_SECS` is not an integer in `5..=120`.
    #[error(
        "VIMTO_CALL_RING_TIMEOUT_SECS must be an integer between {MIN_CALL_RING_TIMEOUT_SECS} and {MAX_CALL_RING_TIMEOUT_SECS}, got {0:?}"
    )]
    InvalidCallRingTimeout(String),
    /// `VIMTO_WEB_SESSION_COOKIES` is not one of true/false/1/0 (or blank).
    #[error("VIMTO_WEB_SESSION_COOKIES must be one of true, false, 1, or 0, got {0:?}")]
    InvalidWebSessionCookies(String),
    /// Only some of `VAPID_PUBLIC_KEY`, `VAPID_PRIVATE_KEY`, `VAPID_SUBJECT` are set.
    #[error("VAPID_PUBLIC_KEY, VAPID_PRIVATE_KEY, and VAPID_SUBJECT must be set together")]
    IncompleteWebPushConfig,
    /// `VAPID_PUBLIC_KEY` is not a base64url 65-byte uncompressed P-256 point.
    #[error("VAPID_PUBLIC_KEY or VAPID_PRIVATE_KEY is invalid")]
    InvalidVapidKeys,
    /// `VAPID_SUBJECT` is not a non-empty `mailto:` or `https://` contact URI.
    #[error("VAPID_SUBJECT must start with mailto: or https://")]
    InvalidVapidSubject,
}

/// Validated Web Push VAPID configuration.
#[derive(Clone, PartialEq, Eq)]
pub struct WebPushConfig {
    /// Normalized base64url unpadded uncompressed P-256 public key (87 chars).
    pub public_key: String,
    /// Base64url unpadded raw 32-byte P-256 private scalar (43 chars).
    pub private_key: String,
    /// Contact URI (`mailto:...` or `https://...`).
    pub subject: String,
}

impl fmt::Debug for WebPushConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WebPushConfig")
            .field("public_key", &self.public_key)
            .field("private_key", &"[redacted]")
            .field("subject", &self.subject)
            .finish()
    }
}

/// Validated server configuration.
#[derive(Clone, PartialEq, Eq)]
pub struct Config {
    /// Address to bind the HTTP listener to.
    pub host: IpAddr,
    /// Port to bind the HTTP listener to.
    pub port: u16,
    /// PostgreSQL connection string.
    pub database_url: String,
    /// Runtime environment.
    pub environment: Environment,
    /// Origins allowed by the CORS layer.
    pub cors_origins: Vec<HeaderValue>,
    /// Platform registration code required by `POST /v1/auth/register`.
    pub registration_code: String,
    /// HS256 signing secret for access tokens.
    pub jwt_secret: String,
    /// Access-token lifetime in seconds.
    pub access_token_ttl_secs: u64,
    /// Refresh-token lifetime in days.
    pub refresh_token_ttl_days: u64,
    /// WebSocket ticket lifetime.
    pub ws_ticket_ttl: Duration,
    /// Presence offline grace window after the last connection drops.
    pub presence_grace: Duration,
    /// Server-to-client WebSocket ping interval (internal / test override).
    pub ws_ping_interval: Duration,
    /// Inbound-frame timeout before a WebSocket is considered dead (internal
    /// / test override).
    pub ws_pong_timeout: Duration,
    /// Minimum interval between broadcast `typing.started` events for the
    /// same `(user_id, channel_id)` (internal / test override, default 3 s).
    pub typing_coalesce_window: Duration,
    /// Public LiveKit signalling URL returned to clients (`ws://` or
    /// `wss://`).
    pub livekit_url: String,
    /// LiveKit API key (token `iss` and webhook issuer check).
    pub livekit_api_key: String,
    /// LiveKit API secret (HS256 signing key for join tokens and webhook JWT
    /// verification; never logged or returned).
    pub livekit_api_secret: String,
    /// LiveKit join-token lifetime in seconds.
    pub voice_token_ttl_secs: u64,
    /// 1:1 call ring timeout before unanswered calls end (default 30 s,
    /// test-overridable sub-second).
    pub call_ring_timeout: Duration,
    /// Whether web sessions use an HttpOnly refresh cookie (default false).
    pub web_session_cookies: bool,
    /// Web Push VAPID configuration (all three VAPID_* vars set) or disabled.
    pub web_push: Option<WebPushConfig>,
    /// Rate-limit rules for the auth routes.
    pub rate_limits: RateLimits,
}

impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("database_url", &"[redacted]")
            .field("environment", &self.environment)
            .field("cors_origins", &self.cors_origins)
            .field("registration_code", &"[redacted]")
            .field("jwt_secret", &"[redacted]")
            .field("access_token_ttl_secs", &self.access_token_ttl_secs)
            .field("refresh_token_ttl_days", &self.refresh_token_ttl_days)
            .field("ws_ticket_ttl", &self.ws_ticket_ttl)
            .field("presence_grace", &self.presence_grace)
            .field("ws_ping_interval", &self.ws_ping_interval)
            .field("ws_pong_timeout", &self.ws_pong_timeout)
            .field("typing_coalesce_window", &self.typing_coalesce_window)
            .field("livekit_url", &self.livekit_url)
            .field("livekit_api_key", &self.livekit_api_key)
            .field("livekit_api_secret", &"[redacted]")
            .field("voice_token_ttl_secs", &self.voice_token_ttl_secs)
            .field("call_ring_timeout", &self.call_ring_timeout)
            .field("web_session_cookies", &self.web_session_cookies)
            .field("web_push", &self.web_push)
            .field("rate_limits", &self.rate_limits)
            .finish()
    }
}

impl Config {
    /// Load configuration from the process environment.
    ///
    /// Callers that want `.env` support should invoke `dotenvy::dotenv()`
    /// before calling this function.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    /// Build configuration from an arbitrary key/value lookup.
    ///
    /// Unset or blank optional variables fall back to their defaults.
    /// `DATABASE_URL`, `VIMTO_REGISTRATION_CODE`, and `VIMTO_JWT_SECRET` are
    /// required.
    pub fn from_lookup<F>(lookup: F) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let host_raw = value_or_default(lookup(HOST_ENV), DEFAULT_HOST);
        let host = host_raw
            .parse::<IpAddr>()
            .map_err(|_| ConfigError::InvalidHost(host_raw.clone()))?;

        let port_raw = value_or_default(lookup(PORT_ENV), &DEFAULT_PORT.to_string());
        let port = port_raw
            .parse::<u16>()
            .map_err(|_| ConfigError::InvalidPort(port_raw.clone()))?;

        let environment_raw =
            value_or_default(lookup(ENVIRONMENT_ENV), DEFAULT_ENVIRONMENT.as_str());
        let environment = environment_raw
            .parse::<Environment>()
            .map_err(|_| ConfigError::InvalidEnvironment(environment_raw.clone()))?;

        let database_url = lookup(DATABASE_URL_ENV)
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .ok_or(ConfigError::MissingDatabaseUrl)?;

        let cors_origins = match lookup(CORS_ORIGINS_ENV)
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
        {
            Some(raw) => parse_cors_origins(&raw)?,
            None if environment == Environment::Production => {
                return Err(ConfigError::MissingProductionCorsOrigins);
            }
            None => parse_cors_origins(DEFAULT_CORS_ORIGINS)?,
        };

        let registration_code = lookup(REGISTRATION_CODE_ENV)
            .filter(|value| !value.trim().is_empty())
            .ok_or(ConfigError::MissingRegistrationCode)?;

        let jwt_secret = lookup(JWT_SECRET_ENV)
            .filter(|value| !value.trim().is_empty())
            .ok_or(ConfigError::InvalidJwtSecret)?;
        if jwt_secret.len() < MIN_JWT_SECRET_BYTES {
            return Err(ConfigError::InvalidJwtSecret);
        }

        let access_token_ttl_secs = parse_bounded_u64(
            lookup(ACCESS_TOKEN_TTL_SECS_ENV),
            DEFAULT_ACCESS_TOKEN_TTL_SECS,
            1,
            MAX_ACCESS_TOKEN_TTL_SECS,
        )
        .map_err(ConfigError::InvalidAccessTokenTtl)?;

        let refresh_token_ttl_days = parse_bounded_u64(
            lookup(REFRESH_TOKEN_TTL_DAYS_ENV),
            DEFAULT_REFRESH_TOKEN_TTL_DAYS,
            1,
            MAX_REFRESH_TOKEN_TTL_DAYS,
        )
        .map_err(ConfigError::InvalidRefreshTokenTtl)?;

        let ws_ticket_ttl_secs = parse_bounded_u64(
            lookup(WS_TICKET_TTL_SECS_ENV),
            DEFAULT_WS_TICKET_TTL_SECS,
            MIN_WS_TICKET_TTL_SECS,
            MAX_WS_TICKET_TTL_SECS,
        )
        .map_err(ConfigError::InvalidWsTicketTtl)?;

        let presence_grace_secs = parse_bounded_u64(
            lookup(PRESENCE_GRACE_SECS_ENV),
            DEFAULT_PRESENCE_GRACE_SECS,
            MIN_PRESENCE_GRACE_SECS,
            MAX_PRESENCE_GRACE_SECS,
        )
        .map_err(ConfigError::InvalidPresenceGrace)?;

        let livekit_url_raw = lookup(LIVEKIT_URL_ENV)
            .map(|value| value.trim().to_owned())
            .unwrap_or_default();
        let livekit_url = validate_livekit_url(&livekit_url_raw)?;

        let livekit_api_key = lookup(LIVEKIT_API_KEY_ENV)
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .ok_or(ConfigError::MissingLivekitApiKey)?;

        let livekit_api_secret = lookup(LIVEKIT_API_SECRET_ENV)
            .filter(|value| !value.trim().is_empty())
            .ok_or(ConfigError::InvalidLivekitApiSecret)?;
        if livekit_api_secret.len() < MIN_LIVEKIT_API_SECRET_BYTES {
            return Err(ConfigError::InvalidLivekitApiSecret);
        }

        let voice_token_ttl_secs = parse_bounded_u64(
            lookup(VOICE_TOKEN_TTL_SECS_ENV),
            DEFAULT_VOICE_TOKEN_TTL_SECS,
            MIN_VOICE_TOKEN_TTL_SECS,
            MAX_VOICE_TOKEN_TTL_SECS,
        )
        .map_err(ConfigError::InvalidVoiceTokenTtl)?;

        let call_ring_timeout_secs = parse_bounded_u64(
            lookup(CALL_RING_TIMEOUT_SECS_ENV),
            DEFAULT_CALL_RING_TIMEOUT_SECS,
            MIN_CALL_RING_TIMEOUT_SECS,
            MAX_CALL_RING_TIMEOUT_SECS,
        )
        .map_err(ConfigError::InvalidCallRingTimeout)?;

        let web_session_cookies = parse_bool_flag(lookup(WEB_SESSION_COOKIES_ENV), false)
            .map_err(ConfigError::InvalidWebSessionCookies)?;

        let vapid_public = lookup(VAPID_PUBLIC_KEY_ENV)
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());
        let vapid_private = lookup(VAPID_PRIVATE_KEY_ENV)
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());
        let vapid_subject = lookup(VAPID_SUBJECT_ENV)
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());
        let web_push = match (vapid_public, vapid_private, vapid_subject) {
            (None, None, None) => None,
            (Some(public), Some(private), Some(subject)) => {
                let (public_key, private_key) =
                    crate::push::normalize_vapid_keypair(&public, &private)
                        .map_err(|_| ConfigError::InvalidVapidKeys)?;
                let valid_subject = (subject.starts_with("mailto:") && subject.len() > 7)
                    || (subject.starts_with("https://") && subject.len() > 8);
                if !valid_subject {
                    return Err(ConfigError::InvalidVapidSubject);
                }
                Some(WebPushConfig {
                    public_key,
                    private_key,
                    subject,
                })
            }
            _ => return Err(ConfigError::IncompleteWebPushConfig),
        };

        Ok(Self {
            host,
            port,
            database_url,
            environment,
            cors_origins,
            registration_code,
            jwt_secret,
            access_token_ttl_secs,
            refresh_token_ttl_days,
            ws_ticket_ttl: Duration::from_secs(ws_ticket_ttl_secs),
            presence_grace: Duration::from_secs(presence_grace_secs),
            ws_ping_interval: DEFAULT_WS_PING_INTERVAL,
            ws_pong_timeout: DEFAULT_WS_PONG_TIMEOUT,
            typing_coalesce_window: DEFAULT_TYPING_COALESCE_WINDOW,
            livekit_url,
            livekit_api_key,
            livekit_api_secret,
            voice_token_ttl_secs,
            call_ring_timeout: Duration::from_secs(call_ring_timeout_secs),
            web_session_cookies,
            web_push,
            rate_limits: RateLimits::default(),
        })
    }

    /// Socket address the HTTP listener should bind to.
    pub fn socket_addr(&self) -> SocketAddr {
        SocketAddr::new(self.host, self.port)
    }
}

/// Validate the public LiveKit URL: non-empty, absolute `ws://` or `wss://`
/// URL with a host. Returns the trimmed original string.
fn validate_livekit_url(raw: &str) -> Result<String, ConfigError> {
    if raw.is_empty() || raw.chars().any(|ch| ch.is_whitespace() || ch.is_control()) {
        return Err(ConfigError::InvalidLivekitUrl(raw.to_owned()));
    }
    let Some((_, rest)) = raw.split_once("://") else {
        return Err(ConfigError::InvalidLivekitUrl(raw.to_owned()));
    };
    if rest.is_empty() || rest.starts_with('/') {
        return Err(ConfigError::InvalidLivekitUrl(raw.to_owned()));
    }
    let parsed =
        url::Url::parse(raw).map_err(|_| ConfigError::InvalidLivekitUrl(raw.to_owned()))?;
    if !matches!(parsed.scheme(), "ws" | "wss") || parsed.host_str().is_none() {
        return Err(ConfigError::InvalidLivekitUrl(raw.to_owned()));
    }
    Ok(raw.to_owned())
}

/// Treat unset or whitespace-only values as absent and apply the default.
fn value_or_default(value: Option<String>, default: &str) -> String {
    match value {
        Some(value) if !value.trim().is_empty() => value.trim().to_owned(),
        _ => default.to_owned(),
    }
}

/// Parse an optional integer setting in `min..=max`, returning `raw` in the
/// error when the value is not an integer in that range.
fn parse_bounded_u64(
    value: Option<String>,
    default: u64,
    min: u64,
    max: u64,
) -> Result<u64, String> {
    let Some(raw) = value.filter(|value| !value.trim().is_empty()) else {
        return Ok(default);
    };
    match raw.trim().parse::<u64>() {
        Ok(parsed) if (min..=max).contains(&parsed) => Ok(parsed),
        _ => Err(raw),
    }
}

/// Parse an optional boolean flag: unset/blank/`false`/`0` -> `default`
/// (disabled), `true`/`1` -> enabled (case-insensitive after trim). Returns
/// the raw value in the error for anything else.
fn parse_bool_flag(value: Option<String>, default: bool) -> Result<bool, String> {
    let Some(raw) = value else {
        return Ok(default);
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(default);
    }
    match trimmed.to_ascii_lowercase().as_str() {
        "true" | "1" => Ok(true),
        "false" | "0" => Ok(false),
        _ => Err(raw),
    }
}

fn parse_cors_origins(raw: &str) -> Result<Vec<HeaderValue>, ConfigError> {
    let mut origins = Vec::new();
    for candidate in raw
        .split(',')
        .map(str::trim)
        .filter(|candidate| !candidate.is_empty())
    {
        let origin = parse_origin(candidate)
            .ok_or_else(|| ConfigError::InvalidCorsOrigin(candidate.to_owned()))?;
        origins.push(origin);
    }

    if origins.is_empty() {
        return Err(ConfigError::InvalidCorsOrigin(raw.to_owned()));
    }

    Ok(origins)
}

/// Accept only `scheme://authority` strings with no inner whitespace.
///
/// `HeaderValue::from_str` alone is too permissive for origins: it accepts
/// spaces and values without a scheme. Control characters and non-ASCII bytes
/// are still rejected by `HeaderValue::from_str` itself.
fn parse_origin(candidate: &str) -> Option<HeaderValue> {
    if candidate
        .chars()
        .any(|ch| ch.is_ascii_whitespace() || ch.is_control())
    {
        return None;
    }

    let (scheme, authority) = candidate.split_once("://")?;
    let mut scheme_chars = scheme.chars();
    let starts_with_letter = scheme_chars
        .next()
        .is_some_and(|ch| ch.is_ascii_alphabetic());
    let valid_scheme = starts_with_letter
        && scheme_chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '+' | '-' | '.'));
    if !valid_scheme || authority.is_empty() {
        return None;
    }

    HeaderValue::from_str(candidate).ok()
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::rate_limit::RateLimitConfig;

    const TEST_JWT_SECRET: &str = "0123456789abcdef0123456789abcdef";
    const TEST_LIVEKIT_URL: &str = "ws://127.0.0.1:7880";
    const TEST_LIVEKIT_API_KEY: &str = "devkey";
    const TEST_LIVEKIT_API_SECRET: &str = "vimto_dev_livekit_secret_0123456789abcdef";

    /// Base lookup providing the two required auth secrets and the LiveKit
    /// configuration; individual tests pass `DATABASE_URL` and any overrides.
    fn lookup_from(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let mut map: HashMap<String, String> = [
            (REGISTRATION_CODE_ENV, "test-invite-code"),
            (JWT_SECRET_ENV, TEST_JWT_SECRET),
            (LIVEKIT_URL_ENV, TEST_LIVEKIT_URL),
            (LIVEKIT_API_KEY_ENV, TEST_LIVEKIT_API_KEY),
            (LIVEKIT_API_SECRET_ENV, TEST_LIVEKIT_API_SECRET),
        ]
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect();
        for (key, value) in pairs {
            map.insert((*key).to_owned(), (*value).to_owned());
        }
        move |key| map.get(key).cloned()
    }

    fn defaults() -> Vec<HeaderValue> {
        DEFAULT_CORS_ORIGINS
            .split(',')
            .map(|origin| HeaderValue::from_str(origin).expect("default origin is valid"))
            .collect()
    }

    #[test]
    fn applies_defaults_when_only_required_vars_are_set() {
        let config = Config::from_lookup(lookup_from(&[(
            "DATABASE_URL",
            "postgres://vimto:vimto@localhost:5432/vimto",
        )]))
        .expect("config should be valid");

        assert_eq!(config.host, IpAddr::from([127, 0, 0, 1]));
        assert_eq!(config.port, 8080);
        assert_eq!(config.environment, Environment::Development);
        assert_eq!(
            config.database_url,
            "postgres://vimto:vimto@localhost:5432/vimto"
        );
        assert_eq!(config.cors_origins, defaults());
        assert_eq!(config.registration_code, "test-invite-code");
        assert_eq!(config.jwt_secret, TEST_JWT_SECRET);
        assert_eq!(config.access_token_ttl_secs, 900);
        assert_eq!(config.refresh_token_ttl_days, 30);
        assert_eq!(config.ws_ticket_ttl, Duration::from_secs(60));
        assert_eq!(config.presence_grace, Duration::from_secs(30));
        assert_eq!(config.ws_ping_interval, Duration::from_secs(25));
        assert_eq!(config.ws_pong_timeout, Duration::from_secs(75));
        assert_eq!(config.typing_coalesce_window, Duration::from_secs(3));
        assert_eq!(config.livekit_url, TEST_LIVEKIT_URL);
        assert_eq!(config.livekit_api_key, TEST_LIVEKIT_API_KEY);
        assert_eq!(config.livekit_api_secret, TEST_LIVEKIT_API_SECRET);
        assert_eq!(config.voice_token_ttl_secs, 600);
        assert_eq!(config.call_ring_timeout, Duration::from_secs(30));
        assert!(!config.web_session_cookies);
        assert_eq!(config.web_push, None);
        assert_eq!(config.rate_limits, RateLimits::default());
        assert_eq!(
            config.socket_addr(),
            "127.0.0.1:8080".parse().expect("addr literal is valid")
        );
    }

    #[test]
    fn missing_database_url_is_rejected() {
        let error = Config::from_lookup(lookup_from(&[])).expect_err("missing database url");
        assert_eq!(error, ConfigError::MissingDatabaseUrl);
    }

    #[test]
    fn blank_database_url_is_rejected() {
        let error =
            Config::from_lookup(lookup_from(&[("DATABASE_URL", "   ")])).expect_err("blank");
        assert_eq!(error, ConfigError::MissingDatabaseUrl);
    }

    #[test]
    fn missing_or_blank_registration_code_is_rejected() {
        let lookup_no_code = |key: &str| match key {
            DATABASE_URL_ENV => Some("postgres://localhost/vimto".to_owned()),
            JWT_SECRET_ENV => Some(TEST_JWT_SECRET.to_owned()),
            _ => None,
        };
        assert_eq!(
            Config::from_lookup(lookup_no_code).expect_err("missing code"),
            ConfigError::MissingRegistrationCode
        );
        assert_eq!(
            Config::from_lookup(lookup_from(&[
                ("DATABASE_URL", "postgres://localhost/vimto"),
                (REGISTRATION_CODE_ENV, "   "),
            ]))
            .expect_err("blank code"),
            ConfigError::MissingRegistrationCode
        );
    }

    #[test]
    fn missing_or_short_jwt_secret_is_rejected() {
        let lookup_no_secret = |key: &str| match key {
            DATABASE_URL_ENV => Some("postgres://localhost/vimto".to_owned()),
            REGISTRATION_CODE_ENV => Some("test-invite-code".to_owned()),
            _ => None,
        };
        assert_eq!(
            Config::from_lookup(lookup_no_secret).expect_err("missing secret"),
            ConfigError::InvalidJwtSecret
        );
        for short in ["", "   ", "too-short", "0123456789abcdef0123456789abcde"] {
            assert_eq!(
                Config::from_lookup(lookup_from(&[
                    ("DATABASE_URL", "postgres://localhost/vimto"),
                    (JWT_SECRET_ENV, short),
                ]))
                .expect_err("short secret"),
                ConfigError::InvalidJwtSecret,
                "secret {short:?} should be rejected"
            );
        }
        // Exactly 32 bytes is accepted.
        let config = Config::from_lookup(lookup_from(&[
            ("DATABASE_URL", "postgres://localhost/vimto"),
            (JWT_SECRET_ENV, "0123456789abcdef0123456789abcdef"),
        ]))
        .expect("32-byte secret is valid");
        assert_eq!(config.jwt_secret.len(), 32);
    }

    #[test]
    fn ttl_overrides_are_parsed_and_out_of_range_values_rejected() {
        let config = Config::from_lookup(lookup_from(&[
            ("DATABASE_URL", "postgres://localhost/vimto"),
            (ACCESS_TOKEN_TTL_SECS_ENV, "60"),
            (REFRESH_TOKEN_TTL_DAYS_ENV, "7"),
        ]))
        .expect("custom ttls");
        assert_eq!(config.access_token_ttl_secs, 60);
        assert_eq!(config.refresh_token_ttl_days, 7);

        // Inclusive upper bounds are accepted.
        let max = Config::from_lookup(lookup_from(&[
            ("DATABASE_URL", "postgres://localhost/vimto"),
            (ACCESS_TOKEN_TTL_SECS_ENV, "3600"),
            (REFRESH_TOKEN_TTL_DAYS_ENV, "365"),
        ]))
        .expect("max ttls");
        assert_eq!(max.access_token_ttl_secs, MAX_ACCESS_TOKEN_TTL_SECS);
        assert_eq!(max.refresh_token_ttl_days, MAX_REFRESH_TOKEN_TTL_DAYS);

        for bad in ["0", "-1", "abc", "1.5", "3601", "999999"] {
            let error = Config::from_lookup(lookup_from(&[
                ("DATABASE_URL", "postgres://localhost/vimto"),
                (ACCESS_TOKEN_TTL_SECS_ENV, bad),
            ]))
            .expect_err("bad access ttl");
            assert_eq!(error, ConfigError::InvalidAccessTokenTtl(bad.to_owned()));
            assert!(
                error.to_string().contains("between 1 and 3600"),
                "clear bounds message expected, got {error}"
            );
        }
        for bad in ["0", "-1", "abc", "1.5", "366", "999999"] {
            let error = Config::from_lookup(lookup_from(&[
                ("DATABASE_URL", "postgres://localhost/vimto"),
                (REFRESH_TOKEN_TTL_DAYS_ENV, bad),
            ]))
            .expect_err("bad refresh ttl");
            assert_eq!(error, ConfigError::InvalidRefreshTokenTtl(bad.to_owned()));
            assert!(
                error.to_string().contains("between 1 and 365"),
                "clear bounds message expected, got {error}"
            );
        }
    }

    #[test]
    fn ws_ticket_ttl_and_presence_grace_overrides_and_bounds() {
        let config = Config::from_lookup(lookup_from(&[
            ("DATABASE_URL", "postgres://localhost/vimto"),
            (WS_TICKET_TTL_SECS_ENV, "5"),
            (PRESENCE_GRACE_SECS_ENV, "1"),
        ]))
        .expect("min overrides accepted");
        assert_eq!(config.ws_ticket_ttl, Duration::from_secs(5));
        assert_eq!(config.presence_grace, Duration::from_secs(1));

        let config = Config::from_lookup(lookup_from(&[
            ("DATABASE_URL", "postgres://localhost/vimto"),
            (WS_TICKET_TTL_SECS_ENV, "300"),
            (PRESENCE_GRACE_SECS_ENV, "300"),
        ]))
        .expect("max overrides accepted");
        assert_eq!(config.ws_ticket_ttl, Duration::from_secs(300));
        assert_eq!(config.presence_grace, Duration::from_secs(300));

        for bad in ["0", "4", "301", "-1", "abc", "1.5"] {
            let error = Config::from_lookup(lookup_from(&[
                ("DATABASE_URL", "postgres://localhost/vimto"),
                (WS_TICKET_TTL_SECS_ENV, bad),
            ]))
            .expect_err("bad ws ticket ttl");
            assert_eq!(error, ConfigError::InvalidWsTicketTtl(bad.to_owned()));
            assert!(
                error.to_string().contains("between 5 and 300"),
                "clear bounds message expected, got {error}"
            );
        }
        for bad in ["0", "301", "-1", "abc", "1.5"] {
            let error = Config::from_lookup(lookup_from(&[
                ("DATABASE_URL", "postgres://localhost/vimto"),
                (PRESENCE_GRACE_SECS_ENV, bad),
            ]))
            .expect_err("bad presence grace");
            assert_eq!(error, ConfigError::InvalidPresenceGrace(bad.to_owned()));
            assert!(
                error.to_string().contains("between 1 and 300"),
                "clear bounds message expected, got {error}"
            );
        }
    }

    #[test]
    fn livekit_config_is_required_and_validated() {
        // Valid dev and production-style URLs.
        for good in [
            "ws://127.0.0.1:7880",
            "wss://livekit.example.com",
            " wss://livekit.example.com/ ",
        ] {
            let config = Config::from_lookup(lookup_from(&[
                ("DATABASE_URL", "postgres://localhost/vimto"),
                (LIVEKIT_URL_ENV, good),
            ]))
            .unwrap_or_else(|error| panic!("url {good:?} should be valid: {error}"));
            assert_eq!(config.livekit_url, good.trim());
        }

        // Missing, blank, wrong scheme, or hostless LiveKit URL.
        for bad in [
            None,
            Some(""),
            Some("   "),
            Some("http://127.0.0.1:7880"),
            Some("https://livekit.example.com"),
            Some("not-a-url"),
            Some("ws://"),
            Some("wss:///path"),
            Some("ws://livekit example.com"),
        ] {
            let lookup = |key: &str| match key {
                DATABASE_URL_ENV => Some("postgres://localhost/vimto".to_owned()),
                REGISTRATION_CODE_ENV => Some("test-invite-code".to_owned()),
                JWT_SECRET_ENV => Some(TEST_JWT_SECRET.to_owned()),
                LIVEKIT_API_KEY_ENV => Some(TEST_LIVEKIT_API_KEY.to_owned()),
                LIVEKIT_API_SECRET_ENV => Some(TEST_LIVEKIT_API_SECRET.to_owned()),
                LIVEKIT_URL_ENV => bad.map(str::to_owned),
                _ => None,
            };
            let error = Config::from_lookup(lookup).expect_err("bad LiveKit URL must fail");
            assert!(
                matches!(error, ConfigError::InvalidLivekitUrl(_)),
                "unexpected error for {bad:?}: {error}"
            );
        }

        // Missing/blank API key.
        for key in [None, Some(""), Some("   ")] {
            let lookup = |name: &str| match name {
                DATABASE_URL_ENV => Some("postgres://localhost/vimto".to_owned()),
                REGISTRATION_CODE_ENV => Some("test-invite-code".to_owned()),
                JWT_SECRET_ENV => Some(TEST_JWT_SECRET.to_owned()),
                LIVEKIT_URL_ENV => Some(TEST_LIVEKIT_URL.to_owned()),
                LIVEKIT_API_SECRET_ENV => Some(TEST_LIVEKIT_API_SECRET.to_owned()),
                LIVEKIT_API_KEY_ENV => key.map(str::to_owned),
                _ => None,
            };
            assert_eq!(
                Config::from_lookup(lookup).expect_err("bad API key"),
                ConfigError::MissingLivekitApiKey
            );
        }

        // Missing, blank, or short API secret.
        for secret in [
            None,
            Some(""),
            Some("   "),
            Some("too-short"),
            Some("0123456789abcdef0123456789abcde"),
        ] {
            let lookup = |name: &str| match name {
                DATABASE_URL_ENV => Some("postgres://localhost/vimto".to_owned()),
                REGISTRATION_CODE_ENV => Some("test-invite-code".to_owned()),
                JWT_SECRET_ENV => Some(TEST_JWT_SECRET.to_owned()),
                LIVEKIT_URL_ENV => Some(TEST_LIVEKIT_URL.to_owned()),
                LIVEKIT_API_KEY_ENV => Some(TEST_LIVEKIT_API_KEY.to_owned()),
                LIVEKIT_API_SECRET_ENV => secret.map(str::to_owned),
                _ => None,
            };
            assert_eq!(
                Config::from_lookup(lookup).expect_err("bad API secret"),
                ConfigError::InvalidLivekitApiSecret,
                "secret {secret:?} should be rejected"
            );
        }
        // Exactly 32 bytes is accepted.
        let min = Config::from_lookup(lookup_from(&[
            ("DATABASE_URL", "postgres://localhost/vimto"),
            (LIVEKIT_API_SECRET_ENV, "0123456789abcdef0123456789abcdef"),
        ]))
        .expect("32-byte secret valid");
        assert_eq!(min.livekit_api_secret.len(), 32);
    }

    #[test]
    fn voice_token_ttl_overrides_and_bounds() {
        let min = Config::from_lookup(lookup_from(&[
            ("DATABASE_URL", "postgres://localhost/vimto"),
            (VOICE_TOKEN_TTL_SECS_ENV, "30"),
        ]))
        .expect("min ttl");
        assert_eq!(min.voice_token_ttl_secs, 30);
        let max = Config::from_lookup(lookup_from(&[
            ("DATABASE_URL", "postgres://localhost/vimto"),
            (VOICE_TOKEN_TTL_SECS_ENV, "3600"),
        ]))
        .expect("max ttl");
        assert_eq!(max.voice_token_ttl_secs, 3600);

        for bad in ["0", "29", "3601", "-1", "abc", "1.5"] {
            let error = Config::from_lookup(lookup_from(&[
                ("DATABASE_URL", "postgres://localhost/vimto"),
                (VOICE_TOKEN_TTL_SECS_ENV, bad),
            ]))
            .expect_err("bad voice ttl");
            assert_eq!(error, ConfigError::InvalidVoiceTokenTtl(bad.to_owned()));
            assert!(
                error.to_string().contains("between 30 and 3600"),
                "clear bounds message expected, got {error}"
            );
        }
    }

    #[test]
    fn call_ring_timeout_overrides_and_bounds() {
        let min = Config::from_lookup(lookup_from(&[
            ("DATABASE_URL", "postgres://localhost/vimto"),
            (CALL_RING_TIMEOUT_SECS_ENV, "5"),
        ]))
        .expect("min call ring timeout");
        assert_eq!(min.call_ring_timeout, Duration::from_secs(5));
        let max = Config::from_lookup(lookup_from(&[
            ("DATABASE_URL", "postgres://localhost/vimto"),
            (CALL_RING_TIMEOUT_SECS_ENV, "120"),
        ]))
        .expect("max call ring timeout");
        assert_eq!(max.call_ring_timeout, Duration::from_secs(120));

        for bad in ["0", "4", "121", "-1", "abc", "1.5"] {
            let error = Config::from_lookup(lookup_from(&[
                ("DATABASE_URL", "postgres://localhost/vimto"),
                (CALL_RING_TIMEOUT_SECS_ENV, bad),
            ]))
            .expect_err("bad call ring timeout");
            assert_eq!(error, ConfigError::InvalidCallRingTimeout(bad.to_owned()));
            assert!(
                error.to_string().contains("between 5 and 120"),
                "clear bounds message expected, got {error}"
            );
        }
    }

    #[test]
    fn web_session_cookies_flag_parses_and_rejects_invalid() {
        // Unset -> disabled.
        let unset = Config::from_lookup(lookup_from(&[(
            "DATABASE_URL",
            "postgres://localhost/vimto",
        )]))
        .expect("default config");
        assert!(!unset.web_session_cookies);

        for disabled in [None, Some(""), Some("   "), Some("false"), Some("0")] {
            let config = match disabled {
                None => Config::from_lookup(lookup_from(&[(
                    "DATABASE_URL",
                    "postgres://localhost/vimto",
                )]))
                .expect("unset valid"),
                Some(value) => Config::from_lookup(lookup_from(&[
                    ("DATABASE_URL", "postgres://localhost/vimto"),
                    (WEB_SESSION_COOKIES_ENV, value),
                ]))
                .unwrap_or_else(|error| panic!("{value:?} should be valid: {error}")),
            };
            assert!(
                !config.web_session_cookies,
                "{disabled:?} should disable cookies"
            );
        }
        for disabled in ["false", "FALSE", " False ", "0"] {
            let config = Config::from_lookup(lookup_from(&[
                ("DATABASE_URL", "postgres://localhost/vimto"),
                (WEB_SESSION_COOKIES_ENV, disabled),
            ]))
            .expect("valid false flag");
            assert!(!config.web_session_cookies, "{disabled:?} should disable");
        }
        for enabled in ["true", "TRUE", " True ", "1"] {
            let config = Config::from_lookup(lookup_from(&[
                ("DATABASE_URL", "postgres://localhost/vimto"),
                (WEB_SESSION_COOKIES_ENV, enabled),
            ]))
            .expect("valid true flag");
            assert!(config.web_session_cookies, "{enabled:?} should enable");
        }
        for bad in ["yes", "no", "on", "off", "2", "truthy", "falsely"] {
            let error = Config::from_lookup(lookup_from(&[
                ("DATABASE_URL", "postgres://localhost/vimto"),
                (WEB_SESSION_COOKIES_ENV, bad),
            ]))
            .expect_err("invalid web session cookie flag");
            assert_eq!(error, ConfigError::InvalidWebSessionCookies(bad.to_owned()));
            assert!(
                error.to_string().contains("true, false, 1, or 0"),
                "clear error message expected, got {error}"
            );
        }
    }

    fn vapid_test_keypair() -> (String, String) {
        use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
        use p256::ecdsa::SigningKey;

        let signing = SigningKey::random(&mut rand::rngs::OsRng);
        let public = signing.verifying_key().to_encoded_point(false);
        (
            URL_SAFE_NO_PAD.encode(public.as_bytes()),
            URL_SAFE_NO_PAD.encode(signing.to_bytes()),
        )
    }

    fn web_push_lookup(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let base = [
            (REGISTRATION_CODE_ENV, "test-invite-code"),
            (JWT_SECRET_ENV, TEST_JWT_SECRET),
            (LIVEKIT_URL_ENV, TEST_LIVEKIT_URL),
            (LIVEKIT_API_KEY_ENV, TEST_LIVEKIT_API_KEY),
            (LIVEKIT_API_SECRET_ENV, TEST_LIVEKIT_API_SECRET),
        ];
        let mut map: HashMap<String, String> = base
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value.to_owned()))
            .collect();
        map.insert(
            DATABASE_URL_ENV.to_owned(),
            "postgres://localhost/vimto".to_owned(),
        );
        for (key, value) in pairs {
            map.insert((*key).to_owned(), (*value).to_owned());
        }
        move |key| map.get(key).cloned()
    }

    #[test]
    fn web_push_config_validation_cases() {
        use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};

        // Unset (and whitespace-only blanks) -> disabled.
        let config = Config::from_lookup(web_push_lookup(&[])).expect("disabled config");
        assert_eq!(config.web_push, None);
        let config = Config::from_lookup(web_push_lookup(&[
            (VAPID_PUBLIC_KEY_ENV, "  "),
            (VAPID_PRIVATE_KEY_ENV, ""),
            (VAPID_SUBJECT_ENV, ""),
        ]))
        .expect("blank config");
        assert_eq!(config.web_push, None);

        let (public, private) = vapid_test_keypair();
        assert_eq!(public.len(), 87);
        assert_eq!(private.len(), 43);

        // Partially set -> config error (any non-empty subset).
        let partial_cases = [
            vec![(VAPID_PUBLIC_KEY_ENV, public.as_str())],
            vec![(VAPID_PRIVATE_KEY_ENV, private.as_str())],
            vec![(VAPID_SUBJECT_ENV, "mailto:dev@vimto.local")],
            vec![
                (VAPID_PUBLIC_KEY_ENV, public.as_str()),
                (VAPID_PRIVATE_KEY_ENV, private.as_str()),
            ],
            vec![
                (VAPID_PUBLIC_KEY_ENV, public.as_str()),
                (VAPID_SUBJECT_ENV, "mailto:dev@vimto.local"),
            ],
            vec![
                (VAPID_PRIVATE_KEY_ENV, private.as_str()),
                (VAPID_SUBJECT_ENV, "mailto:dev@vimto.local"),
            ],
        ];
        for pairs in partial_cases {
            let error = Config::from_lookup(web_push_lookup(&pairs))
                .expect_err("partial VAPID config must fail");
            assert_eq!(error, ConfigError::IncompleteWebPushConfig, "{pairs:?}");
        }

        // Valid fixture: padded/unpadded base64url normalized to 87/43 chars.
        let padded_public = format!("{public}=");
        let padded_private = format!("{private}=");
        let config = Config::from_lookup(web_push_lookup(&[
            (VAPID_PUBLIC_KEY_ENV, &format!("  {padded_public}  ")),
            (VAPID_PRIVATE_KEY_ENV, &padded_private),
            (VAPID_SUBJECT_ENV, "mailto:dev@vimto.local"),
        ]))
        .expect("valid web push config");
        let web_push = config.web_push.clone().expect("web push enabled");
        assert_eq!(web_push.public_key, public);
        assert_eq!(web_push.public_key.len(), 87);
        assert_eq!(web_push.private_key, private);
        assert_eq!(web_push.private_key.len(), 43);
        assert_eq!(web_push.subject, "mailto:dev@vimto.local");
        let debug = format!("{config:?}");
        assert!(!debug.contains(&private));
        assert!(debug.contains("[redacted]"));
        let push_debug = format!("{web_push:?}");
        assert!(!push_debug.contains(&private));
        assert!(push_debug.contains(&public));

        // https subject accepted too.
        let config = Config::from_lookup(web_push_lookup(&[
            (VAPID_PUBLIC_KEY_ENV, &public),
            (VAPID_PRIVATE_KEY_ENV, &private),
            (VAPID_SUBJECT_ENV, "https://vimto.example/contact"),
        ]))
        .expect("https subject valid");
        assert_eq!(
            config.web_push.expect("enabled").subject,
            "https://vimto.example/contact"
        );

        // Invalid public keys.
        let all_04 = URL_SAFE_NO_PAD.encode([0x04u8; 65]);
        let mut wrong_prefix_bytes = [0x04u8; 65];
        wrong_prefix_bytes[0] = 0x03;
        let wrong_prefix = URL_SAFE_NO_PAD.encode(wrong_prefix_bytes);
        let short_public = URL_SAFE_NO_PAD.encode([0x04u8; 64]);
        for bad_public in ["not-base64!", &short_public, &all_04, &wrong_prefix] {
            let error = Config::from_lookup(web_push_lookup(&[
                (VAPID_PUBLIC_KEY_ENV, bad_public),
                (VAPID_PRIVATE_KEY_ENV, &private),
                (VAPID_SUBJECT_ENV, "mailto:dev@vimto.local"),
            ]))
            .expect_err("invalid public key");
            assert_eq!(error, ConfigError::InvalidVapidKeys);
        }

        // Invalid private keys: wrong length, non-base64, zero scalar, mismatch.
        let (_other_public, other_private) = vapid_test_keypair();
        let short_private = URL_SAFE_NO_PAD.encode([1u8; 31]);
        let zero_private = URL_SAFE_NO_PAD.encode([0u8; 32]);
        for bad_private in ["not-base64!", &short_private, &zero_private, &other_private] {
            let error = Config::from_lookup(web_push_lookup(&[
                (VAPID_PUBLIC_KEY_ENV, &public),
                (VAPID_PRIVATE_KEY_ENV, bad_private),
                (VAPID_SUBJECT_ENV, "mailto:dev@vimto.local"),
            ]))
            .expect_err("invalid private key");
            assert_eq!(error, ConfigError::InvalidVapidKeys);
        }

        // Invalid subjects.
        for bad_subject in [
            "",
            "   ",
            "http://example.com",
            "mailto:",
            "https://",
            "dev@example.com",
        ] {
            let error = Config::from_lookup(web_push_lookup(&[
                (VAPID_PUBLIC_KEY_ENV, &public),
                (VAPID_PRIVATE_KEY_ENV, &private),
                (VAPID_SUBJECT_ENV, bad_subject),
            ]))
            .expect_err("invalid VAPID subject");
            // Empty/blank subject counts as unset -> incomplete config.
            if bad_subject.trim().is_empty() {
                assert_eq!(error, ConfigError::IncompleteWebPushConfig);
            } else {
                assert_eq!(error, ConfigError::InvalidVapidSubject);
            }
        }
    }

    #[test]
    fn production_requires_explicit_cors_origins_but_development_uses_defaults() {
        // Development keeps the current default allowlist.
        let dev = Config::from_lookup(lookup_from(&[
            ("DATABASE_URL", "postgres://localhost/vimto"),
            (ENVIRONMENT_ENV, "development"),
        ]))
        .expect("dev defaults");
        assert_eq!(dev.cors_origins, defaults());

        // Production with unset or blank origins fails fast.
        for origins in [None, Some(""), Some("   ")] {
            let lookup = |key: &str| match key {
                DATABASE_URL_ENV => Some("postgres://localhost/vimto".to_owned()),
                REGISTRATION_CODE_ENV => Some("test-invite-code".to_owned()),
                JWT_SECRET_ENV => Some(TEST_JWT_SECRET.to_owned()),
                ENVIRONMENT_ENV => Some("production".to_owned()),
                CORS_ORIGINS_ENV => origins.map(str::to_owned),
                _ => None,
            };
            assert_eq!(
                Config::from_lookup(lookup).expect_err("prod needs explicit origins"),
                ConfigError::MissingProductionCorsOrigins,
                "origins {origins:?} should be rejected in production"
            );
        }

        // Production with an explicit allowlist is accepted.
        let prod = Config::from_lookup(lookup_from(&[
            ("DATABASE_URL", "postgres://localhost/vimto"),
            (ENVIRONMENT_ENV, "production"),
            (
                CORS_ORIGINS_ENV,
                "https://chat.example.com,tauri://localhost",
            ),
        ]))
        .expect("prod with origins");
        assert_eq!(prod.environment, Environment::Production);
        assert_eq!(
            prod.cors_origins,
            vec![
                HeaderValue::from_static("https://chat.example.com"),
                HeaderValue::from_static("tauri://localhost"),
            ]
        );
    }

    #[test]
    fn debug_output_redacts_secrets() {
        let config = Config::from_lookup(lookup_from(&[(
            "DATABASE_URL",
            "postgres://vimto:supersecret@localhost:5432/vimto",
        )]))
        .expect("config");
        let debug = format!("{config:?}");
        assert!(!debug.contains("supersecret"));
        assert!(!debug.contains(TEST_JWT_SECRET));
        assert!(!debug.contains("test-invite-code"));
        assert!(!debug.contains(TEST_LIVEKIT_API_SECRET));
        assert!(debug.contains("[redacted]"));
    }

    #[test]
    fn invalid_port_is_rejected() {
        for bad_port in ["not-a-port", "70000", "-1", "8080.5"] {
            let error = Config::from_lookup(lookup_from(&[
                ("DATABASE_URL", "postgres://localhost/vimto"),
                ("VIMTO_PORT", bad_port),
            ]))
            .expect_err("invalid port should fail");
            assert_eq!(error, ConfigError::InvalidPort(bad_port.to_owned()));
        }
    }

    #[test]
    fn invalid_environment_is_rejected() {
        let error = Config::from_lookup(lookup_from(&[
            ("DATABASE_URL", "postgres://localhost/vimto"),
            ("VIMTO_ENV", "staging"),
        ]))
        .expect_err("invalid environment should fail");
        assert_eq!(error, ConfigError::InvalidEnvironment("staging".to_owned()));
    }

    #[test]
    fn production_environment_is_accepted() {
        let config = Config::from_lookup(lookup_from(&[
            ("DATABASE_URL", "postgres://localhost/vimto"),
            ("VIMTO_ENV", "production"),
            ("VIMTO_HOST", "0.0.0.0"),
            ("VIMTO_PORT", "9090"),
            ("VIMTO_CORS_ORIGINS", "https://chat.example.com"),
        ]))
        .expect("production config should be valid");

        assert_eq!(config.environment, Environment::Production);
        assert_eq!(config.host, IpAddr::from([0, 0, 0, 0]));
        assert_eq!(config.port, 9090);
    }

    #[test]
    fn custom_origins_are_parsed_as_comma_separated_list() {
        let config = Config::from_lookup(lookup_from(&[
            ("DATABASE_URL", "postgres://localhost/vimto"),
            (
                "VIMTO_CORS_ORIGINS",
                "https://chat.example.com, http://localhost:1420 ,tauri://localhost",
            ),
        ]))
        .expect("custom origins should be valid");

        assert_eq!(
            config.cors_origins,
            vec![
                HeaderValue::from_static("https://chat.example.com"),
                HeaderValue::from_static("http://localhost:1420"),
                HeaderValue::from_static("tauri://localhost"),
            ]
        );
    }

    #[test]
    fn invalid_origin_is_rejected() {
        let bad_origins = [
            "http://bad origin",
            "not-a-url",
            "localhost:1420",
            "http://",
            "://localhost",
            "1http://localhost",
            "http://ex\u{e4}mple.com",
            "http://local\nhost",
        ];

        for bad_origin in bad_origins {
            let raw = format!("http://localhost:1420,{bad_origin}");
            let error = Config::from_lookup(lookup_from(&[
                ("DATABASE_URL", "postgres://localhost/vimto"),
                ("VIMTO_CORS_ORIGINS", raw.as_str()),
            ]))
            .expect_err("invalid origin should fail");

            assert_eq!(
                error,
                ConfigError::InvalidCorsOrigin(bad_origin.to_owned()),
                "unexpected error for {bad_origin:?}"
            );
        }
    }

    #[test]
    fn invalid_host_is_rejected() {
        let error = Config::from_lookup(lookup_from(&[
            ("DATABASE_URL", "postgres://localhost/vimto"),
            ("VIMTO_HOST", "localhost"),
        ]))
        .expect_err("hostname is not an IP address");

        assert_eq!(error, ConfigError::InvalidHost("localhost".to_owned()));
    }

    #[test]
    fn rate_limits_can_be_customized_for_tests() {
        let mut config = Config::from_lookup(lookup_from(&[(
            "DATABASE_URL",
            "postgres://localhost/vimto",
        )]))
        .expect("config");
        assert_eq!(
            config.rate_limits.login_per_ip,
            RateLimitConfig::new(10, 300)
        );
        config.rate_limits.login_per_ip = RateLimitConfig::new(2, 300);
        config.access_token_ttl_secs = 1;
        assert_eq!(config.rate_limits.login_per_ip.max_requests, 2);
        assert_eq!(config.access_token_ttl_secs, 1);
    }
}
