//! Environment-driven configuration for the Vimto API server.
//!
//! Configuration is parsed in [`Config::from_lookup`], which takes a key/value
//! lookup closure rather than reading the process environment directly. That
//! keeps [`Config::from_env`] a thin wrapper and makes every parsing rule
//! unit-testable without mutating global process state.

use std::{fmt, net::IpAddr, net::SocketAddr, str::FromStr};

use axum::http::HeaderValue;
use thiserror::Error;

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

/// Default bind address (loopback only).
pub const DEFAULT_HOST: &str = "127.0.0.1";
/// Default bind port.
pub const DEFAULT_PORT: u16 = 8080;
/// Default runtime environment.
pub const DEFAULT_ENVIRONMENT: Environment = Environment::Development;
/// Default CORS origins: the Tauri dev server plus packaged Tauri webviews.
pub const DEFAULT_CORS_ORIGINS: &str =
    "http://localhost:1420,tauri://localhost,https://tauri.localhost,http://tauri.localhost";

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
}

/// Validated server configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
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
    /// `DATABASE_URL` is required and must be non-blank.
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

        let cors_raw = value_or_default(lookup(CORS_ORIGINS_ENV), DEFAULT_CORS_ORIGINS);
        let cors_origins = parse_cors_origins(&cors_raw)?;

        Ok(Self {
            host,
            port,
            database_url,
            environment,
            cors_origins,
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

    fn lookup_from(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect();
        move |key| map.get(key).cloned()
    }

    fn defaults() -> Vec<HeaderValue> {
        DEFAULT_CORS_ORIGINS
            .split(',')
            .map(|origin| HeaderValue::from_str(origin).expect("default origin is valid"))
            .collect()
    }

    #[test]
    fn applies_defaults_when_only_database_url_is_set() {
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
}
