# ADR-0002: PostgreSQL 17 and SQLx 0.8

- **Status:** Accepted
- **Date:** 2026-12-20

## Context

Vimto's data is inherently relational: users, friendships and blocks, communities, roles, channels, messages, read markers, and refresh-token families. Integrity matters (unique usernames, canonical friend pairs, membership roles, per-channel ordering) and the friend group needs dependable backups and recovery more than exotic scaling.

The backend is async Rust (Tokio + Axum). We need a database driver and migration story that keep SQL explicit, catch mistakes early, and stay operable by a small team without a dedicated DBA. Adding a separate cache or message broker (e.g., Redis) now would increase the operational surface without a measured need.

## Decision

- Use **PostgreSQL 17** as the single persistent datastore. Development runs `postgres:17-alpine` via `infrastructure/docker-compose.yml` on `127.0.0.1:5432` with database/user `vimto`.
- Use **SQLx 0.8** with a connection pool directly from Rust — no ORM.
- Keep all schema migrations in the root `migrations/` directory, managed with `sqlx-cli` (`sqlx migrate add`, `sqlx migrate run`). Migrations are forward-only in shared environments. The first real schema migrations arrive with Phase 1.
- Schema conventions:
  - UUIDv7 primary keys and message ids (see [ADR-0003](0003-uuidv7-identifiers.md)).
  - Usernames stored as `citext` with a unique constraint (case-insensitive uniqueness).
  - `messages` indexed by `(channel_id, id DESC)` and paginated with `?before=<uuid>&limit=50`.
  - Refresh tokens stored only as SHA-256 hashes; messages deleted by tombstone (`deleted_at`).
- Use `cargo sqlx prepare` offline metadata (`.sqlx/`) when compile-time-checked query macros are adopted, so builds do not require a live database. Until then, CI provides a PostgreSQL service container for builds and DB-backed tests.
- Do **not** add Redis, a second datastore, or a background worker until a measured need exists. Messages are the only high-volume table at this scale, and the `(channel_id, id DESC)` index covers history reads.

## Consequences

### Positive

- ACID transactions and foreign/unique constraints protect data that would otherwise need application-level workarounds.
- Explicit SQL is easy to inspect, tune with `EXPLAIN`, and test against a real database.
- One datastore simplifies backups: a daily offsite `pg_dump` plus a tested restore drill covers everything.
- `citext` and partial/unique indexes express key rules (case-insensitive usernames, canonical friendships, unique community invite codes) in the schema itself.
- PostgreSQL's feature set leaves room for growth (full-text search, `LISTEN/NOTIFY`, partitioning) without changing databases.

### Negative

- SQL is written by hand; row-to-domain mapping and query maintenance are manual work.
- Compile-time query checking needs either a live database at build time or a maintained `.sqlx/` offline cache.
- Single database instance on a single VPS is a single point of failure; backups and restore drills are the mitigation.
- The database is not exposed publicly, which means operators need an explicit access path (e.g., through the host or a private network) for administration.

### Follow-ups

- Phase 1: add the initial migrations (`users`, `refresh_tokens`) and verify migration workflow locally and in CI.
- Adopt `cargo sqlx prepare` + committed `.sqlx/` cache once query macros are in use; add a `cargo sqlx prepare --check` CI step.
- Phase 8: automate offsite `pg_dump` backups and run a restore-into-fresh-volume drill as a release gate.
- Reassess pooling limits, statement timeouts, and slow-query logging with real traffic; add read replicas or caching only if measurements demand it.
