# Vimto — Development Guide

This guide covers local setup, environment variables, everyday commands, database migrations, testing, and the conventions every contributor is expected to follow. For the system design see [ARCHITECTURE.md](ARCHITECTURE.md); for wire contracts see [PROTOCOL.md](PROTOCOL.md).

## 1. Prerequisites

| Tool | Version | Notes |
| --- | --- | --- |
| Rust | stable ≥ 1.85 | Install via [rustup](https://rustup.rs/). Includes `cargo`, `rustfmt`, `clippy`. |
| Node.js | 24 | Needed for the Vite/React frontend and pnpm. |
| pnpm | 12 | Package manager for `apps/desktop`. |
| Docker | Compose v2 | Runs the development Postgres container. |
| SQLx CLI | latest 0.8-compatible | Optional. Only needed to create/run migrations (`sqlx-cli`). |
| Tauri prerequisites | per OS | Required only for `tauri dev`; see the Tauri 2 documentation for Windows WebView2/build tools. |

No Redis, no LiveKit, and no reverse proxy are needed for Phase 0 development — the dev environment is just the API, Postgres, and the frontend.

## 2. First-time setup

All commands run from the repository root.

```powershell
Copy-Item .env.example .env
docker compose --env-file .env -f infrastructure/docker-compose.yml up -d
cargo run -p vimto-api
```

In a second terminal:

```powershell
curl http://127.0.0.1:8080/healthz
curl http://127.0.0.1:8080/readyz
```

Expected: `/healthz` returns `200`; `/readyz` returns `200` while Postgres is reachable and `503` (with a JSON body containing `status` and `database`) when it is not.

Frontend:

```powershell
pnpm --dir apps/desktop install
pnpm --dir apps/desktop dev        # Vite on http://localhost:1420
pnpm --dir apps/desktop tauri dev  # Tauri desktop window
```

> **Android:** the Android project and build are intentionally deferred to the Phase 6 WebRTC spike (see [ROADMAP.md](ROADMAP.md) and [ADR-0008](adr/0008-client-strategy-pc-and-android.md)).

## 3. Environment variables

The root `.env.example` is the Phase 0 template. Copy it to `.env` (untracked) and adjust values locally. **Never commit `.env` or real secrets.** The dev compose file reads its variables via `--env-file .env`, and the API reads its variables from the process environment (or the local `.env`).

### 3.1 Phase 0 variables

| Variable | Required | Default | Read by | Notes |
| --- | --- | --- | --- | --- |
| `VIMTO_HOST` | No | `127.0.0.1` | API | Bind address. Use `0.0.0.0` inside containers. |
| `VIMTO_PORT` | No | `8080` | API | HTTP listen port. |
| `VIMTO_ENV` | No | `development` | API | `development` or `production`. |
| `DATABASE_URL` | **Yes** | — | API | PostgreSQL connection string, e.g. `postgres://vimto:<POSTGRES_PASSWORD>@127.0.0.1:5432/vimto`. Must match the dev compose credentials. |
| `POSTGRES_PASSWORD` | **Yes** (dev compose) | — | `infrastructure/docker-compose.yml` | Password for the dev `vimto` database user; keep `DATABASE_URL` in sync. Not read by the API directly. |
| `VIMTO_CORS_ORIGINS` | No | `http://localhost:1420,tauri://localhost,https://tauri.localhost,http://tauri.localhost` | API | Comma-separated browser-origin allowlist for Tauri/Vite clients. |
| `VITE_API_URL` | No | `http://127.0.0.1:8080` | Frontend (Vite) | Base URL the frontend calls. Set in the frontend environment, not in the API. |

### 3.2 Planned variables

| Variable | Phase | Notes |
| --- | --- | --- |
| `VIMTO_REGISTRATION_CODE` | 1 (planned) | Platform registration/invite code enforced server-side during `POST /v1/auth/register`. **Not present in the Phase 0 `.env.example` and not read by the Phase 0 API.** Add it to `.env.example` with a placeholder when Phase 1 lands; keep the real value out of Git. |

The `vimto-api` binary loads `.env` from the working directory when present (`dotenvy`); process environment variables take precedence as usual. It also honors the standard `RUST_LOG` tracing filter (default `vimto_api=info,tower_http=info` when unset or invalid); `RUST_LOG` is optional and not part of `.env.example`.

Future phases will also introduce LiveKit configuration (API key/secret, URL, webhook settings) for the API and LiveKit itself; those are documented when Phase 6/8 arrives.

## 4. Common commands

| Task | Command |
| --- | --- |
| Start dev Postgres | `docker compose --env-file .env -f infrastructure/docker-compose.yml up -d` |
| Stop dev Postgres | `docker compose --env-file .env -f infrastructure/docker-compose.yml down` |
| Postgres logs | `docker compose --env-file .env -f infrastructure/docker-compose.yml logs -f postgres` |
| Run the API | `cargo run -p vimto-api` |
| Check liveness | `curl http://127.0.0.1:8080/healthz` |
| Check readiness | `curl http://127.0.0.1:8080/readyz` |
| Install frontend deps | `pnpm --dir apps/desktop install` |
| Run frontend in browser (Vite, port 1420) | `pnpm --dir apps/desktop dev` |
| Run frontend in Tauri shell | `pnpm --dir apps/desktop tauri dev` |
| Frontend typecheck | `pnpm --dir apps/desktop typecheck` (`tsc --noEmit`) |
| Frontend production build | `pnpm --dir apps/desktop build` (`tsc --noEmit && vite build`) |
| Format check | `cargo fmt --all --check` |
| Lint (CI-strict) | `cargo clippy --workspace --all-targets -- -D warnings` |
| Tests | `cargo test --workspace` (needs `DATABASE_URL` for DB-backed tests) |
| Build | `cargo build --workspace` |

Frontend CI runs `pnpm install --frozen-lockfile`, `pnpm typecheck`, and `pnpm build` inside `apps/desktop`.

## 5. Database migrations

Migrations live in the root `migrations/` directory and are managed with `sqlx-cli`. Later phases also embed them into the API binary via `sqlx::migrate!("./migrations")` (see `migrations/README.md`); Phase 0 ships no schema yet — only a placeholder in `migrations/`.

### 5.1 Install the SQLx CLI (optional, one-time)

```powershell
cargo install sqlx-cli --no-default-features --features rustls,postgres
```

### 5.2 Create a migration

```powershell
sqlx migrate add <descriptive_name>
```

This creates a timestamped SQL file in `migrations/`. Write the schema change (tables, indexes, constraints) there. Use `sqlx migrate add -r <name>` if you want a paired up/down migration.

### 5.3 Apply migrations

With Postgres running and `DATABASE_URL` set (the CLI also reads the root `.env`):

```powershell
sqlx migrate run
sqlx migrate info    # optional: list applied/pending migrations
```

Phase 1 introduces the first real schema migrations (users, refresh tokens). Subsequent phases add their tables in the phase that owns them — see [ARCHITECTURE.md §4](ARCHITECTURE.md#4-data-model-planned-phase-1).

### 5.4 Rules of thumb

- **Never edit a migration that has already been applied** to a shared database; add a new migration instead.
- Migrations are forward-only in shared environments. Reversible (`-r`) migrations are for local convenience only.
- The API's runtime SQL should live in the owning domain crate; migrations are reviewed like code.
- To rebuild a local database from scratch, remove the dev volume with `docker compose --env-file .env -f infrastructure/docker-compose.yml down -v` and re-run the compose + `sqlx migrate run` steps. This deletes local data only.

### 5.5 Offline/compile-time-checked queries (future)

When SQLx compile-time-checked query macros (`query!`, `query_as!`) are adopted, builds need either a live `DATABASE_URL` or cached query metadata:

```powershell
cargo sqlx prepare             # writes .sqlx/ metadata for offline builds
cargo sqlx prepare --check     # CI check that the cache is current
```

The generated `.sqlx/` directory is committed so builds work without a database. This is planned for a later phase; the CI Postgres service currently provides a live database for Rust builds and tests. Exact command usage is documented when that workflow is adopted.

## 6. Testing

### 6.1 Layers

| Layer | Where | What it covers |
| --- | --- | --- |
| Unit tests | Domain crates (`crates/*`) | Pure domain logic: validation, role/permission helpers, token rotation rules, state transitions. No Axum or HTTP types. |
| Integration tests | `server/api` (and crate tests that need Postgres) | Routes, extractors, error mapping, SQL queries, permission enforcement. Run against a real Postgres (local compose or CI service). |
| Permission tests | Per phase (starting Phase 2) | Each phase's acceptance criteria include negative authorization cases (e.g., non-member rejected, member cannot rotate invite code, non-author cannot edit). |
| Frontend checks | CI frontend job | Frozen-lockfile install, typecheck, production build. |

### 6.2 Running tests

```powershell
cargo test --workspace              # all Rust tests (set DATABASE_URL for DB-backed tests)
cargo test -p <crate>               # a single crate
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

Guidance:

- Keep domain tests fast and deterministic; inject traits for clocks, RNG, and stores where behavior depends on time or randomness (token expiry, ring timeouts, tickets).
- Use the in-memory `TicketStore`/`EventBus`/`PresenceStore` implementations in tests; Redis adapters, when added, get their own tests.
- Integration tests call `vimto_api::build_app` and exercise the router in-process (e.g., via `tower::ServiceExt::oneshot`), without binding a port — see `server/api/tests/health.rs`. Phase 0's tests use a lazy pool pointed at an unreachable port where no database is needed; DB-backed tests should obtain `DATABASE_URL` from the environment, skip nothing silently, and remain easy to run locally via the dev compose file.
- Do not run the full suite when a targeted crate or test is sufficient during development.

### 6.3 CI

`.github/workflows/ci.yml` runs two jobs on changes:

- **Rust job:** `cargo fmt` check, `cargo clippy` with `-D warnings`, `cargo test`, and `cargo build`, with a PostgreSQL service container available for DB-backed tests/builds.
- **Frontend job:** pnpm install with a frozen lockfile, typecheck, and production build.

CI must stay green on every change. See [ROADMAP.md](ROADMAP.md) for phase acceptance criteria.

## 7. Code conventions

### 7.1 Architecture boundaries (enforced in review)

- **No Axum/HTTP in domain crates.** `crates/*` contain services, SQLx queries, domain errors, and DTOs only. Routers, middleware, extractors, status codes, CORS, and WebSocket handling live in `server/api`.
- **Domain crates never depend on each other.** The dependency graph is `crates/common ← domain crates ← server/api`. Cross-domain authorization (for example, authorizing a voice join against community membership and call eligibility) is orchestrated in `server/api`.
- **`server/api` is the composition root.** It owns `/v1` routes, auth extractors, rate limiting, the WS gateway, the LiveKit webhook endpoint, and mapping domain errors to the JSON error envelope.
- **The frontend never depends on backend internals.** `apps/desktop` talks only HTTP/WS as documented in [PROTOCOL.md](PROTOCOL.md). `apps/desktop/src-tauri` stays excluded from the root Cargo workspace.

### 7.2 Data and identifiers

- **IDs:** UUIDv7 for messages and primary entities (time-ordered, index-friendly); UUIDv4 is acceptable for opaque tokens.
- **Usernames:** stored as `citext` and unique case-insensitively; treat them case-insensitively in validation too.
- **Timestamps:** store and transmit in UTC (`timestamptz` in Postgres; RFC 3339 strings on the wire).
- **Messages:** `content` ≤ 4000 characters; deletes are tombstones (`deleted_at`), never hard deletes; deleted content is not served to clients.
- **Friendships:** always stored canonically with `user_a < user_b` and `UNIQUE (user_a, user_b)` so duplicate and reverse requests are impossible.
- **Voice participant state is not persisted.** LiveKit is the source of truth; the in-memory map is fed by verified webhooks.

### 7.3 Errors and API responses

- Use the error envelope `{ "error": { "code": "UPPER_SNAKE_CASE", "message": "..." } }` for every non-2xx REST response.
- Domain crates return typed domain errors; `server/api` maps them to HTTP status + envelope code. Domain crates must not know HTTP status codes.
- Do not leak sensitive details (SQL errors, tokens, internal paths) in `message`.
- WebSocket frames always use `{ "v": 1, "type": "...", "payload": { ... } }`. Wire types live in `crates/common`; keep [PROTOCOL.md](PROTOCOL.md) in sync when they change.

### 7.4 Security

- **No secrets in Git.** Never commit `.env`, real credentials, API keys, or registration codes. `.env.example` holds placeholders only.
- **Passwords:** Argon2id only. Never log passwords, password hashes, access tokens, refresh tokens, or WS tickets.
- **Refresh tokens:** 32 random bytes; only the SHA-256 hash is stored. Rotate on every use; revoke the whole family on reuse.
- **Access tokens never in URLs.** WebSocket auth uses single-use 60 s tickets from `POST /v1/auth/ws-ticket`.
- **Client storage:** refresh tokens go in OS secure storage, never `localStorage`.
- **CORS:** keep `VIMTO_CORS_ORIGINS` an explicit allowlist; do not enable wildcard origins with credentials.
- **Media:** mic/camera acquisition only after explicit user action (Join / accept). Mute and deafen are client-side state only.
- **Rate limits:** apply to auth, WS ticket issuance, message send, and LiveKit token issuance; keep the limiter behind its trait.

### 7.5 Real-time and state

- WebSocket events are best-effort; REST is the source of truth after reconnect. Never make correctness depend on receiving a WS frame.
- In-process state (`EventBus`, `PresenceStore`, `TicketStore`, rate limiter) must be accessed through its trait so Redis adapters can be added without rewriting domain logic. The system is single-instance until those adapters exist.

### 7.6 Rust and TypeScript style

- Rust: `rustfmt` formatting, clean `clippy -D warnings`, `thiserror`-style typed errors in crates, no panics on request paths for user-triggerable errors, `tracing` for structured logs.
- TypeScript/React: strict typing, protocol types mirrored from [PROTOCOL.md](PROTOCOL.md), no backend-internal imports, Vite + pnpm.

### 7.7 Documentation and decisions

- Update [PROTOCOL.md](PROTOCOL.md) in the same change as any wire-contract change and [ARCHITECTURE.md](ARCHITECTURE.md) for structural changes.
- Record significant architecture decisions as ADRs in `docs/adr/` (next number `0009`).
- Clearly label planned features as planned; do not document unimplemented behavior as if it were live.

## 8. Phase 0 artifact map

| Path | Purpose |
| --- | --- |
| `README.md` | Project overview, quickstart, documentation index. |
| `.env.example` | Phase 0 environment template. |
| `Cargo.toml` | Root Cargo workspace (MIT). |
| `crates/common`, `crates/auth`, `crates/messaging`, `crates/presence`, `crates/communities`, `crates/voice` | Domain crates and shared protocol crate. |
| `server/api` | Axum 0.8 API binary (package `vimto-api`) exposing `/healthz` and `/readyz`. |
| `infrastructure/docker-compose.yml` | Development Postgres 17 service. |
| `migrations/` | SQLx migrations (first real migrations arrive in Phase 1). |
| `apps/desktop` | Tauri 2 + React + TypeScript frontend shell. |
| `.github/workflows/ci.yml` | Rust and frontend CI. |
| `docs/` | Architecture, protocol, development, roadmap, ADRs, and UX/design docs (`docs/design/`, owned by the design track). |
