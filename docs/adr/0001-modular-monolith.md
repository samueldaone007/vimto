# ADR-0001: Modular Monolith with Domain Crates

- **Status:** Accepted
- **Date:** 2026-12-20

## Context

Vimto is a private communication platform for a friend group. The initial release serves 5–10 users, is operated on a single Linux VPS, and is built by a small team. Growth must not force a rewrite.

The product has clearly separable domains — identity and social graph (auth, friends, blocks), community structure (communities, roles, channels), messaging, real-time presence, and voice/calls. A single unstructured crate would tangle these concerns and make later extraction painful. Splitting into separately deployed microservices now would add substantial operational cost — multiple deployables, network failure modes, distributed tracing, service discovery, cross-service data consistency — for no benefit at this scale.

## Decision

Adopt a **modular monolith**:

- One Rust backend process: `server/api` (package `vimto-api`), built on Axum 0.8. It is the **composition root** and owns routers, middleware, auth extractors, CORS, the WebSocket gateway, LiveKit webhook handling, rate limiting, and cross-domain orchestration.
- Domain crates in `crates/`:
  - `crates/common` — IDs, WebSocket protocol types, protocol version. Depends on no other workspace crate.
  - `crates/auth` — users, credentials, refresh-token families, friendships, blocks.
  - `crates/communities` — communities, members, roles, channels, invite codes.
  - `crates/messaging` — messages, read state, tombstone deletion.
  - `crates/presence` — presence model/store abstractions.
  - `crates/voice` — LiveKit token creation and voice/call domain rules.
- Domain crates contain services, SQLx queries, domain errors, and DTOs only. They contain **no Axum or HTTP code** (no routers, extractors, status codes, or wire-envelope types).
- Domain crates **never depend on each other directly**. The allowed dependency DAG is:

  ```text
  crates/common  ←  domain crates  ←  server/api
  ```

- Cross-domain rules — for example, authorizing a voice join by combining community membership, friendship/block state, and LiveKit token minting — are orchestrated in `server/api`.
- All domains share one PostgreSQL database (see [ADR-0002](0002-postgresql-and-sqlx.md)). Each domain crate owns its tables and queries.

## Consequences

### Positive

- One deployable, one process to run, log, back up, and debug — appropriate for a single VPS and 5–10 users.
- Compile-time dependency boundaries make domain logic reusable and testable without spinning up HTTP.
- Refactoring and moving features across domains stays cheap while boundaries are still fluid.
- If a domain ever needs independent scaling (most likely voice or real-time presence), its crate already has a clean seam.

### Negative

- One process is one failure domain and one scaling unit; in-process state prevents horizontal scaling without the adapter work described in [ADR-0006](0006-single-instance-presence-event-bus.md).
- Cross-domain orchestration can grow into a "god module" in `server/api` if not kept thin.
- Shared database means no per-domain schema isolation; discipline is required to avoid cross-domain SQL joins.

### Follow-ups

- Enforce the dependency rules in code review and, if practical, with a workspace dependency check in CI.
- Keep `server/api` orchestration thin: decisions and invariants belong in domain crates; `server/api` wires them together and translates to/from HTTP/WS.
- Revisit service extraction only when a measured scaling or reliability need appears — not preemptively.
