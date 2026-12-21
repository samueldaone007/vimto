//! Manual refresh-cookie helpers (no cookie crate dependency).
//!
//! When web session cookies are enabled, `POST /v1/auth/login` and
//! `POST /v1/auth/refresh` set `vimto_refresh` as an `HttpOnly; Secure;
//! SameSite=Lax` cookie scoped to `/v1/auth`. Browsers send it automatically
//! on refresh/logout; native clients continue using JSON body tokens.

use axum::http::{HeaderMap, header};

/// Name of the refresh-token cookie.
pub const REFRESH_COOKIE_NAME: &str = "vimto_refresh";
/// Cookie path scope (only refresh/login/logout auth routes).
pub const REFRESH_COOKIE_PATH: &str = "/v1/auth";
/// Clearing cookie value (`Max-Age=0`), with the same attributes as the
/// session cookie so browsers overwrite the right cookie.
pub const CLEAR_REFRESH_COOKIE_HEADER: &str =
    "vimto_refresh=; HttpOnly; Secure; SameSite=Lax; Path=/v1/auth; Max-Age=0";

/// Serialize the `Set-Cookie` header value for a refresh token.
pub fn refresh_cookie_header(token: &str, max_age_secs: u64) -> String {
    format!(
        "{REFRESH_COOKIE_NAME}={token}; HttpOnly; Secure; SameSite=Lax; Path={REFRESH_COOKIE_PATH}; Max-Age={max_age_secs}"
    )
}

/// Serialize the clearing `Set-Cookie` header value (`Max-Age=0`).
pub fn clear_refresh_cookie_header() -> String {
    CLEAR_REFRESH_COOKIE_HEADER.to_owned()
}

/// Extract a non-empty `vimto_refresh` value from one `Cookie` header value.
///
/// Splits on `;`, trims whitespace around names and values, ignores other
/// cookies, and returns the first non-empty `vimto_refresh` value.
pub fn refresh_token_from_cookie_header(header: &str) -> Option<String> {
    for pair in header.split(';') {
        let pair = pair.trim();
        if pair.is_empty() {
            continue;
        }
        let Some((name, value)) = pair.split_once('=') else {
            continue;
        };
        if name.trim() == REFRESH_COOKIE_NAME {
            let value = value.trim();
            if !value.is_empty() {
                return Some(value.to_owned());
            }
        }
    }
    None
}

/// Extract a non-empty `vimto_refresh` value from all `Cookie` headers.
pub fn refresh_token_from_headers(headers: &HeaderMap) -> Option<String> {
    for value in headers.get_all(header::COOKIE) {
        let Ok(text) = value.to_str() else {
            continue;
        };
        if let Some(token) = refresh_token_from_cookie_header(text) {
            return Some(token);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;

    use super::*;

    #[test]
    fn serialize_refresh_cookie_exact_attributes() {
        let header = refresh_cookie_header("opaque-token-value", 2_592_000);
        assert_eq!(
            header,
            "vimto_refresh=opaque-token-value; HttpOnly; Secure; SameSite=Lax; Path=/v1/auth; Max-Age=2592000"
        );
        assert_eq!(
            clear_refresh_cookie_header(),
            "vimto_refresh=; HttpOnly; Secure; SameSite=Lax; Path=/v1/auth; Max-Age=0"
        );
        assert_eq!(clear_refresh_cookie_header(), CLEAR_REFRESH_COOKIE_HEADER);
    }

    #[test]
    fn parse_cookie_header_skips_other_cookies_and_whitespace() {
        assert_eq!(
            refresh_token_from_cookie_header("vimto_refresh=abc123").as_deref(),
            Some("abc123")
        );
        assert_eq!(
            refresh_token_from_cookie_header(
                "theme=dark;  vimto_refresh = tok_1-2.3 ; other=a=b; another"
            )
            .as_deref(),
            Some("tok_1-2.3")
        );
        assert_eq!(
            refresh_token_from_cookie_header("vimto_refresher=no; xvimto_refresh=no; foo=bar"),
            None
        );
        assert_eq!(refresh_token_from_cookie_header(""), None);
        assert_eq!(refresh_token_from_cookie_header("foo=bar"), None);
        assert_eq!(refresh_token_from_cookie_header("vimto_refresh="), None);
        assert_eq!(
            refresh_token_from_cookie_header("vimto_refresh=   ; a=b"),
            None
        );
        assert_eq!(
            refresh_token_from_cookie_header("vimto_refresh=first; vimto_refresh=second")
                .as_deref(),
            Some("first")
        );
    }

    #[test]
    fn parse_cookie_headers_handles_multiple_header_values() {
        let mut headers = HeaderMap::new();
        headers.append(header::COOKIE, HeaderValue::from_static("theme=dark"));
        headers.append(
            header::COOKIE,
            HeaderValue::from_static("vimto_refresh=multi-token"),
        );
        headers.append(
            header::COOKIE,
            HeaderValue::from_static("vimto_refresh=later"),
        );
        assert_eq!(
            refresh_token_from_headers(&headers).as_deref(),
            Some("multi-token")
        );

        let mut headers = HeaderMap::new();
        headers.insert(header::COOKIE, HeaderValue::from_static("foo=bar; baz=qux"));
        assert_eq!(refresh_token_from_headers(&headers), None);
        assert_eq!(refresh_token_from_headers(&HeaderMap::new()), None);
    }
}
