//! Authentication request and response wire types.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::user::PublicUser;

/// Request body for `POST /v1/auth/register`.
///
/// `registration_code` is optional at the deserialization layer so that a
/// missing code is reported as `403 FORBIDDEN` ("Invalid registration code")
/// rather than a generic malformed-body error.
#[derive(Clone, PartialEq, Eq, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub display_name: String,
    pub password: String,
    #[serde(default)]
    pub registration_code: Option<String>,
}

impl fmt::Debug for RegisterRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RegisterRequest")
            .field("username", &self.username)
            .field("display_name", &self.display_name)
            .field("password", &"[redacted]")
            .field(
                "registration_code",
                &self.registration_code.as_ref().map(|_| "[redacted]"),
            )
            .finish()
    }
}

/// Request body for `POST /v1/auth/login`.
#[derive(Clone, PartialEq, Eq, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

impl fmt::Debug for LoginRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoginRequest")
            .field("username", &self.username)
            .field("password", &"[redacted]")
            .finish()
    }
}

/// Request body for `POST /v1/auth/refresh`.
///
/// `refresh_token` is optional at the deserialization layer so cookie-based
/// web sessions can send `{}` and native clients can still provide the token
/// in the JSON body (body token wins when both are present).
#[derive(Clone, PartialEq, Eq, Deserialize)]
pub struct RefreshRequest {
    #[serde(default)]
    pub refresh_token: Option<String>,
}

impl fmt::Debug for RefreshRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RefreshRequest")
            .field("refresh_token", &"[redacted]")
            .finish()
    }
}

/// Request body for `POST /v1/auth/logout`.
///
/// `refresh_token` is optional at the deserialization layer so cookie-based
/// web sessions can send `{}`; body tokens still take precedence.
#[derive(Clone, PartialEq, Eq, Deserialize)]
pub struct LogoutRequest {
    #[serde(default)]
    pub refresh_token: Option<String>,
}

impl fmt::Debug for LogoutRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LogoutRequest")
            .field("refresh_token", &"[redacted]")
            .finish()
    }
}

/// Envelope returned for the current/updated/fetched public user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserResponse {
    pub user: PublicUser,
}

/// Response body for login and refresh.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub expires_in: u64,
    pub user: PublicUser,
}

impl fmt::Debug for TokenResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TokenResponse")
            .field("access_token", &"[redacted]")
            .field("refresh_token", &"[redacted]")
            .field("token_type", &self.token_type)
            .field("expires_in", &self.expires_in)
            .field("user", &self.user)
            .finish()
    }
}

/// Response body for `POST /v1/auth/ws-ticket`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WsTicketResponse {
    /// Opaque single-use WebSocket ticket (32 random bytes, base64url no
    /// padding). Never logged.
    pub ticket: String,
    /// Ticket lifetime in seconds.
    pub expires_in: u64,
}

impl fmt::Debug for WsTicketResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WsTicketResponse")
            .field("ticket", &"[redacted]")
            .field("expires_in", &self.expires_in)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use chrono::DateTime;
    use serde_json::json;
    use uuid::Uuid;

    use super::*;

    fn sample_user() -> PublicUser {
        PublicUser {
            id: Uuid::nil(),
            username: "ada".to_owned(),
            display_name: "Ada".to_owned(),
            avatar_url: None,
            bio: None,
            created_at: DateTime::from_timestamp(0, 0).expect("timestamp"),
        }
    }

    #[test]
    fn request_debug_impls_redact_secrets_but_keep_usernames() {
        let register: RegisterRequest = serde_json::from_value(json!({
            "username": "ada",
            "display_name": "Ada",
            "password": "register-secret-password",
            "registration_code": "register-secret-code"
        }))
        .expect("valid");
        let debug = format!("{register:?}");
        assert!(!debug.contains("register-secret-password"));
        assert!(!debug.contains("register-secret-code"));
        assert!(debug.contains("ada"));
        assert!(debug.contains("Ada"));
        assert!(debug.contains("[redacted]"));

        let login: LoginRequest = serde_json::from_value(json!({
            "username": "ada",
            "password": "login-secret-password"
        }))
        .expect("valid");
        let debug = format!("{login:?}");
        assert!(!debug.contains("login-secret-password"));
        assert!(debug.contains("ada"));
        assert!(debug.contains("[redacted]"));

        let refresh: RefreshRequest = serde_json::from_value(json!({
            "refresh_token": "secret-refresh-token"
        }))
        .expect("valid");
        assert_eq!(
            refresh.refresh_token.as_deref(),
            Some("secret-refresh-token")
        );
        let debug = format!("{refresh:?}");
        assert!(!debug.contains("secret-refresh-token"));
        assert!(debug.contains("[redacted]"));

        let logout: LogoutRequest = serde_json::from_value(json!({
            "refresh_token": "secret-logout-token"
        }))
        .expect("valid");
        assert_eq!(logout.refresh_token.as_deref(), Some("secret-logout-token"));
        let debug = format!("{logout:?}");
        assert!(!debug.contains("secret-logout-token"));
        assert!(debug.contains("[redacted]"));

        // `refresh_token` is optional so cookie-only web sessions can send `{}`.
        let refresh_empty: RefreshRequest =
            serde_json::from_value(json!({})).expect("missing refresh_token allowed");
        assert_eq!(refresh_empty.refresh_token, None);
        let logout_empty: LogoutRequest =
            serde_json::from_value(json!({})).expect("missing refresh_token allowed");
        assert_eq!(logout_empty.refresh_token, None);
        let refresh_null: RefreshRequest = serde_json::from_value(json!({
            "refresh_token": null
        }))
        .expect("null refresh_token allowed");
        assert_eq!(refresh_null.refresh_token, None);
    }

    #[test]
    fn token_response_debug_redacts_tokens_but_keeps_user_and_metadata() {
        let response = TokenResponse {
            access_token: "secret-access-token".to_owned(),
            refresh_token: "secret-refresh-token".to_owned(),
            token_type: "Bearer".to_owned(),
            expires_in: 900,
            user: sample_user(),
        };
        let debug = format!("{response:?}");
        assert!(!debug.contains("secret-access-token"));
        assert!(!debug.contains("secret-refresh-token"));
        assert!(debug.contains("Bearer"));
        assert!(debug.contains("900"));
        assert!(debug.contains("ada"));
        assert!(debug.contains("[redacted]"));
    }

    #[test]
    fn ws_ticket_response_debug_redacts_ticket() {
        let response = WsTicketResponse {
            ticket: "secret-ws-ticket-value".to_owned(),
            expires_in: 60,
        };
        let debug = format!("{response:?}");
        assert!(!debug.contains("secret-ws-ticket-value"));
        assert!(debug.contains("60"));
        assert!(debug.contains("[redacted]"));
        let value = serde_json::to_value(&response).expect("serialize");
        assert_eq!(sorted_keys_of(&value), vec!["expires_in", "ticket"]);
    }

    fn sorted_keys_of(value: &serde_json::Value) -> Vec<String> {
        let mut keys: Vec<String> = value.as_object().expect("object").keys().cloned().collect();
        keys.sort();
        keys
    }
}
