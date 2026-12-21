//! Environment-driven configuration for the Vimto API server.
//!
//! Configuration is parsed in [`Config::from_lookup`], which takes a key/value
//! lookup closure rather than reading the process environment directly. That
//! keeps [`Config::from_env`] a thin wrapper and makes every parsing rule
//! unit-testable without mutating global process state.

use std::{fmt, net::IpAddr, net::SocketAddr, str::FromStr};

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
            MAX_ACCESS_TOKEN_TTL_SECS,
        )
        .map_err(ConfigError::InvalidAccessTokenTtl)?;

        let refresh_token_ttl_days = parse_bounded_u64(
            lookup(REFRESH_TOKEN_TTL_DAYS_ENV),
            DEFAULT_REFRESH_TOKEN_TTL_DAYS,
            MAX_REFRESH_TOKEN_TTL_DAYS,
        )
        .map_err(ConfigError::InvalidRefreshTokenTtl)?;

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
            rate_limits: RateLimits::default(),
        })
    }

    /// Socket address the HTTP listener should bind to.
    pub fn socket_addr(&self) -> SocketAddr {
        SocketAddr::new(self.host, self.port)
    }
}

/// Treat unset or whitespace-only values as absent and apply the default.
fn value_or_default(value: Option<String>, default: &str) -> String {
    match value {
        Some(value) if !value.trim().is_empty() => value.trim().to_owned(),
        _ => default.to_owned(),
    }
}

/// Parse an optional integer setting in `1..=max`, returning `raw` in the
/// error when the value is not an integer in that range.
fn parse_bounded_u64(value: Option<String>, default: u64, max: u64) -> Result<u64, String> {
    let Some(raw) = value.filter(|value| !value.trim().is_empty()) else {
        return Ok(default);
    };
    match raw.trim().parse::<u64>() {
        Ok(parsed) if (1..=max).contains(&parsed) => Ok(parsed),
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

    /// Base lookup providing the two required auth secrets; individual tests
    /// pass `DATABASE_URL` and any overrides.
    fn lookup_from(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let mut map: HashMap<String, String> = [
            (REGISTRATION_CODE_ENV, "test-invite-code"),
            (JWT_SECRET_ENV, TEST_JWT_SECRET),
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
