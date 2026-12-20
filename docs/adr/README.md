# Architecture Decision Records

ADRs record significant decisions made for Vimto: the context, the decision itself, and its consequences. They are immutable once accepted — if a decision changes, add a new ADR that supersedes the old one (and update the old ADR's status to `Superseded by ADR-XXXX`).

## Index

| ADR | Title | Status | Date |
| --- | --- | --- | --- |
| [0001](0001-modular-monolith.md) | Modular monolith with domain crates and an Axum composition root | Accepted | 2026-12-20 |
| [0002](0002-postgresql-and-sqlx.md) | PostgreSQL 17 and SQLx 0.8 | Accepted | 2026-12-20 |
| [0003](0003-uuidv7-identifiers.md) | UUIDv7 identifiers | Accepted | 2026-12-20 |
| [0004](0004-auth-tokens-and-ws-tickets.md) | Auth tokens and single-use WebSocket tickets | Accepted | 2026-12-20 |
| [0005](0005-livekit-and-builtin-turn.md) | LiveKit SFU with built-in TURN | Accepted | 2026-12-20 |
| [0006](0006-single-instance-presence-event-bus.md) | Single-instance in-process presence and event bus | Accepted | 2026-12-20 |
| [0007](0007-roles-invite-registration-tombstone-deletes.md) | Community roles, invite-only registration, tombstone deletes | Accepted | 2026-12-20 |
| [0008](0008-client-strategy-pc-and-android.md) | Client strategy: Tauri 2 for Windows PC and Android | Accepted | 2026-12-20 |

## Template

New ADRs (starting at `0009`) use this structure:

```markdown
# ADR-000N: Title

- **Status:** Proposed | Accepted | Superseded by ADR-XXXX | Deprecated
- **Date:** YYYY-MM-DD

## Context
What problem or forces make a decision necessary?

## Decision
What was decided, specifically enough to implement and test?

## Consequences
### Positive
### Negative
### Follow-ups
```

## Relationship to other docs

- System-level design: [../ARCHITECTURE.md](../ARCHITECTURE.md)
- Wire contracts: [../PROTOCOL.md](../PROTOCOL.md)
- Phase plan and acceptance criteria: [../ROADMAP.md](../ROADMAP.md)
