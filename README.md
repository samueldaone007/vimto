# Vimto

**Private communication, without the bloat.**

Vimto is a private Discord alternative for a friend group: invite-only access, community text channels, direct messages, presence, voice channels, and 1:1 calls with video. There is no public sign-up, no discovery, and no feature sprawl. The initial release targets 5–10 users, and the architecture is designed so that growth does not force a rewrite.

> **Status:** Phase 0 — Foundations is **complete**. The repository contains a working skeleton: the API boots, Postgres starts in Docker, the frontend shell runs, and CI is wired up. All product features are planned and tracked in [docs/ROADMAP.md](docs/ROADMAP.md).

---

## What works now (Phase 0)

| Area | Phase 0 state |
| --- | --- |
| API | Rust backend (`server/api`, package `vimto-api`, Axum 0.8) boots and serves `GET /healthz` (liveness, no database) and `GET /readyz` (pings Postgres; `200` when ready, `503` with `{"status", "database"}` fields when unavailable). |
| Database | Development Postgres 17 (`postgres:17-alpine`) via `infrastructure/docker-compose.yml`, bound to `127.0.0.1:5432` with database/user `vimto`. Schema migrations are planned for Phase 1+. |
| Workspace | Modular-monolith layout: domain crates under `crates/` and the API composition root in `server/api`. Domain features arrive in later phases. |
| Frontend | Tauri 2 + React + TypeScript (Vite, pnpm) shell in `apps/desktop`. Runs in the browser via Vite on port `1420` or in the Tauri dev window. Android init is deferred to the Phase 6 spike. |
| CI | `.github/workflows/ci.yml`: Rust job (fmt check, clippy with `-D warnings`, tests, build against a Postgres service) and frontend job (frozen-lockfile install, typecheck, build). |
| Docs | Architecture, protocol, development guide, roadmap, and ADRs. |

**Not yet implemented:** authentication, communities/channels, WebSockets, messaging, friends, voice, and calls. There is no production deployment yet. See the [roadmap](docs/ROADMAP.md).

---

## Stack

| Layer | Choice | Notes |
| --- | --- | --- |
| Backend | Rust (stable ≥ 1.85), Axum 0.8 | Modular monolith: domain crates + `server/api` composition root. |
| Database | PostgreSQL 17, SQLx 0.8 | Pooled async SQL, migrations in `migrations/` via `sqlx-cli`; UUIDv7 ids, `citext` usernames. |
| Real-time | WebSocket + in-process event bus (`tokio::broadcast`) | Best-effort notification fan-out; REST is the source of truth after reconnect. |
| Voice / video | Self-hosted LiveKit (SFU) with built-in TURN | Token minting from Rust via `livekit-api`; planned for Phase 6/7. |
| Desktop client | Tauri 2 + React + TypeScript + Vite (pnpm) | Windows PC first (`apps/desktop`). |
| Mobile client | Tauri 2 mobile target (Android System WebView) | Same React app; validated by a Phase 6 spike, Capacitor is the fallback shell. No Linux desktop client. |
| Edge / deploy | Docker Compose on a single Linux VPS, Caddy | Production compose, Caddy, LiveKit public ports, and backups are Phase 8. |
| CI | GitHub Actions | Rust + frontend jobs. |

---

## Prerequisites

- **Rust** stable ≥ 1.85 (via [rustup](https://rustup.rs/))
- **Node.js 24** and **pnpm 12**
- **Docker** with Docker Compose v2 (for the development Postgres)
- **SQLx CLI** (optional; only needed to create/run migrations)

---

## Quickstart

Run all commands from the repository root.

### 1. Configure the environment

```powershell
Copy-Item .env.example .env
```

Edit `.env` if needed. The development compose file and the API both read this file; `DATABASE_URL` must point at the `vimto` database and match `POSTGRES_PASSWORD`.

### 2. Start the development database

```powershell
docker compose --env-file .env -f infrastructure/docker-compose.yml up -d
```

This starts `postgres:17-alpine` on `127.0.0.1:5432` with database `vimto` and user `vimto`.

### 3. Run the API

```powershell
cargo run -p vimto-api
```

The API listens on `VIMTO_HOST:VIMTO_PORT` (default `127.0.0.1:8080`). Check it:

```powershell
curl http://127.0.0.1:8080/healthz
curl http://127.0.0.1:8080/readyz
```

- `/healthz` returns `200` as long as the process is alive (it does not touch the database).
- `/readyz` returns `200` when the database ping succeeds and `503` when it does not.

### 4. Run the frontend

```powershell
pnpm --dir apps/desktop install
pnpm --dir apps/desktop dev        # Vite dev server on http://localhost:1420
# or, in the Tauri desktop shell:
pnpm --dir apps/desktop tauri dev
```

The frontend calls `VITE_API_URL` (default `http://127.0.0.1:8080`).

### 5. Stop the database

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
│   ├── common/               # Shared IDs, WebSocket protocol types, protocol version
│   ├── auth/                 # Accounts, credentials, refresh-token families (Phase 1)
│   ├── messaging/            # Messages, read state, tombstone deletes (Phase 4)
│   ├── presence/             # Presence model and store (Phase 3)
│   ├── communities/          # Communities, members, roles, channels, invites (Phase 2)
│   └── voice/                # LiveKit token minting and voice/call rules (Phase 6–7)
├── server/
│   └── api/                  # Axum 0.8 composition root — package `vimto-api`
├── infrastructure/
│   ├── docker-compose.yml    # Development Postgres (production compose is Phase 8)
│   ├── caddy/                # Phase 8 placeholder (Caddyfile)
│   └── livekit/              # Phase 8 placeholder (LiveKit config)
├── migrations/               # SQLx migrations (managed with sqlx-cli)
├── docs/
│   ├── ARCHITECTURE.md       # System design, data model, media, deployment, risks
│   ├── PROTOCOL.md           # REST conventions, WebSocket protocol, event catalogue
│   ├── DEVELOPMENT.md        # Setup, env vars, migrations, testing, conventions
│   ├── ROADMAP.md            # Phase plan, acceptance criteria, backlog
│   ├── adr/                  # Architecture Decision Records (0001–0008)
│   └── design/               # UX spec, design tokens, components, wireframes
├── .github/
│   └── workflows/
│       └── ci.yml            # Rust and frontend CI jobs
├── .env.example              # Phase 0 environment template
├── .gitignore
├── rust-toolchain.toml       # Stable toolchain + rustfmt, clippy
└── Cargo.toml                # Root Cargo workspace (MIT)
```

Domain crates contain services, SQLx queries, domain errors, and DTOs only — never Axum or HTTP code. `server/api` wires routers, middleware, auth extractors, the WebSocket gateway, and cross-domain orchestration. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

---

## Documentation

| Document | What it covers |
| --- | --- |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | System context, modular monolith boundaries, data model, auth, real-time, media, client and deployment strategy, risks. |
| [docs/PROTOCOL.md](docs/PROTOCOL.md) | REST conventions and endpoint catalogue, error envelope, WebSocket envelope and event/command catalogue, versioning. |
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
