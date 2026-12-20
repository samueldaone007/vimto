# ADR-0006: Single-Instance In-Process Presence and Event Bus

- **Status:** Accepted
- **Date:** 2026-12-20

## Context

The real-time layer needs to:

- Fan out events (messages, channel changes, membership changes, friend events, presence, voice state, typing, call signaling) to the right connected clients.
- Track who is online via WebSocket connections, with connect/disconnect transitions emitting `presence.updated` after a grace window.
- Issue and consume single-use WebSocket tickets.
- Rate-limit abusive traffic.

The straightforward scalable design puts a message broker and shared presence store (typically Redis) between API instances. For 5–10 users on a single VPS, that adds a second stateful service to install, secure, back up, and debug — purely to support concurrency and availability the friend group does not need yet. At the same time, baking in-process state directly into handlers would make a future move to shared state a rewrite.

## Decision

Run **exactly one API instance** in v1 and keep all real-time coordination **in-process**, behind traits:

| Abstraction | In-process implementation | Purpose |
| --- | --- | --- |
| `EventBus` | `tokio::broadcast` channel | Domain/protocol events; WS gateway subscribes and forwards to authorized connections. |
| `PresenceStore` | In-memory connection registry | Tracks connections per user; emits `presence.updated` when a user's first connection appears or last connection ends past the grace window. |
| `TicketStore` | In-memory map with TTL | Single-use WebSocket tickets (60 s TTL). |
| Rate limiter | In-process counters/windows | Auth, WS tickets, message send, LiveKit token issuance. |

Rules:

- **WebSocket is best-effort notification; REST is the source of truth.** Events are not persisted or replayed. On connect/reconnect, the server sends a `ready` snapshot and clients reconcile via REST.
- The WebSocket gateway filters fan-out per connection using current authorization (community membership, friendship/visibility) and refreshes it on relevant events.
- In-process state is not persisted. LiveKit is the source of truth for voice room participants (see [ADR-0005](0005-livekit-and-builtin-turn.md)).
- The system must not be scaled horizontally until the Redis adapters exist. Deployments use one API replica.

## Consequences

### Positive

- No Redis, no extra container, no broker credentials, no second backup/restore path.
- Event delivery is a fast in-memory channel; debugging is local to one process.
- Traits keep domain logic and handlers independent of the concrete store, so adapters can be swapped with bounded work.
- The model matches actual scale: 5–10 users generate trivial event volume, and a single process can hold all connections.

### Negative

- **Single point of failure and scaling limit:** no rolling/zero-downtime API deploys, no multiple replicas, and an API restart drops all WebSocket connections, in-memory tickets, presence state, and the voice map.
- After a restart, presence briefly looks offline until clients reconnect; clients must reconnect with a fresh ticket and reconcile via REST/`ready`.
- Any background work must not assume in-memory state survives a restart.
- A bug in event filtering could leak events across authorization boundaries; per-connection authorization must be tested carefully.

### Follow-ups

- When a second replica is needed, add Redis-backed `EventBus` (pub/sub), `PresenceStore`, `TicketStore`, and rate limiter — without changing domain crates or the wire protocol.
- Clients must implement reconnect-with-backoff: fetch a new WS ticket, reconnect, process `ready`, and refetch REST state as needed.
- Add tests for per-connection event filtering (e.g., non-members never receive channel events).
- Document explicitly in the deployment runbook that API replicas must stay at one until the Redis adapters ship.
