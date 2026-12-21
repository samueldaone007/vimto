# Vimto

**Private communication, without the bloat.**

Vimto is a private Discord alternative for a friend group: invite-only access, community text channels, direct messages, presence, voice channels, and 1:1 calls with video. There is no public sign-up, no discovery, and no feature sprawl. The initial release targets 5–10 users, and the architecture is designed so that growth does not force a rewrite.

> **Status:** **Phases 0–2 are complete** — Foundations, Auth & users, and Communities & channels (backend + desktop UI). **Phase 3 (real-time core) and Phase 4 (messaging) are complete on the backend**; their desktop UIs (WebSocket client, presence, chat) are still pending. Friends/blocks (Phase 5) are in progress and not yet available. Details in [docs/ROADMAP.md](docs/ROADMAP.md).

---

## What works now (through Phase 4 backend / Phase 2 UI)

| Area | State |
| --- | --- |
| API | Rust backend (`server/api`, package `vimto-api`, Axum 0.8). Health: `GET /healthz` (liveness) and `GET /readyz` (pings Postgres; `200` ready / `503` unavailable). Under `/v1`: auth & users (`/v1/auth/register`, `/login`, `/refresh`, `/logout`, `/ws-ticket`; `GET/PATCH /v1/users/me`; `GET /v1/users/{id}`), communities & channels (`/v1/communities`, `/join`, `/members`, `/invite/rotate`, `/channels`), messages & read state (`/v1/channels/{id}/messages`, `/v1/messages/{id}`, `/v1/channels/{id}/read`), and the WebSocket gateway `GET /v1/ws?ticket=…`. Errors use `{ "error": { "code", "message" } }`; every `429` carries `Retry-After`; every `/v1/*` response sends `Cache-Control: no-store`. |
| Database | Development Postgres 17 (`postgres:17-alpine`) via `infrastructure/docker-compose.yml`, bound to `127.0.0.1:5432` with database/user `vimto`. Four embedded migrations create `users`, `refresh_tokens` (plus an `expires_at` index), `communities`, `community_members`, `channels`, `messages` (index `(channel_id, id DESC)`), and `channel_reads`; they are applied automatically when the API starts. |
| Real-time & messaging (backend) | `POST /v1/auth/ws-ticket` mints single-use WS tickets (SHA-256 hash in memory, 60 s default TTL, max 20 live per user). `GET /v1/ws?ticket=…` sends a `ready` snapshot (user, communities with channels, online users, read state) and best-effort events: presence (30 s grace window), community/member/channel changes, `message.created|updated|deleted`, `typing.started`. Send/edit/tombstone-delete messages, cursor pagination (`limit` 1–100), forward-only read markers, typing coalescing. Heartbeat: ping 25 s, idle close 75 s. |
| Auth & security | Argon2id password hashing. HS256 access JWT (~15 min, signed with `VIMTO_JWT_SECRET`). Opaque 32-byte refresh token stored only as SHA-256, rotated on every refresh, whole rotation family revoked on reuse. Registration requires the platform code in `VIMTO_REGISTRATION_CODE` (case-insensitive, constant-time compare). In-process rate limits: register, refresh, community join, WS ticket, and message send consume a slot per request; login counts failed attempts only; `Retry-After` on `429`. Refresh tokens on desktop live in the OS keychain via Tauri `keyring` commands — never `localStorage`. |
| Desktop frontend | Tauri 2 + React + TypeScript (Vite, pnpm) in `apps/desktop`: Sign in, Create account (invite code), session restore on launch, and the Cordial Press community workspace — community spine, channel index, create/join dialogs, community settings tabs (General / Invites / Members / Channels, ownership-transfer and leave/delete confirmations, channel create/edit/delete), profile dialog, sign out. Text channels currently show a Phase 4 placeholder and voice channels a "later phase" placeholder; the WebSocket/presence UI and chat UI are pending. Runs in the Tauri dev window or in the browser via Vite on port `1420`; Android init is deferred to the Phase 6 spike. |
| Tests & CI | `cargo test --workspace` needs Postgres running and `DATABASE_URL` set (or in `.env`): **140 passing tests** — 29 `vimto-api` unit, 24 auth, 10 communities, 5 health, 7 messages, 11 ws integration, 20 `vimto-auth` unit, 11 `vimto-common` unit, 9 `vimto-communities` unit, 3 `vimto-messaging` unit, 11 `vimto-presence` unit. `.github/workflows/ci.yml` runs the Rust job (fmt, clippy `-D warnings`, tests, build with a Postgres service) and the frontend job (frozen-lockfile install, typecheck, build). |
| Docs | Architecture, protocol (Phases 0–4 contracts final), development guide, roadmap, ADRs, phase reports (`docs/reports/`), and [`context.md`](context.md) for a one-file quick context (may lag the latest phase). |

**Not yet implemented:** desktop WebSocket client / presence UI and chat UI (Phase 3–4 frontend — chat is next), friends/blocks/user search (Phase 5, in progress), voice channels (Phase 6), 1:1 calls (Phase 7), production deployment (Phase 8). Password reset, email, and account lockout are not part of v1. See the [roadmap](docs/ROADMAP.md).

---

## Stack

| Layer | Choice | Notes |
| --- | --- | --- |
| Backend | Rust (stable ≥ 1.85, edition 2024), Axum 0.8, SQLx 0.8 | Modular monolith: domain crates + `server/api` composition root; runtime SQLx queries (`query`/`query_as`). |
| Database | PostgreSQL 17, SQLx 0.8 | Pooled async SQL; migrations in `migrations/` (embedded and applied at API startup, authored with `sqlx-cli`); UUIDv7 ids, `citext` usernames. |
| Auth | Argon2id, HS256 JWT (~15 min), rotating opaque refresh tokens | Invite-code registration (`VIMTO_REGISTRATION_CODE`); in-process rate limits behind a `RateLimiter` trait. Implemented in Phase 1. |
| Real-time | WebSocket + in-process event bus (`tokio::broadcast`), presence, single-use tickets | Backend implemented (Phases 3–4): `ready` snapshot, presence grace, event fan-out. Best-effort notifications; REST is the source of truth after reconnect. Desktop WS UI pending. |
| Voice / video | Self-hosted LiveKit (SFU) with built-in TURN | Token minting from Rust via `livekit-api`; planned for Phase 6/7. |
| Desktop client | Tauri 2 + React + TypeScript + Vite (pnpm) | Windows PC first (`apps/desktop`): Cordial Press workspace, auth/profile UI, OS-keychain session storage. Chat and presence UI pending. |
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

For local development the clearly fake placeholders in `.env.example` (`CHANGE_ME_DEV_CODE` and a placeholder JWT secret) work as-is. Optional: `VIMTO_ACCESS_TOKEN_TTL_SECS` (default 900, allowed 1–3600), `VIMTO_REFRESH_TOKEN_TTL_DAYS` (default 30, allowed 1–365), `VIMTO_WS_TICKET_TTL_SECS` (default 60, allowed 5–300), and `VIMTO_PRESENCE_GRACE_SECS` (default 30, allowed 1–300); out-of-range values fail startup. `VIMTO_CORS_ORIGINS` falls back to the dev origins while `VIMTO_ENV=development`, but **must be set explicitly when `VIMTO_ENV=production`**. The development compose file and the API both read this file; `DATABASE_URL` must point at the `vimto` database and match `POSTGRES_PASSWORD`. Never commit `.env`.

### 2. Start the development database

```powershell
docker compose --env-file .env -f infrastructure/docker-compose.yml up -d
```

This starts `postgres:17-alpine` on `127.0.0.1:5432` with database `vimto` and user `vimto`.

### 3. Run the API

```powershell
cargo run -p vimto-api
```

The API listens on `VIMTO_HOST:VIMTO_PORT` (default `127.0.0.1:8080`), connects to Postgres, and applies its four embedded migrations automatically (creating `users`, `refresh_tokens`, `communities`, `community_members`, `channels`, `messages`, and `channel_reads` on first start; a migration failure aborts startup). It fails fast if `DATABASE_URL`, `VIMTO_REGISTRATION_CODE`, or `VIMTO_JWT_SECRET` is missing/invalid. Check it:

```powershell
curl http://127.0.0.1:8080/healthz
curl http://127.0.0.1:8080/readyz
```

- `/healthz` returns `200` as long as the process is alive (it does not touch the database).
- `/readyz` returns `200` when the database ping succeeds and `503` when it does not.

Endpoints available now (all under `/v1`, plus the WebSocket at `/v1/ws`):

- **Auth & users:** `POST /v1/auth/register`, `/login`, `/refresh`, `/logout`, `/ws-ticket`; `GET/PATCH /v1/users/me`; `GET /v1/users/{id}`.
- **Communities & channels:** `POST/GET /v1/communities`, `GET/PATCH/DELETE /v1/communities/{id}`, `POST /v1/communities/join`, `POST /v1/communities/{id}/invite/rotate`, `GET /v1/communities/{id}/members`, `PATCH/DELETE /v1/communities/{id}/members/{user_id}`, `GET/POST /v1/communities/{id}/channels`, `PATCH/DELETE /v1/channels/{id}`.
- **Messages & read state:** `GET/POST /v1/channels/{id}/messages`, `PATCH/DELETE /v1/messages/{id}`, `POST /v1/channels/{id}/read`.
- **Real-time:** `GET /v1/ws?ticket=<ticket>` (obtain a ticket from `POST /v1/auth/ws-ticket`).

Request/response shapes, authorization rules, WebSocket events, and rate limits are documented in [docs/PROTOCOL.md](docs/PROTOCOL.md) (§4 auth, §5 REST, §6 WebSocket). Friends, blocks, voice, and calls are not available yet.

### 4. Run the frontend

```powershell
pnpm --dir apps/desktop install
pnpm --dir apps/desktop dev        # Vite dev server on http://localhost:1420
# or, in the Tauri desktop shell:
pnpm --dir apps/desktop tauri dev
```

The frontend calls `VITE_API_URL` (default `http://127.0.0.1:8080`). Use **Create account** with the registration code from your `.env` (the placeholder `CHANGE_ME_DEV_CODE` by default), or **Sign in** if you already registered. In the Tauri shell on Windows the refresh token is stored in the OS keychain (session survives restarts); the plain browser dev server keeps it in memory only, so reloading the page signs you out.

In the community workspace you can create a community (which comes with default `general` text and `lounge` voice channels) or join one with its invite code, open **Community settings** (General / Invites / Members / Channels), create/edit/delete channels, edit your profile from the avatar menu, and sign out. Text channels currently show a Phase 4 placeholder and voice channels a "later phase" placeholder — the WebSocket/presence and chat UIs are not built yet.

### 5. Run the tests (optional)

With Postgres still running (the .env values are read automatically):

```powershell
cargo test --workspace
```

The database-backed integration tests (auth, communities, messages, WebSocket flows) apply the embedded migrations themselves and isolate data with unique names, so they can run against the dev database without cleanup. WebSocket tests use a `tokio-tungstenite` client against the in-process router.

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
│   ├── common/               # Wire DTOs (users, auth, communities, messages) + authoritative WS protocol types
│   ├── auth/                 # Implemented: accounts, Argon2id, access JWT, refresh-token families, profiles
│   ├── communities/          # Implemented: communities, members, roles, channels, invite codes
│   ├── messaging/            # Implemented: messages, read state, tombstones, typing coalescing
│   ├── presence/             # Implemented: in-process TicketStore, PresenceStore, EventBus
│   └── voice/                # LiveKit token minting and voice/call rules (Phase 6–7, placeholder)
├── server/
│   └── api/                  # Axum 0.8 composition root — package `vimto-api` (routes incl. WS gateway, config, error envelope, rate limiter, realtime glue, tests)
├── infrastructure/
│   ├── docker-compose.yml    # Development Postgres (production compose is Phase 8)
│   ├── caddy/                # Phase 8 placeholder (Caddyfile)
│   └── livekit/              # Phase 8 placeholder (LiveKit config)
├── migrations/               # SQLx migrations — embedded and applied at API startup (4: auth, token index, communities, messages)
├── docs/
│   ├── ARCHITECTURE.md       # System design, data model, media, deployment, risks
│   ├── PROTOCOL.md           # REST + WebSocket contracts (Phases 0–4 final), errors, rate limits
│   ├── DEVELOPMENT.md        # Setup, env vars, migrations, testing, conventions
│   ├── ROADMAP.md            # Phase plan, acceptance criteria, backlog
│   ├── adr/                  # Architecture Decision Records (0001–0008)
│   ├── reports/              # Per-phase reports (phase-1.md)
│   └── design/               # Brand, UX spec, design tokens, components, wireframes
├── .github/
│   └── workflows/
│       └── ci.yml            # Rust and frontend CI jobs
├── .env.example              # Environment template (Phases 0–3, dev placeholders)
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
| [docs/PROTOCOL.md](docs/PROTOCOL.md) | REST and WebSocket contracts (Phases 0–4 implemented, Phase 5+ planned), error envelope, rate limits, event/command catalogue, versioning. |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | Local setup, environment variables, commands, migrations, testing, code conventions. |
| [docs/ROADMAP.md](docs/ROADMAP.md) | Phases 0–8 with current status, acceptance criteria, next-phase backlog, out-of-scope list. |
| [docs/adr/README.md](docs/adr/README.md) | Index of Architecture Decision Records. |
| [docs/reports/phase-1.md](docs/reports/phase-1.md) | Phase 1 report. |
| [docs/design/BRAND.md](docs/design/BRAND.md) | Brand ("Cordial Press") and visual direction (owned by the design track). |
| [docs/design/UX_SPEC.md](docs/design/UX_SPEC.md) | UX specification (owned by the design track). |
| [docs/design/DESIGN_TOKENS.md](docs/design/DESIGN_TOKENS.md) | Design tokens. |
| [docs/design/COMPONENTS.md](docs/design/COMPONENTS.md) | Component inventory. |
| [docs/design/WIREFRAMES.md](docs/design/WIREFRAMES.md) | Wireframes. |

---

## License

MIT. See the workspace `Cargo.toml` for the license declaration.
