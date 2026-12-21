//! Real-time coordination primitives for Vimto: single-use WebSocket tickets,
//! presence with a grace window, and the in-process event bus.
//!
//! Everything here is in-memory and single-instance (see ADR-0006); each
//! component sits behind a trait so Redis-backed adapters can replace it
//! later without changing handlers. This crate contains no Axum/HTTP code.

pub mod bus;
pub mod presence;
pub mod ticket;

pub use bus::{BusMessage, DEFAULT_EVENT_BUS_CAPACITY, EventBus, InMemoryEventBus};
pub use presence::{
    ConnectOutcome, DisconnectOutcome, InMemoryPresenceStore, OfflineCallback, PresenceStore,
};
pub use ticket::{
    BoxFuture, DEFAULT_MAX_TICKETS_PER_USER, InMemoryTicketStore, TICKET_BYTES, TicketStore,
    generate_ticket, hash_ticket,
};
