# ADR-0003: UUIDv7 Identifiers

- **Status:** Accepted
- **Date:** 2026-12-20

## Context

Entity ids are exposed in REST URLs, pagination cursors (`?before=<uuid>`), and WebSocket payloads. Sequential integers would leak activity volume and invite enumeration; random UUIDv4 ids avoid that but have poor B-tree locality when used as primary keys and message-ordering keys, causing index fragmentation and page splits as tables grow.

Message history needs a stable total order that supports cursor pagination with no gaps or duplicates and an efficient `(channel_id, id DESC)` index. Clients also benefit from ids that are roughly sortable by creation time for optimistic UI and debugging.

## Decision

- Use **UUIDv7** (time-ordered, RFC 9562) for messages and primary entities: users, refresh-token rows, friendships/requests (where an id is used), communities, channels, and other domain rows.
- **UUIDv4** remains acceptable for opaque tokens or identifiers where ordering has no value.
- Ids are generated application-side (in Rust) before insertion; the database stores them as native `uuid`.
- Message ordering and pagination order by UUIDv7 `id` descending within a channel, backed by the index `(channel_id, id DESC)`. The cursor is the last-seen message id: `?before=<uuid>&limit=50`.
- Timestamps remain separate authoritative columns (`created_at`, etc.); UUIDv7's embedded timestamp is a convenience, not the source of truth for business time.

## Consequences

### Positive

- Time-ordered ids keep inserts near the right edge of the primary-key index, reducing page splits and write amplification compared to UUIDv4.
- Safe to expose in URLs and clients; ids are not enumerable and do not reveal per-database sequence counts.
- One identifier type across REST, WebSocket, and PostgreSQL simplifies the code and protocol.
- Message cursors are simple and stable: `before=<id>` uses the same index as listing.

### Negative

- UUIDs take 16 bytes versus 8 for `bigint`, slightly enlarging indexes and foreign keys — negligible at this scale.
- The embedded millisecond timestamp reveals roughly when a row was created (acceptable for a private friend-group platform).
- UUIDv7 generation is not strictly monotonic within the same millisecond; correctness therefore relies on ordering by the stored `id` value (as the pagination query does), not on wall-clock assumptions in clients.
- Application-side generation requires care that all writers use UUIDv7 for entity ids (review/CI convention).

### Follow-ups

- Ensure the chosen Rust UUID crate version supports `now_v7()` and that every domain crate's insert path uses the shared id helper in `crates/common`.
- Keep pagination queries ordering by `id DESC` only, with `(channel_id, id)` as the tie-break key, so same-millisecond ids never cause skipped or duplicated rows.
- Do not derive business timestamps (expiry, moderation windows, read receipts) from the id timestamp; use explicit columns.
