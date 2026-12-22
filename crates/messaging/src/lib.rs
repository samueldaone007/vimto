//! Messaging and channel read-state domain for Vimto.
//!
//! Owns message persistence, tombstones, cursor pagination, and forward-only
//! channel read markers. This crate contains no Axum/HTTP code and does not
//! depend on other domain crates; `server/api` orchestrates membership/role
//! authorization and realtime events.

pub mod direct;
pub mod error;
pub mod models;
pub mod service;
pub mod validation;

pub use direct::{
    DirectConversationRecord, DirectDeleteOutcome, DirectMessagePage, DirectMessageRecord,
    DirectReadRecord, DirectService, canonical_dm_pair, dm_pair_lock_key,
};
pub use error::MessagingError;
pub use models::{
    ChannelReadRecord, DeleteOutcome, ListOptions, MessageAuthor, MessagePage, MessageRecord,
};
pub use service::MessagingService;
pub use validation::{
    DEFAULT_PAGE_LIMIT, MAX_PAGE_LIMIT, MESSAGE_MAX_CHARS, parse_list_options, should_advance_read,
    validate_message_content,
};
