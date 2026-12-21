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

The root `.env.example` is the current template (Phases 0–3). Copy it to `.env` (untracked) and adjust values locally. **Never commit `.env` or real secrets.** The dev compose file reads its variables via `--env-file .env`, and the API reads its variables from the process environment (or the local `.env`). For local development the clearly fake placeholders in `.env.example` (`CHANGE_ME_DEV_CODE`, `change_this_to_a_long_random_secret_at_least_32_bytes`) work as-is.

### 3.1 Backend and infrastructure variables

| Variable | Required | Default | Read by | Notes |
| --- | --- | --- | --- | --- |
| `VIMTO_HOST` | No | `127.0.0.1` | API | Bind address. Use `0.0.0.0` inside containers. |
| `VIMTO_PORT` | No | `8080` | API | HTTP listen port. |
| `VIMTO_ENV` | No | `development` | API | `development` or `production`. |
| `DATABASE_URL` | **Yes** | — | API | PostgreSQL connection string, e.g. `postgres://vimto:<POSTGRES_PASSWORD>@127.0.0.1:5432/vimto`. Must match the dev compose credentials. |
| `POSTGRES_PASSWORD` | **Yes** (dev compose) | — | `infrastructure/docker-compose.yml` | Password for the dev `vimto` database user; keep `DATABASE_URL` in sync. Not read by the API directly. |
| `VIMTO_CORS_ORIGINS` | No in development; **Yes in production** | `http://localhost:1420,tauri://localhost,https://tauri.localhost,http://tauri.localhost` (development only) | API | Comma-separated browser-origin allowlist for Tauri/Vite clients. When `VIMTO_ENV=production` it must be set explicitly — unset/blank is a startup config error; development keeps the default origins. `Retry-After` is exposed via CORS. |
| `VIMTO_REGISTRATION_CODE` | **Yes** (Phase 1) | — | API | Platform invite code required by `POST /v1/auth/register`. Must be non-empty (startup fails otherwise). Submitted and configured values are trimmed, uppercased, and compared in constant time (so casing does not matter to clients). `.env.example` has a fake dev placeholder; use a shared secret in real deployments and rotate if leaked. |
| `VIMTO_JWT_SECRET` | **Yes** (Phase 1) | — | API | HS256 signing key for access tokens; must be at least 32 characters/bytes (startup fails otherwise). Generate a random value, e.g. `openssl rand -hex 32`. |
| `VIMTO_ACCESS_TOKEN_TTL_SECS` | No | `900` | API | Access-token (JWT) lifetime in seconds; must be an integer in **[1, 3600]** (out-of-range fails startup). |
| `VIMTO_REFRESH_TOKEN_TTL_DAYS` | No | `30` | API | Refresh-token lifetime in days; must be an integer in **[1, 365]** (out-of-range fails startup). |
| `VIMTO_WS_TICKET_TTL_SECS` | No | `60` | API | WebSocket ticket lifetime in seconds; must be an integer in **[5, 300]** (Phase 3). |
| `VIMTO_PRESENCE_GRACE_SECS` | No | `30` | API | Grace window in seconds after a user's last WebSocket connection closes before `presence.updated offline` is published; must be an integer in **[1, 300]** (Phase 3). |

`DATABASE_URL`, `VIMTO_REGISTRATION_CODE`, and `VIMTO_JWT_SECRET` are always required, and `VIMTO_CORS_ORIGINS` is additionally required whenever `VIMTO_ENV=production` (in development it falls back to the dev origins above). Token/TTL values are range-checked (`[1, 3600]` s, `[1, 365]` days, `[5, 300]` s for WS tickets, `[1, 300]` s for presence grace). Configuration is validated fail-fast at startup, and `Debug` output for the config redacts the secrets (`[redacted]`).

**Realtime internal defaults (not environment variables, not configurable without code):** server WebSocket Ping every 25 s; a socket with no inbound frame for 75 s is closed; event-bus capacity 1024 events per subscriber (a lagging subscriber is disconnected); at most 20 live WS tickets per user (oldest evicted); `typing.start` coalesced per `(user, channel)` to one broadcast per 3 s (test-overridable via `Config.typing_coalesce_window`).

### 3.2 Frontend variable

| Variable | Required | Default | Read by | Notes |
| --- | --- | --- | --- | --- |
| `VITE_API_URL` | No | `http://127.0.0.1:8080` | Frontend (Vite) | Base URL the frontend calls. Set in the frontend environment, not in the API. |

The `vimto-api` binary loads `.env` from the working directory when present (`dotenvy`); process environment variables take precedence as usual. It also honors the standard `RUST_LOG` tracing filter (default `vimto_api=info,tower_http=info` when unset or invalid); `RUST_LOG` is optional and not part of `.env.example`.

**Startup sequence:** `dotenvy` loads `.env` → `Config` fails fast on invalid/missing values → tracing initializes → `PgPool` connects → embedded SQLx migrations run automatically (failure exits nonzero) → router is built → TCP listener binds with `ConnectInfo<SocketAddr>` → serves with graceful shutdown.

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
| Tests | `cargo test --workspace` (Postgres must be running and `DATABASE_URL` set — see §6) |
| Build | `cargo build --workspace` |
| Check Tauri shell | `cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml` |

Frontend CI runs `pnpm install --frozen-lockfile`, `pnpm typecheck`, and `pnpm build` inside `apps/desktop`.

After registering a local account, you can exercise the API with `curl` — e.g. `POST /v1/auth/register`, `POST /v1/auth/login`, `GET /v1/users/me`, `POST /v1/communities`, `POST /v1/channels/{id}/messages`; see [PROTOCOL.md §4](PROTOCOL.md#4-authentication-and-users-implemented-phases-1-and-3), §5, and §6 for request/response shapes. The desktop UI (`pnpm --dir apps/desktop dev` or `tauri dev`) covers registration with an invite code, sign-in, session restore, the community workspace (create/join, settings tabs, channels), and the profile dialog/sign-out. Text channels currently show a Phase 4 placeholder and voice channels a "later phase" placeholder — the WS client/presence UI and chat UI are pending.

## 5. Database migrations

Migrations live in the root `migrations/` directory. They are **embedded in the API binary** via `sqlx::migrate!("../../migrations")` and **applied automatically at API startup** after the pool connects; if a migration fails, the API exits nonzero. Four migrations exist after Phases 1–4:
- `migrations/20261221000001_create_auth_tables.sql` — `citext` extension plus `users` and `refresh_tokens`.
- `migrations/20261221000002_refresh_tokens_expires_at_idx.sql` — index `refresh_tokens_expires_at_idx` on `refresh_tokens(expires_at)`, reserved for a future expiry/revocation pruning job (pruning is deferred; there are no background workers).
- `migrations/20261221000003_create_communities_tables.sql` — `communities`, `community_members` (partial unique index: one owner per community), `channels`.
- `migrations/20261221000004_create_messages_tables.sql` — `messages` (index `(channel_id, id DESC)`) and `channel_reads`.

`sqlx-cli` remains the tool for authoring new migrations.

### 5.1 Install the SQLx CLI (optional, one-time)

```powershell
cargo install sqlx-cli --no-default-features --features rustls,postgres
```

### 5.2 Create a migration

```powershell
sqlx migrate add <descriptive_name>
```

This creates a timestamped SQL file in `migrations/`. Write the schema change (tables, indexes, constraints) there. Use `sqlx migrate add -r <name>` if you want a paired up/down migration.

### 5.3 Applying migrations

- **Normal path:** start the API (`cargo run -p vimto-api`). Pending embedded migrations are applied automatically; the server refuses to start if a migration fails.
- **Manual/CLI path** (optional, with Postgres running and `DATABASE_URL` set — the CLI also reads the root `.env`):

```powershell
sqlx migrate run
sqlx migrate info    # list applied/pending migrations
```

Phases 1–4 migrations are all applied automatically; later phases add their tables in the phase that owns them — see [ARCHITECTURE.md §4](ARCHITECTURE.md#4-data-model-phases-1-2-and-4-tables-implemented-phase-5-planned).

### 5.4 Rules of thumb

- **Never edit a migration that has already been applied** to a shared database; add a new migration instead.
- Migrations are forward-only in shared environments. Reversible (`-r`) migrations are for local convenience only.
- Runtime SQL lives in the owning domain crate (for example `crates/auth/src/service.rs`), using **runtime SQLx queries** (`query` / `query_as` with bound parameters) — not `query!` macros. Never interpolate user input into SQL strings. Migrations are reviewed like code.
- To rebuild a local database from scratch, remove the dev volume with `docker compose --env-file .env -f infrastructure/docker-compose.yml down -v`, bring Postgres back up, and start the API (or run `sqlx migrate run`). This deletes local data only. The dev database holds the Phase 1–4 tables and rows created by the API and tests.

### 5.5 Offline/compile-time-checked queries (future)

Not in use today: the codebase uses SQLx runtime queries, so no `.sqlx/` offline cache is required to build. If compile-time-checked macros (`query!`, `query_as!`) are adopted later, builds will need either a live `DATABASE_URL` or cached query metadata:

```powershell
cargo sqlx prepare             # would write .sqlx/ metadata for offline builds
cargo sqlx prepare --check     # would verify the cache is current in CI
```

The generated `.sqlx/` directory would then be committed. The CI Postgres service already provides a live database for tests and builds.

## 6. Testing

### 6.1 Layers

| Layer | Where | What it covers |
| --- | --- | --- |
| Unit tests | Domain crates (`crates/*`) and `server/api` modules | Pure logic: validation, password hashing/token rules, config parsing, error mapping, rate limiter, community role rules, ticket store, presence/event bus, message validation/typing coalescing, wire DTOs. No HTTP server or database needed. |
| Integration tests | `server/api/tests/` | Routes, extractors, error mapping, SQL queries, session rotation, permissions, pagination, rate limits, and WebSocket flows. `health.rs` uses an in-process router with a lazy pool (no database); `auth.rs`, `communities.rs`, `messages.rs`, and `ws.rs` run against a real Postgres (local compose or the CI service). |
| Permission tests | Per phase | Negative authorization cases for each phase's acceptance criteria: Phase 1 auth/ownership, Phase 2 communities/channels (non-member 404, role rules, invite rotation/expiry, ownership transfer), Phase 4 messages (author/admin-only edit/delete, non-member rejection, voice-channel rejection). |
| Frontend checks | CI frontend job | Frozen-lockfile install, typecheck, production build. |

### 6.2 Running tests

**Postgres must be running and `DATABASE_URL` must be set (or present in the root `.env`) for the database-backed tests** in `server/api/tests/`. Bring up the dev database first, then run the suite:

```powershell
docker compose --env-file .env -f infrastructure/docker-compose.yml up -d
cargo test --workspace              # all Rust tests (reads DATABASE_URL or the root .env)
cargo test -p vimto-api -p vimto-auth -p vimto-common -p vimto-communities -p vimto-messaging -p vimto-presence   # targeted crates
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
```

The DB-backed integration tests run the embedded migrations themselves once per test binary (and load `DATABASE_URL` from the root `.env` if it is not already in the environment), so no manual migration step is required before `cargo test` — only a reachable Postgres. They panic with a clear message if the database cannot be reached. The WebSocket integration tests (`server/api/tests/ws.rs`) connect a real WebSocket client using `tokio-tungstenite` + `futures-util` (dev-dependencies of `vimto-api`) to the in-process router.

At the Phase 4 backend milestone the suite is **140 passing tests**: 29 `vimto-api` unit, 24 `auth` integration, 10 `communities` integration, 5 `health` integration, 7 `messages` integration, 11 `ws` integration, 20 `vimto-auth` unit, 11 `vimto-common` unit, 9 `vimto-communities` unit, 3 `vimto-messaging` unit, 11 `vimto-presence` unit. (Phase 5 is in progress; update these counts when it lands.)

Guidance:

- Keep domain tests fast and deterministic; inject traits for clocks, RNG, stores, and the rate limiter where behavior depends on time or randomness (token expiry, ring timeouts, tickets, rate-limit windows). Rate limits are configurable on `Config` so tests can override them.
- **Test isolation without cleanup:** integration tests create users/communities with unique names (random suffix) per test so they are parallel-safe, rather than truncating tables; they can run against a shared dev database. Do not assume an empty database; make new tests independent of pre-existing rows.
- Use the in-memory `RateLimiter`/`TicketStore`/`EventBus`/`PresenceStore` implementations in tests; Redis adapters, when added, get their own tests. Presence grace and typing coalescing windows are configurable on `Config` so tests can shorten them.
- HTTP integration tests call `vimto_api::build_app` and exercise the router in-process (e.g., via `tower::ServiceExt::oneshot`), without binding a port; `health.rs` uses a lazy pool pointed at an unreachable port where no database is needed. WebSocket tests (`ws.rs`) bind the built app to an ephemeral local port and drive it with a `tokio-tungstenite` client. DB-backed tests read `DATABASE_URL` from the environment or the root `.env`.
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
- **SQLx:** use runtime queries (`sqlx::query` / `query_as`) with bound parameters; compile-time `query!` macros are not used yet. SQL lives in the owning domain crate; schema changes go through `migrations/`.
- **Usernames:** stored lowercase in a `citext` unique column (3–32 chars `[a-z0-9_.]`; trimmed + lowercased on registration/login); unique case-insensitively, so casing variants are the same account.
- **Timestamps:** store and transmit in UTC (`timestamptz` in Postgres; RFC 3339 strings on the wire).
- **Messages:** `content` ≤ 4000 characters; deletes are tombstones (`deleted_at`), never hard deletes; deleted content is not served to clients.
- **Friendships:** always stored canonically with `user_a < user_b` and `UNIQUE (user_a, user_b)` so duplicate and reverse requests are impossible.
- **Voice participant state is not persisted.** LiveKit is the source of truth; the in-memory map is fed by verified webhooks.

### 7.3 Errors and API responses

- Use the error envelope `{ "error": { "code": "UPPER_SNAKE_CASE", "message": "..." } }` for every non-2xx REST response.
- Domain crates return typed domain errors; `server/api` maps them to HTTP status + envelope code. Domain crates must not know HTTP status codes.
- Do not leak sensitive details (SQL errors, tokens, internal paths) in `message`.
- Every `/v1/*` response — success and errors — carries `Cache-Control: no-store`; `/healthz` and `/readyz` are left unchanged.
- Oversized request bodies (> 1 MiB) are rejected with `400 BAD_REQUEST`, not `413 Payload Too Large` (pinned by a test).
- PATCH handlers ignore unknown JSON fields and apply only allow-listed fields (no mass assignment). For `PATCH /v1/users/me`: omitted fields are unchanged, explicit `null` clears only `avatar_url` and `bio`, and `"display_name": null` behaves as omitted (unchanged).
- WebSocket frames always use `{ "v": 1, "type": "...", "payload": { ... } }`. Wire types live in `crates/common`; keep [PROTOCOL.md](PROTOCOL.md) in sync when they change.

### 7.4 Security

- **No secrets in Git.** Never commit `.env`, real credentials, API keys, registration codes, or JWT secrets. `.env.example` holds clearly fake dev placeholders only (`CHANGE_ME_DEV_CODE`, a placeholder JWT secret). `Config`'s `Debug` output redacts secrets; keep it that way.
- **Passwords:** Argon2id only (default params, on `spawn_blocking`; dummy verification for unknown usernames on login). Never log passwords, password hashes, access tokens, refresh tokens, or WS tickets.
- **Access tokens:** HS256 JWT signed with `VIMTO_JWT_SECRET` (≥ 32 bytes), default TTL 900 s (1–3600 range enforced at startup), claims `sub`/`iat`/`exp`/`iss="vimto"`/`jti`/`typ="access"`, leeway 0. Kept in client memory only. Already-issued tokens stay valid until expiry even after logout (residual window ≤ access TTL).
- **Refresh tokens:** 32 random bytes (base64url, no padding); only the SHA-256 hash is stored. TTL default 30 days (1–365 range enforced at startup). Rotate on every use; the replacement inherits `user_agent`; revoke the whole family on reuse and log a `warn!` with `user_id`/`family_id` only. Logout is idempotent, revokes only the caller's presented token (other sessions stay active), and is a no-op for an already-rotated token. Expired/revoked row pruning is deferred (no background workers in Phase 1).
- **Registration codes:** `VIMTO_REGISTRATION_CODE` is required; compare trimmed + uppercased values in constant time. Never log submitted codes.
- **Access tokens never in URLs.** WebSocket auth uses single-use tickets from `POST /v1/auth/ws-ticket` (32 random bytes, only the SHA-256 hash kept in memory, TTL default 60 s / bounds 5–300, max 20 live per user, atomic consume). If an `Origin` header is present on the WS upgrade it must match `VIMTO_CORS_ORIGINS` (ASCII case-insensitive); an absent `Origin` is allowed for native clients/tests.
- **Client storage:** refresh tokens go in OS secure storage (desktop: OS keychain via Tauri `keyring` commands), never `localStorage`; the browser-dev fallback keeps them in memory only.
- **Rate-limit keys:** key by the TCP peer IP (`ConnectInfo<SocketAddr>`), never trust `X-Forwarded-For`; include `Retry-After` on every 429 and expose it via CORS. Login buckets record failures only (checked before authentication); register and refresh consume on every request.
- **CORS:** keep `VIMTO_CORS_ORIGINS` an explicit allowlist; do not enable wildcard origins with credentials. With `VIMTO_ENV=production` the variable is mandatory (unset/blank fails startup).
- **Media:** mic/camera acquisition only after explicit user action (Join / accept). Mute and deafen are client-side state only.
- **Rate limits:** register, refresh, community join (`join:ip` 10/5 min/IP), WS ticket (`ws_ticket:user` 30/5 min/user), and message send (`message_send:user` 60/min/user) consume a slot on every request; login counts failed attempts only. LiveKit token issuance (Phase 6) follows the same trait.

### 7.5 Real-time and state

- WebSocket events are best-effort; REST is the source of truth after reconnect. Never make correctness depend on receiving a WS frame.
- In-process state (the `RateLimiter`, and later `EventBus`, `PresenceStore`, `TicketStore`) must be accessed through its trait so Redis adapters can be added without rewriting domain logic. The system is single-instance until those adapters exist.

### 7.6 Rust and TypeScript style

- Rust: `rustfmt` formatting, clean `clippy -D warnings`, `thiserror`-style typed errors in crates, no panics on request paths for user-triggerable errors, `tracing` for structured logs.
- TypeScript/React: strict typing, protocol types mirrored from [PROTOCOL.md](PROTOCOL.md), no backend-internal imports, Vite + pnpm.

### 7.7 Documentation and decisions

- Update [PROTOCOL.md](PROTOCOL.md) in the same change as any wire-contract change and [ARCHITECTURE.md](ARCHITECTURE.md) for structural changes.
- Record significant architecture decisions as ADRs in `docs/adr/` (next number `0009`).
- Clearly label planned features as planned; do not document unimplemented behavior as if it were live.

## 8. Repository artifact map (after Phase 4 backend / Phase 2 UI)

| Path | Purpose |
| --- | --- |
| `README.md` | Project overview, quickstart, documentation index. |
| `context.md` | Single-file agent/contributor quick context (owned by the project lead; may lag the latest phase). |
| `docs/reports/` | Per-phase reports (e.g., `phase-1.md`). |
| `.env.example` | Environment template (Phases 0–3 variables, including optional WS/presence settings). |
| `Cargo.toml` | Root Cargo workspace (MIT). |
| `crates/common` | Wire DTOs (users, auth, communities/channels, messages, read state), authoritative WebSocket protocol types (`protocol.rs`), protocol version. |
| `crates/auth` | Auth domain: validation, Argon2id passwords, HS256 access tokens, refresh-token rotation/family revocation, users/profile services with SQLx queries. (Friends/blocks for Phase 5 in progress.) |
| `crates/communities` | Implemented (Phase 2): community/member/channel services, role rules, invite codes, validation, SQLx queries. |
| `crates/messaging` | Implemented (Phase 4): message and read-state services, validation, cursor pagination, typing coalescing helpers. |
| `crates/presence` | Implemented (Phase 3): in-process `TicketStore`, `PresenceStore`, `EventBus` trait implementations. |
| `server/api` | Axum 0.8 binary + library (`vimto-api`): config, error envelope, rate limiter, extractors, `realtime.rs` (presence/fan-out glue), routes (`/healthz`, `/readyz`, `/v1/auth/*`, `/v1/users/*`, `/v1/communities/*`, `/v1/channels/*`, `/v1/messages/*`, `/v1/ws`; `routes/ws.rs`), tests (`tests/{health,auth,communities,messages,ws}.rs`). |
| `crates/voice` | Placeholder for Phases 6–7 (LiveKit tokens, voice/call rules). |
| `infrastructure/docker-compose.yml` | Development Postgres 17 service. |
| `migrations/` | SQLx migrations, embedded and applied at API startup: `…0001` auth tables, `…0002` `refresh_tokens(expires_at)` index, `…0003` communities/members/channels, `…0004` messages/channel_reads. |
| `apps/desktop` | Tauri 2 + React + TypeScript client (Cordial Press design): sign-in, invite-code registration, session restore via refresh token in the OS keychain (Tauri `keyring` commands; service `com.vimto.desktop`, account `vimto-refresh-token`), three-pane community workspace (community spine, channel index, content area), create/join dialogs, community settings tabs (General / Invites / Members / Channels), ownership-transfer and leave/delete confirmations, profile dialog, sign-out, health colophon. Text channels show a Phase 4 placeholder and voice channels a later-phase placeholder; WS client/presence UI and chat UI are pending. |
| `.github/workflows/ci.yml` | Rust and frontend CI. |
| `docs/` | Architecture, protocol, development, roadmap, ADRs, reports, and UX/design docs (`docs/design/`, owned by the design track). |
