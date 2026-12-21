//! Validation, pagination parsing, and read-state helpers for messaging.

use uuid::Uuid;

use crate::error::MessagingError;
use crate::models::ListOptions;

/// Maximum message length in Unicode scalar values (characters, not bytes).
pub const MESSAGE_MAX_CHARS: usize = 4000;
/// Default page size for message history.
pub const DEFAULT_PAGE_LIMIT: u32 = 50;
/// Maximum page size for message history.
pub const MAX_PAGE_LIMIT: u32 = 100;

/// Validate message content: non-empty after trimming whitespace and at most
/// [`MESSAGE_MAX_CHARS`] Unicode characters. The stored text is the raw input
/// (never trimmed); this function only validates.
pub fn validate_message_content(content: &str) -> Result<(), MessagingError> {
    if content.trim().is_empty() {
        return Err(MessagingError::InvalidInput(
            "Message content must not be empty".to_owned(),
        ));
    }
    if content.chars().count() > MESSAGE_MAX_CHARS {
        return Err(MessagingError::InvalidInput(format!(
            "Message content must be at most {MESSAGE_MAX_CHARS} characters long"
        )));
    }
    Ok(())
}

/// Parse `before` and `limit` query parameter values.
///
/// - `limit` defaults to [`DEFAULT_PAGE_LIMIT`] and must be an integer in
///   `1..=MAX_PAGE_LIMIT`.
/// - `before`, when present, must be a valid UUID string.
pub fn parse_list_options(
    before: Option<&str>,
    limit: Option<&str>,
) -> Result<ListOptions, MessagingError> {
    let before =
        match before {
            Some(raw) => {
                let trimmed = raw.trim();
                if trimmed.is_empty() {
                    return Err(MessagingError::InvalidInput(
                        "Invalid before cursor".to_owned(),
                    ));
                }
                Some(Uuid::parse_str(trimmed).map_err(|_| {
                    MessagingError::InvalidInput("Invalid before cursor".to_owned())
                })?)
            }
            None => None,
        };

    let limit = match limit {
        Some(raw) => {
            let trimmed = raw.trim();
            let parsed = trimmed.parse::<i64>().map_err(|_| {
                MessagingError::InvalidInput(format!(
                    "Limit must be between 1 and {MAX_PAGE_LIMIT}"
                ))
            })?;
            if !(1..=i64::from(MAX_PAGE_LIMIT)).contains(&parsed) {
                return Err(MessagingError::InvalidInput(format!(
                    "Limit must be between 1 and {MAX_PAGE_LIMIT}"
                )));
            }
            parsed as u32
        }
        None => DEFAULT_PAGE_LIMIT,
    };

    Ok(ListOptions { before, limit })
}

/// Whether a read marker should move forward from `existing` to `candidate`.
///
/// Read state only ever advances: UUIDv7 ids are time-ordered and compared by
/// byte order, matching PostgreSQL's `uuid` ordering and the upsert's
/// `WHERE excluded.last_read_message_id > channel_reads.last_read_message_id`.
pub fn should_advance_read(existing: Option<Uuid>, candidate: Uuid) -> bool {
    existing.is_none_or(|current| candidate > current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_validation_edges_and_char_counting() {
        // Empty / whitespace-only rejected.
        assert!(matches!(
            validate_message_content(""),
            Err(MessagingError::InvalidInput(_))
        ));
        for whitespace_only in [" ", "   ", "\n\t\r ", "\u{00a0}\u{2003}"] {
            assert!(
                matches!(
                    validate_message_content(whitespace_only),
                    Err(MessagingError::InvalidInput(_))
                ),
                "whitespace-only content {whitespace_only:?} should be rejected"
            );
        }

        // 1 char, 4000 chars accepted; 4001 rejected.
        assert!(validate_message_content("x").is_ok());
        assert!(validate_message_content(&"x".repeat(4000)).is_ok());
        assert!(matches!(
            validate_message_content(&"x".repeat(4001)),
            Err(MessagingError::InvalidInput(_))
        ));

        // Multibyte characters are counted as characters, not bytes.
        let multibyte_4000 = "é".repeat(4000);
        assert_eq!(multibyte_4000.len(), 8000);
        assert!(validate_message_content(&multibyte_4000).is_ok());
        assert!(matches!(
            validate_message_content(&"é".repeat(4001)),
            Err(MessagingError::InvalidInput(_))
        ));
        // 4-byte emoji scalar values: 4000 accepted, 4001 rejected.
        assert!(validate_message_content(&"😀".repeat(4000)).is_ok());
        assert!(validate_message_content(&"😀".repeat(4001)).is_err());

        // Raw content is preserved: leading/trailing whitespace is not trimmed.
        let raw = "  hello world  ";
        assert!(validate_message_content(raw).is_ok());
        assert_eq!(raw, "  hello world  ");
        // Surrounding whitespace counts toward the character limit.
        let padded = format!(" {} ", "x".repeat(3999));
        assert_eq!(padded.chars().count(), 4001);
        assert!(validate_message_content(&padded).is_err());
    }

    #[test]
    fn list_options_defaults_and_bounds() {
        assert_eq!(
            parse_list_options(None, None).unwrap(),
            ListOptions {
                before: None,
                limit: DEFAULT_PAGE_LIMIT
            }
        );
        assert_eq!(DEFAULT_PAGE_LIMIT, 50);

        let before = Uuid::now_v7();
        assert_eq!(
            parse_list_options(Some(&before.to_string()), Some("1")).unwrap(),
            ListOptions {
                before: Some(before),
                limit: 1
            }
        );
        assert_eq!(parse_list_options(None, Some("100")).unwrap().limit, 100);
        // Surrounding whitespace in query values is tolerated.
        assert_eq!(parse_list_options(None, Some(" 25 ")).unwrap().limit, 25);

        for bad_limit in [
            "0",
            "101",
            "-1",
            "abc",
            "",
            "  ",
            "1.5",
            "999999999999999999999",
        ] {
            assert!(
                matches!(
                    parse_list_options(None, Some(bad_limit)),
                    Err(MessagingError::InvalidInput(_))
                ),
                "limit {bad_limit:?} should be rejected"
            );
        }
        for bad_before in [
            "",
            "  ",
            "not-a-uuid",
            "12345",
            "zzzzzzzz-zzzz-zzzz-zzzz-zzzzzzzzzzzz",
        ] {
            assert!(
                matches!(
                    parse_list_options(Some(bad_before), None),
                    Err(MessagingError::InvalidInput(_))
                ),
                "before {bad_before:?} should be rejected"
            );
        }
    }

    #[test]
    fn read_state_only_advances_forward() {
        let older = Uuid::from_u128(1);
        let middle = Uuid::from_u128(2);
        let newer = Uuid::from_u128(3);

        assert!(should_advance_read(None, older));
        assert!(should_advance_read(Some(older), middle));
        assert!(should_advance_read(Some(older), newer));
        assert!(!should_advance_read(Some(newer), older));
        assert!(!should_advance_read(Some(newer), middle));
        assert!(!should_advance_read(Some(newer), newer));
        assert!(!should_advance_read(Some(middle), middle));
    }
}
