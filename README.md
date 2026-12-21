# Vimto

**Private communication, without the bloat.**

Vimto is a private Discord alternative for a friend group: invite-only access, community text channels, direct messages, presence, voice channels, and 1:1 calls with video. There is no public sign-up, no discovery, and no feature sprawl. The initial release targets 5–10 users, and the architecture is designed so that growth does not force a rewrite.

> **Status:** **Phase 1 — Auth & users is complete** (Phase 0 — Foundations complete before it). You can register with an invite code, sign in, stay signed in across restarts, edit your profile, and sign out — through the REST API and the desktop UI. Everything else is planned and tracked in [docs/ROADMAP.md](docs/ROADMAP.md).

---

## What works now (through Phase 1)

| Area | State |
| --- | --- |
| API | Rust backend (`server/api`, package `vimto-api`, Axum 0.8). Health: `GET /healthz` (liveness, no database) and `GET /readyz` (pings Postgres; `200` ready / `503` unavailable). Auth & users under `/v1`: `POST /v1/auth/register` (invite-code gated, `201 {user}`), `POST /v1/auth/login`, `POST /v1/auth/refresh`, `POST /v1/auth/logout` (`204`, idempotent), `GET/PATCH /v1/users/me`, `GET /v1/users/{id}`. Errors use `{ "error": { "code", "message" } }`; every `429` includes `Retry-After`. |
| Database | Development Postgres 17 (`postgres:17-alpine`) via `infrastructure/docker-compose.yml`, bound to `127.0.0.1:5432` with database/user `vimto`. Phase 1 migrations create `users` and `refresh_tokens` (`20261221000001_create_auth_tables.sql`) and index `refresh_tokens(expires_at)` (`20261221000002_refresh_tokens_expires_at_idx.sql`); embedded migrations are applied automatically when the API starts. |
| Auth & security | Argon2id password hashing. HS256 access JWT (~15 min, signed with `VIMTO_JWT_SECRET`). Opaque 32-byte refresh token stored only as SHA-256, rotated on every refresh, whole rotation family revoked on reuse. Registration requires the platform code in `VIMTO_REGISTRATION_CODE` (case-insensitive, constant-time compare). In-process rate limits on register/refresh (every request) and login (failed attempts only), with `Retry-After` on `429`. Every `/v1/*` response sends `Cache-Control: no-store`. Refresh tokens on desktop live in the OS keychain via Tauri `keyring` commands — never `localStorage`. |
| Desktop frontend | Tauri 2 + React + TypeScript (Vite, pnpm) in `apps/desktop`: Sign in, Create account (invite code), session restore on launch, and a Phase 1 authenticated placeholder with a profile editor and Sign out. Runs in the Tauri dev window or in the browser via Vite on port `1420`. Android init is deferred to the Phase 6 spike. |
| Tests & CI | `cargo test --workspace` needs Postgres running and `DATABASE_URL` set (or in `.env`): 78 passing tests — 25 `vimto-api` unit, 24 auth integration, 5 health integration, 20 `vimto-auth` unit, 4 `vimto-common` unit. `.github/workflows/ci.yml` runs the Rust job (fmt, clippy `-D warnings`, tests, build with a Postgres service) and the frontend job (frozen-lockfile install, typecheck, build). |
| Docs | Architecture, protocol (Phase 1 contracts final), development guide, roadmap, ADRs, and [`context.md`](context.md) for a one-file quick context. |

**Not yet implemented:** WebSocket gateway and `POST /v1/auth/ws-ticket` (Phase 3), communities/channels (Phase 2), messaging (Phase 4), friends/blocks (Phase 5), voice (Phase 6), calls (Phase 7), production deployment (Phase 8). Password reset, email, and account lockout are not part of v1. See the [roadmap](docs/ROADMAP.md).

---

## Stack

| Layer | Choice | Notes |
| --- | --- | --- |
| Backend | Rust (stable ≥ 1.85, edition 2024), Axum 0.8, SQLx 0.8 | Modular monolith: domain crates + `server/api` composition root; runtime SQLx queries (`query`/`query_as`). |
| Database | PostgreSQL 17, SQLx 0.8 | Pooled async SQL; migrations in `migrations/` (embedded and applied at API startup, authored with `sqlx-cli`); UUIDv7 ids, `citext` usernames. |
| Auth | Argon2id, HS256 JWT (~15 min), rotating opaque refresh tokens | Invite-code registration (`VIMTO_REGISTRATION_CODE`); in-process rate limits behind a `RateLimiter` trait. Implemented in Phase 1. |
| Real-time | WebSocket + in-process event bus (`tokio::broadcast`) | Best-effort notification fan-out; REST is the source of truth after reconnect. Planned (Phase 3+). |
| Voice / video | Self-hosted LiveKit (SFU) with built-in TURN | Token minting from Rust via `livekit-api`; planned for Phase 6/7. |
| Desktop client | Tauri 2 + React + TypeScript + Vite (pnpm) | Windows PC first (`apps/desktop`); auth UI, profile editor, OS-keychain session storage. |
| Mobile client | Tauri 2 mobile target (Android System WebView) | Same React app; validated by a Phase 6 spike, Capacitor is the fallback shell. No Linux desktop client. |
| Edge / deploy | Docker Compose on a single Linux VPS, Caddy | Production compose, Caddy, LiveKit public ports, and backups are Phase 8. |
| CI | GitHub Actions | Rust + frontend jobs. |

---

## Prerequisites

- **Rust** stable ≥ 1.85 (via [rustup](https://rustup.rs/))
- **Node.js 24** and **pnpm 12**
- **Docker** with Docker Compose v2 (for the development Postgres)
- **SQLx CLI** (optional; only needed to author new migrations — the API applies them automatically at startup)

---

## Quickstart

Run all commands from the repository root.

### 1. Configure the environment

```powershell
Copy-Item .env.example .env
```

`.env` now holds two required secrets besides the database settings:

- `VIMTO_REGISTRATION_CODE` — the platform invite code required by `POST /v1/auth/register` (non-empty; compared trimmed + uppercased, so case does not matter).
- `VIMTO_JWT_SECRET` — HS256 signing key for access tokens, at least 32 bytes (generate a real one with `openssl rand -hex 32`).

For local development the clearly fake placeholders in `.env.example` (`CHANGE_ME_DEV_CODE` and a placeholder JWT secret) work as-is. Optional: `VIMTO_ACCESS_TOKEN_TTL_SECS` (default 900, allowed 1–3600) and `VIMTO_REFRESH_TOKEN_TTL_DAYS` (default 30, allowed 1–365); out-of-range values fail startup. `VIMTO_CORS_ORIGINS` falls back to the dev origins while `VIMTO_ENV=development`, but **must be set explicitly when `VIMTO_ENV=production`**. The development compose file and the API both read this file; `DATABASE_URL` must point at the `vimto` database and match `POSTGRES_PASSWORD`. Never commit `.env`.

### 2. Start the development database

```powershell
docker compose --env-file .env -f infrastructure/docker-compose.yml up -d
```

This starts `postgres:17-alpine` on `127.0.0.1:5432` with database `vimto` and user `vimto`.

### 3. Run the API

```powershell
cargo run -p vimto-api
```

The API listens on `VIMTO_HOST:VIMTO_PORT` (default `127.0.0.1:8080`), connects to Postgres, and applies its embedded migrations automatically (creating `users` and `refresh_tokens` on first start; a migration failure aborts startup). It fails fast if `DATABASE_URL`, `VIMTO_REGISTRATION_CODE`, or `VIMTO_JWT_SECRET` is missing/invalid. Check it:

```powershell
curl http://127.0.0.1:8080/healthz
curl http://127.0.0.1:8080/readyz
```

- `/healthz` returns `200` as long as the process is alive (it does not touch the database).
- `/readyz` returns `200` when the database ping succeeds and `503` when it does not.

Auth and user endpoints available now: `POST /v1/auth/register`, `POST /v1/auth/login`, `POST /v1/auth/refresh`, `POST /v1/auth/logout`, `GET /v1/users/me`, `PATCH /v1/users/me`, `GET /v1/users/{id}`. Request/response shapes, validation rules, and rate limits are documented in [docs/PROTOCOL.md §4](docs/PROTOCOL.md#4-authentication-and-users-implemented-phase-1-ws-ticket-planned-for-phase-3).

### 4. Run the frontend

```powershell
pnpm --dir apps/desktop install
pnpm --dir apps/desktop dev        # Vite dev server on http://localhost:1420
# or, in the Tauri desktop shell:
pnpm --dir apps/desktop tauri dev
```

The frontend calls `VITE_API_URL` (default `http://127.0.0.1:8080`). Use **Create account** with the registration code from your `.env` (the placeholder `CHANGE_ME_DEV_CODE` by default), or **Sign in** if you already registered. In the Tauri shell on Windows the refresh token is stored in the OS keychain (session survives restarts); the plain browser dev server keeps it in memory only, so reloading the page signs you out. Sign out from the profile screen.

### 5. Run the tests (optional)

With Postgres still running (the .env values are read automatically):

```powershell
cargo test --workspace
```

The auth integration tests apply the embedded migrations themselves and isolate data with unique usernames, so they can run against the dev database without cleanup.

### 6. Stop the database

```powershell
docker compose --env-file .env -f infrastructure/docker-compose.yml down
```

For environment variables, migrations, testing, and conventions, see [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

---

## Repository layout

```text
Vimto/
├── apps/
│   └── desktop/              # Tauri 2 + React + TypeScript client (Windows; Android target planned)
│       ├── src/              # React application (Vite, port 1420 in dev)
│       └── src-tauri/        # Tauri Rust shell (excluded from the root Cargo workspace)
├── crates/
│   ├── common/               # Shared wire DTOs (PublicUser, auth requests/responses), protocol version
│   ├── auth/                 # Implemented: accounts, Argon2id, access JWT, refresh-token families, profiles (Phase 1)
│   ├── messaging/            # Messages, read state, tombstone deletes (Phase 4, placeholder)
│   ├── presence/             # Presence model and store (Phase 3, placeholder)
│   ├── communities/          # Communities, members, roles, channels, invites (Phase 2, placeholder)
│   └── voice/                # LiveKit token minting and voice/call rules (Phase 6–7, placeholder)
├── server/
│   └── api/                  # Axum 0.8 composition root — package `vimto-api` (routes, config, error envelope, rate limiter, tests)
├── infrastructure/
│   ├── docker-compose.yml    # Development Postgres (production compose is Phase 8)
│   ├── caddy/                # Phase 8 placeholder (Caddyfile)
│   └── livekit/              # Phase 8 placeholder (LiveKit config)
├── migrations/               # SQLx migrations — embedded and applied at API startup (two Phase 1 auth migrations)
├── docs/
│   ├── ARCHITECTURE.md       # System design, data model, media, deployment, risks
│   ├── PROTOCOL.md           # REST conventions, auth contracts, WebSocket protocol, event catalogue
│   ├── DEVELOPMENT.md        # Setup, env vars, migrations, testing, conventions
│   ├── ROADMAP.md            # Phase plan, acceptance criteria, backlog
│   ├── adr/                  # Architecture Decision Records (0001–0008)
│   └── design/               # UX spec, design tokens, components, wireframes
├── .github/
│   └── workflows/
│       └── ci.yml            # Rust and frontend CI jobs
├── .env.example              # Environment template (Phases 0–1, dev placeholders)
├── .gitignore
├── context.md                # Single-file agent/contributor quick context
├── rust-toolchain.toml       # Stable toolchain + rustfmt, clippy
└── Cargo.toml                # Root Cargo workspace (MIT)
```

Domain crates contain services, SQLx queries, domain errors, and DTOs only — never Axum or HTTP code. `server/api` wires routers, middleware, auth extractors, the WebSocket gateway, and cross-domain orchestration. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

---

## Documentation

| Document | What it covers |
| --- | --- |
| [context.md](context.md) | Single-file quick context for agents and contributors (read first). |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | System context, modular monolith boundaries, data model, auth, real-time, media, client and deployment strategy, risks. |
| [docs/PROTOCOL.md](docs/PROTOCOL.md) | REST conventions and endpoint catalogue, error envelope, rate limits, implemented auth contracts, WebSocket envelope and event/command catalogue, versioning. |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | Local setup, environment variables, commands, migrations, testing, code conventions. |
| [docs/ROADMAP.md](docs/ROADMAP.md) | Phases 0–8, acceptance criteria, next-phase backlog, out-of-scope list. |
| [docs/adr/README.md](docs/adr/README.md) | Index of Architecture Decision Records. |
| [docs/design/UX_SPEC.md](docs/design/UX_SPEC.md) | UX specification (owned by the design track). |
| [docs/design/DESIGN_TOKENS.md](docs/design/DESIGN_TOKENS.md) | Design tokens. |
| [docs/design/COMPONENTS.md](docs/design/COMPONENTS.md) | Component inventory. |
| [docs/design/WIREFRAMES.md](docs/design/WIREFRAMES.md) | Wireframes. |

---

## License

MIT. See the workspace `Cargo.toml` for the license declaration.
