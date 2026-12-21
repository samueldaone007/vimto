//! Input validation and normalization for credentials and profiles.

use url::Url;

use crate::error::AuthError;

/// Minimum username length (after trimming and lowercasing).
pub const USERNAME_MIN_CHARS: usize = 3;
/// Maximum username length.
pub const USERNAME_MAX_CHARS: usize = 32;
/// Minimum display name length (after trimming).
pub const DISPLAY_NAME_MIN_CHARS: usize = 1;
/// Maximum display name length.
pub const DISPLAY_NAME_MAX_CHARS: usize = 64;
/// Minimum password length.
pub const PASSWORD_MIN_CHARS: usize = 8;
/// Maximum password length.
pub const PASSWORD_MAX_CHARS: usize = 128;
/// Maximum bio length.
pub const BIO_MAX_CHARS: usize = 280;
/// Maximum avatar URL length.
pub const AVATAR_URL_MAX_CHARS: usize = 512;

/// Trim and lowercase a username for login lookup.
pub fn normalize_username_for_login(raw: &str) -> String {
    raw.trim().to_ascii_lowercase()
}

/// Trim, lowercase, and validate a username for registration.
///
/// Usernames are 3–32 characters from `[a-z0-9_.]` after trimming and ASCII
/// lowercasing.
pub fn normalize_username(raw: &str) -> Result<String, AuthError> {
    let normalized = normalize_username_for_login(raw);
    let len = normalized.chars().count();
    if !(USERNAME_MIN_CHARS..=USERNAME_MAX_CHARS).contains(&len) {
        return Err(AuthError::InvalidInput(format!(
            "Username must be {USERNAME_MIN_CHARS}-{USERNAME_MAX_CHARS} characters long"
        )));
    }
    if !normalized
        .chars()
        .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || matches!(ch, '_' | '.'))
    {
        return Err(AuthError::InvalidInput(
            "Username may only contain lowercase letters, digits, underscores, and dots".to_owned(),
        ));
    }
    Ok(normalized)
}

/// Trim and validate a display name (1–64 characters).
pub fn normalize_display_name(raw: &str) -> Result<String, AuthError> {
    let trimmed = raw.trim();
    let len = trimmed.chars().count();
    if !(DISPLAY_NAME_MIN_CHARS..=DISPLAY_NAME_MAX_CHARS).contains(&len) {
        return Err(AuthError::InvalidInput(format!(
            "Display name must be {DISPLAY_NAME_MIN_CHARS}-{DISPLAY_NAME_MAX_CHARS} characters long"
        )));
    }
    Ok(trimmed.to_owned())
}

/// Validate a password (8–128 characters). Passwords are not trimmed.
pub fn validate_password(password: &str) -> Result<(), AuthError> {
    let len = password.chars().count();
    if !(PASSWORD_MIN_CHARS..=PASSWORD_MAX_CHARS).contains(&len) {
        return Err(AuthError::InvalidInput(format!(
            "Password must be {PASSWORD_MIN_CHARS}-{PASSWORD_MAX_CHARS} characters long"
        )));
    }
    Ok(())
}

/// Validate a bio (at most 280 characters).
pub fn validate_bio(raw: &str) -> Result<String, AuthError> {
    if raw.chars().count() > BIO_MAX_CHARS {
        return Err(AuthError::InvalidInput(format!(
            "Bio must be at most {BIO_MAX_CHARS} characters long"
        )));
    }
    Ok(raw.to_owned())
}

/// Validate an avatar URL: at most 512 characters and an absolute `http` or
/// `https` URL with a host.
pub fn validate_avatar_url(raw: &str) -> Result<String, AuthError> {
    let invalid = || {
        AuthError::InvalidInput(format!(
            "Avatar URL must be an http(s) URL of at most {AVATAR_URL_MAX_CHARS} characters"
        ))
    };
    if raw.is_empty() || raw.chars().count() > AVATAR_URL_MAX_CHARS {
        return Err(invalid());
    }
    if raw.chars().any(|ch| ch.is_whitespace() || ch.is_control()) {
        return Err(invalid());
    }
    let parsed = Url::parse(raw).map_err(|_| invalid())?;
    if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
        return Err(invalid());
    }
    Ok(raw.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usernames_are_trimmed_lowercased_and_validated() {
        assert_eq!(
            normalize_username("  Ada.Lovelace_01 ").unwrap(),
            "ada.lovelace_01"
        );
        assert_eq!(normalize_username("abc").unwrap(), "abc");
        assert_eq!(normalize_username(&"a".repeat(32)).unwrap(), "a".repeat(32));

        for bad in [
            "",
            "   ",
            "ab",
            &"a".repeat(33),
            "bad name",
            "café",
            "a-b",
            "a@b",
            "a\nbc",
        ] {
            assert!(
                matches!(normalize_username(bad), Err(AuthError::InvalidInput(_))),
                "expected invalid username for {bad:?}"
            );
        }
    }

    #[test]
    fn login_username_normalization_never_errors() {
        assert_eq!(normalize_username_for_login("  MiXeD.Case  "), "mixed.case");
        assert_eq!(normalize_username_for_login(""), "");
    }

    #[test]
    fn display_name_is_trimmed_and_length_checked() {
        assert_eq!(normalize_display_name("  Ada  ").unwrap(), "Ada");
        assert_eq!(
            normalize_display_name(&"x".repeat(64)).unwrap(),
            "x".repeat(64)
        );
        for bad in ["", "   ", &"x".repeat(65)] {
            assert!(matches!(
                normalize_display_name(bad),
                Err(AuthError::InvalidInput(_))
            ));
        }
    }

    #[test]
    fn password_length_bounds_are_enforced() {
        assert!(validate_password("12345678").is_ok());
        assert!(validate_password(&"p".repeat(128)).is_ok());
        assert!(matches!(
            validate_password("1234567"),
            Err(AuthError::InvalidInput(_))
        ));
        assert!(matches!(
            validate_password(&"p".repeat(129)),
            Err(AuthError::InvalidInput(_))
        ));
        // Passwords are not trimmed: surrounding whitespace counts.
        assert!(validate_password("   abc   ").is_ok());
        assert!(validate_password("        ").is_ok());
    }

    #[test]
    fn bio_length_is_checked() {
        assert_eq!(validate_bio("").unwrap(), "");
        assert!(validate_bio(&"b".repeat(280)).is_ok());
        assert!(validate_bio(&"b".repeat(281)).is_err());
        // Unicode scalar values are counted as characters.
        assert!(validate_bio(&"é".repeat(280)).is_ok());
    }

    #[test]
    fn avatar_url_must_be_http_or_https() {
        for good in [
            "https://example.com/a.png",
            "http://localhost:8080/avatar.png?size=64",
        ] {
            assert_eq!(validate_avatar_url(good).unwrap(), good);
        }
        let long = format!("https://example.com/{}", "a".repeat(512));
        for bad in [
            "",
            "ftp://example.com/a.png",
            "javascript:alert(1)",
            "data:image/png;base64,AAAA",
            "https://",
            "example.com/a.png",
            "https://example.com/a b.png",
            " https://example.com/a.png",
            long.as_str(),
        ] {
            assert!(
                matches!(validate_avatar_url(bad), Err(AuthError::InvalidInput(_))),
                "expected invalid avatar URL for {bad:?}"
            );
        }
    }
}
