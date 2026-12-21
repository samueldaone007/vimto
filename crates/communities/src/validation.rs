//! Validation, normalization, and invite-code generation for communities.

use rand::{Rng, rngs::OsRng};
use url::Url;

use crate::error::CommunitiesError;

/// Unambiguous uppercase alphabet for invite codes (no I, L, O, 0, or 1).
pub const INVITE_CODE_ALPHABET: &str = "ABCDEFGHJKMNPQRSTUVWXYZ23456789";
/// Invite-code length.
pub const INVITE_CODE_LEN: usize = 8;
/// Community name bounds.
pub const COMMUNITY_NAME_MIN_CHARS: usize = 1;
pub const COMMUNITY_NAME_MAX_CHARS: usize = 64;
/// Community description maximum.
pub const DESCRIPTION_MAX_CHARS: usize = 512;
/// Community icon / user URL maximum and rule.
pub const ICON_URL_MAX_CHARS: usize = 512;
/// Channel name bounds.
pub const CHANNEL_NAME_MIN_CHARS: usize = 1;
pub const CHANNEL_NAME_MAX_CHARS: usize = 32;
/// Channel topic maximum.
pub const TOPIC_MAX_CHARS: usize = 256;
/// Channel position bounds.
pub const POSITION_MIN: i32 = 0;
pub const POSITION_MAX: i32 = 1000;

/// Generate an 8-character invite code using OS randomness.
pub fn generate_invite_code() -> String {
    let alphabet = INVITE_CODE_ALPHABET.as_bytes();
    let mut rng = OsRng;
    let mut code = String::with_capacity(INVITE_CODE_LEN);
    for _ in 0..INVITE_CODE_LEN {
        let index = rng.gen_range(0..alphabet.len());
        code.push(alphabet[index] as char);
    }
    code
}

/// Normalize a submitted invite code: trim surrounding whitespace and
/// uppercase it (matching the stored format).
pub fn normalize_invite_code(raw: &str) -> String {
    raw.trim().to_uppercase()
}

/// Trim and validate a community name (1–64 characters).
pub fn normalize_community_name(raw: &str) -> Result<String, CommunitiesError> {
    let trimmed = raw.trim();
    let len = trimmed.chars().count();
    if !(COMMUNITY_NAME_MIN_CHARS..=COMMUNITY_NAME_MAX_CHARS).contains(&len) {
        return Err(CommunitiesError::InvalidInput(format!(
            "Community name must be {COMMUNITY_NAME_MIN_CHARS}-{COMMUNITY_NAME_MAX_CHARS} characters long"
        )));
    }
    Ok(trimmed.to_owned())
}

/// Validate a community description (at most 512 characters).
pub fn validate_description(raw: &str) -> Result<String, CommunitiesError> {
    if raw.chars().count() > DESCRIPTION_MAX_CHARS {
        return Err(CommunitiesError::InvalidInput(format!(
            "Description must be at most {DESCRIPTION_MAX_CHARS} characters long"
        )));
    }
    Ok(raw.to_owned())
}

/// Validate a community icon URL: at most 512 characters and an absolute
/// `http` or `https` URL with a host.
pub fn validate_icon_url(raw: &str) -> Result<String, CommunitiesError> {
    let invalid = || {
        CommunitiesError::InvalidInput(format!(
            "Icon URL must be an http(s) URL of at most {ICON_URL_MAX_CHARS} characters"
        ))
    };
    if raw.is_empty() || raw.chars().count() > ICON_URL_MAX_CHARS {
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

/// Trim, lowercase, and validate a channel name (1–32 characters from
/// `[a-z0-9_-]`).
pub fn normalize_channel_name(raw: &str) -> Result<String, CommunitiesError> {
    let normalized = raw.trim().to_ascii_lowercase();
    let len = normalized.chars().count();
    if !(CHANNEL_NAME_MIN_CHARS..=CHANNEL_NAME_MAX_CHARS).contains(&len) {
        return Err(CommunitiesError::InvalidInput(format!(
            "Channel name must be {CHANNEL_NAME_MIN_CHARS}-{CHANNEL_NAME_MAX_CHARS} characters long"
        )));
    }
    if !normalized
        .chars()
        .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || matches!(ch, '_' | '-'))
    {
        return Err(CommunitiesError::InvalidInput(
            "Channel name may only contain lowercase letters, digits, underscores, and hyphens"
                .to_owned(),
        ));
    }
    Ok(normalized)
}

/// Validate a channel topic (at most 256 characters).
pub fn validate_topic(raw: &str) -> Result<String, CommunitiesError> {
    if raw.chars().count() > TOPIC_MAX_CHARS {
        return Err(CommunitiesError::InvalidInput(format!(
            "Topic must be at most {TOPIC_MAX_CHARS} characters long"
        )));
    }
    Ok(raw.to_owned())
}

/// Validate a channel position (0–1000).
pub fn validate_position(position: i32) -> Result<i32, CommunitiesError> {
    if !(POSITION_MIN..=POSITION_MAX).contains(&position) {
        return Err(CommunitiesError::InvalidInput(format!(
            "Position must be between {POSITION_MIN} and {POSITION_MAX}"
        )));
    }
    Ok(position)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn invite_codes_have_fixed_shape_and_unambiguous_alphabet() {
        let mut seen = HashSet::new();
        for _ in 0..200 {
            let code = generate_invite_code();
            assert_eq!(code.len(), INVITE_CODE_LEN);
            assert_eq!(code.chars().count(), INVITE_CODE_LEN);
            for ch in code.chars() {
                assert!(
                    INVITE_CODE_ALPHABET.contains(ch),
                    "unexpected invite code character {ch:?}"
                );
                assert!(
                    !matches!(ch, 'I' | 'L' | 'O' | '0' | '1'),
                    "ambiguous character {ch:?} must not appear"
                );
            }
            seen.insert(code);
        }
        assert!(seen.len() > 190, "codes should be random and distinct");
    }

    #[test]
    fn invite_code_normalization_trims_and_uppercases() {
        assert_eq!(normalize_invite_code("  abcd2345 \n"), "ABCD2345");
        assert_eq!(normalize_invite_code(""), "");
        assert_eq!(normalize_invite_code("   "), "");
    }

    #[test]
    fn community_name_is_trimmed_and_length_checked() {
        assert_eq!(
            normalize_community_name("  Game Night  ").unwrap(),
            "Game Night"
        );
        assert_eq!(
            normalize_community_name(&"x".repeat(64)).unwrap(),
            "x".repeat(64)
        );
        for bad in ["", "   ", &"x".repeat(65)] {
            assert!(matches!(
                normalize_community_name(bad),
                Err(CommunitiesError::InvalidInput(_))
            ));
        }
    }

    #[test]
    fn description_and_topic_lengths_are_checked() {
        assert_eq!(validate_description("").unwrap(), "");
        assert!(validate_description(&"d".repeat(512)).is_ok());
        assert!(validate_description(&"d".repeat(513)).is_err());
        assert_eq!(validate_topic("").unwrap(), "");
        assert!(validate_topic(&"t".repeat(256)).is_ok());
        assert!(validate_topic(&"t".repeat(257)).is_err());
    }

    #[test]
    fn icon_url_must_be_http_or_https_and_bounded() {
        for good in [
            "https://example.com/icon.png",
            "http://localhost:8080/icon.png?size=64",
        ] {
            assert_eq!(validate_icon_url(good).unwrap(), good);
        }
        let long = format!("https://example.com/{}", "a".repeat(512));
        for bad in [
            "",
            "ftp://example.com/icon.png",
            "javascript:alert(1)",
            "data:image/png;base64,AAAA",
            "https://",
            "example.com/icon.png",
            "https://example.com/a b.png",
            " https://example.com/icon.png",
            long.as_str(),
        ] {
            assert!(
                matches!(
                    validate_icon_url(bad),
                    Err(CommunitiesError::InvalidInput(_))
                ),
                "expected invalid icon URL for {bad:?}"
            );
        }
    }

    #[test]
    fn channel_names_are_trimmed_lowercased_and_validated() {
        assert_eq!(
            normalize_channel_name("  General_2-X  ").unwrap(),
            "general_2-x"
        );
        assert_eq!(normalize_channel_name("a").unwrap(), "a");
        assert_eq!(
            normalize_channel_name(&"a".repeat(32)).unwrap(),
            "a".repeat(32)
        );
        assert_eq!(normalize_channel_name("Voice-2").unwrap(), "voice-2");

        for bad in [
            "",
            "   ",
            &"a".repeat(33),
            "bad name",
            "bad.name",
            "bad/name",
            "café",
            "a\nb",
            "under_score!",
        ] {
            assert!(
                matches!(
                    normalize_channel_name(bad),
                    Err(CommunitiesError::InvalidInput(_))
                ),
                "expected invalid channel name for {bad:?}"
            );
        }
    }

    #[test]
    fn positions_are_bounded() {
        assert_eq!(validate_position(0).unwrap(), 0);
        assert_eq!(validate_position(1000).unwrap(), 1000);
        assert!(validate_position(-1).is_err());
        assert!(validate_position(1001).is_err());
    }
}
