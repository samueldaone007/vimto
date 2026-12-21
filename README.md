# Vimto

**Private communication, without the bloat.**

Vimto is a private Discord alternative for a friend group: invite-only access, community text channels, direct messages, presence, voice channels, and 1:1 calls with video. There is no public sign-up, no discovery, and no feature sprawl. The initial release targets 5–10 users, and the architecture is designed so that growth does not force a rewrite.

> **Status:** **Vimto v1 is live — Phases 0–7 complete and the first real hosted deployment is up on `38.86.78.92`.** Web app: **https://vimto.duckdns.org** · API: **https://api.vimto.duckdns.org** · LiveKit: **wss://livekit.vimto.duckdns.org** (public repo: https://github.com/samueldaone007/vimto). Hosted web sessions persist through a secure `HttpOnly` refresh cookie (no JavaScript-accessible refresh token) — verified end-to-end in a headless-Edge clean-profile run against the hosted HTTPS site (reload stays signed in, second tab, logout, WebSocket), and the owner + friend live test on the hosted deployment with real devices completed end-to-end. The Tauri desktop app keeps the refresh token in the OS keyring; registration is invite-only via the platform registration code. Still unverified: the Android build / Tauri Android WebRTC spike, macOS client, physical Android touch, a 20-virtual-user load test, a backup restore drill, TURN/TLS on 443, trusted-proxy rate-limit IPs, host-nginx files as a repo template, and the clean-VPS Caddy template deploy. Details in [docs/ROADMAP.md](docs/ROADMAP.md) and [docs/reports/hosted-deployment.md](docs/reports/hosted-deployment.md).

---

## What works now (v1 — hosted and self-hostable)

| Area | State |
| --- | --- |
| Hosted deployment (live) | Server `38.86.78.92` (Ubuntu 24.04) running host nginx + Let's Encrypt (no Caddy container): `https://vimto.duckdns.org` serves the static web build, `https://api.vimto.duckdns.org` → API `127.0.0.1:8080`, `https://livekit.vimto.duckdns.org` → LiveKit `127.0.0.1:7880`. Compose at `/srv/vimto/infrastructure/docker-compose.yml` runs `api` (GHCR image `ghcr.io/samueldaone007/vimto-api:latest`, built by `.github/workflows/docker-publish.yml`), `postgres`, `livekit`, and a daily `backup` sidecar writing to `/srv/vimto/infrastructure/backups/` (first dump verified). LiveKit media ports: `7881/tcp`, `3479/udp` (built-in TURN; `3478/udp` belongs to the co-hosted NetBird), `50000–50100/udp`. Verified live: `/healthz` + `/readyz` 200, auth/community/message/voice-join smoke, WSS `/v1/ws` → `ready`, web + LiveKit 200, CORS, cookie flow over HTTPS, first backup dump; **browser reload E2E of the cookie sessions** (headless Edge clean profile against `https://vimto.duckdns.org`: first visit quiet Login, register → auto login with `Set-Cookie: vimto_refresh=…; HttpOnly; Secure; SameSite=Lax; Path=/v1/auth; Max-Age=2592000`, reload stays signed in via a silent 200 refresh with no Login flash, second tab signed in, create community + send message after reload, synthetic 401 → one cookie refresh + retry, logout → 204 + clearing cookie and reload stays signed out, WS ticket + `wss` → `ready`, `document.cookie` empty, 0 console errors); and the **owner + friend live test on the hosted deployment (real devices)**. The host-nginx files live on the server only (not yet a repo template); the repo's Caddy-based `infrastructure/docker-compose.prod.yml` remains the clean-VPS template. See [docs/reports/hosted-deployment.md](docs/reports/hosted-deployment.md). |
| API | Rust backend (`server/api`, package `vimto-api`, Axum 0.8). Health: `GET /healthz` (liveness) and `GET /readyz` (pings Postgres; `200` ready / `503` unavailable). Endpoints are listed in Quickstart below and in [docs/PROTOCOL.md](docs/PROTOCOL.md) (§4 auth, §5 REST, §6 WebSocket). Errors use `{ "error": { "code", "message" } }`; every `429` carries `Retry-After`; every `/v1/*` response sends `Cache-Control: no-store`. |
| Database | Development Postgres 17 (`postgres:17-alpine`) via `infrastructure/docker-compose.yml` (`127.0.0.1:5432`, database/user `vimto`). Five embedded migrations create `users`, `refresh_tokens` (+ `expires_at` index), `communities`, `community_members`, `channels`, `messages` (+ `(channel_id, id DESC)` index), `channel_reads`, `friendships`, and `user_blocks`; they are applied automatically when the API starts. Voice participant state is in memory only (no migration). |
| Real-time | `POST /v1/auth/ws-ticket` mints single-use WS tickets (SHA-256 hash in memory, 60 s default TTL, max 20 live per user). `GET /v1/ws?ticket=…` sends `ready` (user, communities with channels, online users, read state, `voice_states`) and best-effort events: presence (30 s grace window), community/member/channel changes, `message.created|updated|deleted`, `typing.started`, `friend.request.created`, `friendship.created|removed`, `voice.state.updated`, and 1:1 call signaling (`call.ring`, `call.accepted`, `call.declined`, `call.ended`). Heartbeat: ping 25 s, idle close 75 s. The desktop app consumes it for presence, chat, workspace updates, and friends. |
| Messaging & friends | Messages: send/edit/tombstone-delete, cursor pagination (`limit` 1–100), forward-only read markers, typing coalescing (3 s). Friends: requests with duplicate/reverse guards and advisory-lock pairing, accept/decline, remove, blocks (blocking atomically deletes any friendship row; unblocking restores nothing), `GET /v1/blocks`, escaped-ILIKE user search (≤ 20 results). |
| Voice (backend + desktop UI) | Backend: `POST /v1/channels/{id}/voice/join` returns a short-lived LiveKit token (room `ch:<channel_id>`, microphone-only) and the public LiveKit URL; `GET /v1/channels/{id}/voice/participants` lists participants from the in-memory map; LiveKit webhooks (`POST /internal/livekit/webhook`, HS256 signature + issuer verified; **enabled by default in dev**) update state and fan out `voice.state.updated`. Desktop voice UI (`apps/desktop/src/features/voice/*`, `livekit-client` 2.26.3): **Join voice / Switch here** (microphone enabled only after the click), **Mute**, **Deafen**, **Leave voice**, ON AIR voice pane with participant tiles, persistent sidebar ON AIR strip, compact 44 px mini-bar + bottom sheet, live participant counts and speaking accent; the roster merges LiveKit participants with server `voice.state.updated` / `ready.voice_states`. Disconnects on leave, logout, channel/community deletion, self removal, or a missing channel on reconnect. Deleting a voice channel best-effort ends its LiveKit room. Real audio was exercised by the owner + friend live test on the hosted deployment (real devices/networks), which completed end-to-end; no separate quality metrics were recorded. |
| 1:1 calls (backend + desktop UI) | Backend: `POST /v1/calls {callee_id, video}` → `201 {call, media}` with the caller's token and `call.ring` to the callee; `POST /v1/calls/{id}/accept` (callee only) → `200 {call, media}` with the callee's token and `call.accepted` to both; `decline` / `cancel` / `end` → `204` with `call.declined` → `call.ended` (decline) or `call.ended` (`cancelled`, `ended`, or `timeout`). Rooms are `call:<call_id>`; tokens are microphone-only or microphone+camera depending on `video`. Calls live in memory (no migration); busy checks block both participants; the ring timeout is `VIMTO_CALL_RING_TIMEOUT_SECS` (default 30 s); terminal states best-effort delete the room; rate limit `call_create:user` 30/5 min/user. Desktop call UI (`apps/desktop/src/features/calls/*`, reusing `livekit-client` 2.26.3): **Call** / **Video call** buttons on accepted friends; incoming ring (Accept / Decline, Escape declines), outgoing "Calling…" (Cancel), connecting, active voice and video overlays (remote full-bleed video, camera-off placeholder, muted mirrored self-view PiP, timer, Mute + Camera toggles, 60 px End call), reconnecting, ended/error states, and toasts for declined/cancelled/timeout (missed call)/ended. Microphone/camera are requested only after explicit accept/start; mic denied shows an error overlay (Try again / End call), camera denied continues audio-only with a notice. Starting or accepting a call leaves an active voice channel first; voice Join/Switch is disabled with "Finish your call first." while a call is active. Real media was exercised by the owner + friend live test on the hosted deployment (real devices/networks), which completed end-to-end; no separate quality metrics were recorded. |
| Auth & security | Argon2id password hashing. HS256 access JWT (~15 min, signed with `VIMTO_JWT_SECRET`). Opaque 32-byte refresh token stored only as SHA-256, rotated on every refresh, whole rotation family revoked on reuse. Registration requires the platform code in `VIMTO_REGISTRATION_CODE` (case-insensitive, constant-time compare). **Web sessions:** with `VIMTO_WEB_SESSION_COOKIES=true` the hosted web build keeps the refresh token in a `vimto_refresh` cookie (`HttpOnly; Secure; SameSite=Lax; Path=/v1/auth; Max-Age=<refresh TTL>`); refresh/logout accept `{}` and cookie-authenticated calls require an allowlisted `Origin`, refresh rotates + re-sets the cookie, and any refresh `401`/logout clears it. Native/Tauri keeps the OS keychain + body-token flow; never `localStorage`. CORS allows credentials for the explicit origin allowlist only. In-process rate limits: register, refresh, community join, WS ticket, message send, friend requests, user search, voice join, and call creation consume a slot per request; login counts failed attempts only; `Retry-After` on `429`. LiveKit tokens are minted with `LIVEKIT_API_SECRET` and never logged. |
| Desktop frontend & hosted web app | Tauri 2 + React + TypeScript (Vite, pnpm) in `apps/desktop` (same codebase builds the hosted web app): Sign in / Create account (invite code), session restore via the OS keychain (Tauri) or the `HttpOnly` cookie (web build with `VITE_WEB_COOKIE_SESSIONS=true`), Cordial Press workspace, message ledger/chat, Friends plate (including Call / Video call), voice channels (Join voice, Switch here, Mute, Deafen, Leave voice, ON AIR pane + sidebar strip, compact mini-bar), and 1:1 call overlays (incoming ring, outgoing "Calling…", active voice/video call with self-view PiP, timer, Mute/Camera toggles, End call). Profile dialog, connection status. Runs in Tauri, via Vite on port `1420`, or as the hosted web build at https://vimto.duckdns.org; Android init is deferred. |
| Tests & CI | `cargo test --workspace` needs Postgres running and `DATABASE_URL` set (or in `.env`): **212 passing tests** — 33 `vimto-api` unit, 24 auth, 10 communities, 11 friends, 5 health, 7 messages, 7 voice, 12 calls, 11 ws, 6 web_sessions integration, 25 `vimto-auth` unit, 11 `vimto-common` unit, 9 `vimto-communities` unit, 3 `vimto-messaging` unit, 11 `vimto-presence` unit, 27 `vimto-voice` unit. `.github/workflows/ci.yml` runs the Rust job (fmt, clippy `-D warnings`, tests, build with a Postgres service) and the frontend job (frozen-lockfile install, typecheck, build); `.github/workflows/docker-publish.yml` builds and pushes the hosted API image to GHCR. |
| Docs | Architecture, protocol (Phases 0–7 contracts final + §4.7 web session cookies), development guide, roadmap, ADRs, phase + hosted reports ([phase 1](docs/reports/phase-1.md), [phase 2](docs/reports/phase-2.md), [phases 3–4](docs/reports/phase-3-4.md), [phase 5](docs/reports/phase-5.md), [phase 6](docs/reports/phase-6.md), [phase 7](docs/reports/phase-7.md), [phase 8](docs/reports/phase-8.md), [hosted deployment](docs/reports/hosted-deployment.md)), and [`context.md`](context.md) (may lag the latest phase). |

**Exercised in practice by the owner + friend live test on the hosted deployment (real devices)** — end-to-end use of the hosted stack, including real media over the hosted LiveKit (and the hosted webhook/participant path); no separate quality metrics or webhook diagnostics were recorded.

**Not yet verified / follow-up:** Android build and the Tauri Android WebRTC/permissions spike, macOS client (not part of v1), physical Android touch behaviour; live 30 s ring-timeout and 10 s reconnect-timeout UI waits and live 409 busy UI (not exercised end-to-end in the browser); a backup restore drill (dumps are running and the first was verified); a 20-virtual-user load test; TURN/TLS on 443; trusted-proxy client-IP handling (rate limits behind nginx/Caddy share the proxy's address, so IP-keyed buckets are shared on the hosted stack); host-nginx deployment files committed as a repo template; the clean-VPS Caddy template deploy. Password reset, email, account lockout, and direct messages are not part of v1. See the [roadmap](docs/ROADMAP.md).

---

## Stack

| Layer | Choice | Notes |
| --- | --- | --- |
| Backend | Rust (stable ≥ 1.85, edition 2024), Axum 0.8, SQLx 0.8 | Modular monolith: domain crates + `server/api` composition root; runtime SQLx queries (`query`/`query_as`). |
| Database | PostgreSQL 17, SQLx 0.8 | Pooled async SQL; migrations in `migrations/` (embedded and applied at API startup, authored with `sqlx-cli`); UUIDv7 ids, `citext` usernames. |
| Auth | Argon2id, HS256 JWT (~15 min), rotating opaque refresh tokens | Invite-code registration (`VIMTO_REGISTRATION_CODE`); in-process rate limits behind a `RateLimiter` trait. Tauri stores the refresh token in the OS keychain; the hosted web build uses an `HttpOnly; Secure; SameSite=Lax` refresh cookie (`VIMTO_WEB_SESSION_COOKIES=true` + `VITE_WEB_COOKIE_SESSIONS=true`). |
| Real-time | WebSocket + in-process event bus (`tokio::broadcast`), presence, single-use tickets | Backend + desktop client implemented (Phases 3–5): `ready` snapshot, presence grace, event fan-out. Best-effort notifications; REST is the source of truth after reconnect. |
| Voice / video | Self-hosted LiveKit SFU (`livekit-server:v1.14.1`) with built-in TURN; `livekit-client` 2.26.3 in the desktop app | Backend + dev container + desktop voice and call UIs implemented (Phases 6–7): LiveKit JWTs minted directly with the API secret for voice rooms (`ch:<id>`) and call rooms (`call:<id>`, microphone or microphone+camera); verified webhooks (enabled by default in dev); in-memory participant and call state; `livekit-api` is used only for admin room deletion. The owner + friend live test on the hosted deployment (real devices) completed end-to-end. |
| Desktop client + web app | Tauri 2 + React + TypeScript + Vite (pnpm) | Windows PC first (`apps/desktop`): Cordial Press workspace, chat ledger, Friends plate, realtime presence, voice UI, call UI, OS-keychain session storage in Tauri; the same app builds as the hosted web app (cookie sessions, `credentials: 'include'`, no JS refresh token). `livekit-client` adds ~1 MB to the JS bundle (Vite chunk-size warning; no code-splitting yet). |
| Mobile client | Tauri 2 mobile target (Android System WebView) | Same React app; Android init + WebRTC spike deferred, Capacitor is the fallback shell. No Linux desktop client. |
| Edge / deploy | Docker Compose on a single Linux host; host nginx (live) or Caddy (clean-VPS template) | Dev stack (Postgres + LiveKit) via `infrastructure/docker-compose.yml`. **Live:** host nginx + Let's Encrypt, GHCR API image, `/srv/vimto` compose (`api`, `postgres`, `livekit`, `backup`) on `38.86.78.92`. Clean-VPS option in the repo: `docker-compose.prod.yml`, `api.Dockerfile`, `Caddyfile`, `livekit.yaml`, backup/restore scripts (validated locally; not deployed). |
| CI | GitHub Actions | `ci.yml` (Rust + frontend tests/builds) and `docker-publish.yml` (pushes `ghcr.io/samueldaone007/vimto-api:latest`). |

---

## Prerequisites

- **Rust** stable ≥ 1.85 (via [rustup](https://rustup.rs/))
- **Node.js 24** and **pnpm 12**
- **Docker** with Docker Compose v2 (runs the development Postgres + LiveKit containers)
- **SQLx CLI** (optional; only needed to author new migrations — the API applies them automatically at startup)

---

## Quickstart

Run all commands from the repository root.

### 1. Configure the environment

```powershell
Copy-Item .env.example .env
```

`.env` needs these required settings besides the database ones:

- `VIMTO_REGISTRATION_CODE` — the platform invite code required by `POST /v1/auth/register` (non-empty; compared trimmed + uppercased, so case does not matter).
- `VIMTO_JWT_SECRET` — HS256 signing key for access tokens, at least 32 bytes (generate a real one with `openssl rand -hex 32`).
- `LIVEKIT_URL`, `LIVEKIT_API_KEY`, `LIVEKIT_API_SECRET` — LiveKit settings, required since Phase 6. `.env.example` carries the **dev-only** values (`ws://127.0.0.1:7880`, `devkey`, `vimto_dev_livekit_secret_0123456789abcdef`) that match the dev LiveKit container, so local development works as-is. Production must use its own: `LIVEKIT_URL=wss://livekit.<domain>`, a fresh API key, and a secret of at least 32 characters.

For local development the clearly fake placeholders in `.env.example` work as-is. Optional: `VIMTO_ACCESS_TOKEN_TTL_SECS` (default 900, allowed 1–3600), `VIMTO_REFRESH_TOKEN_TTL_DAYS` (default 30, allowed 1–365), `VIMTO_WS_TICKET_TTL_SECS` (default 60, allowed 5–300), `VIMTO_PRESENCE_GRACE_SECS` (default 30, allowed 1–300), `VIMTO_VOICE_TOKEN_TTL_SECS` (default 600, allowed 30–3600; voice and call tokens), and `VIMTO_CALL_RING_TIMEOUT_SECS` (default 30, allowed 5–120); out-of-range values fail startup. `VIMTO_CORS_ORIGINS` falls back to the dev origins while `VIMTO_ENV=development`, but **must be set explicitly when `VIMTO_ENV=production`**. The development compose file and the API both read this file; `DATABASE_URL` must point at the `vimto` database and match `POSTGRES_PASSWORD`. Never commit `.env`.

### 2. Start the development stack (Postgres + LiveKit)

```powershell
docker compose --env-file .env -f infrastructure/docker-compose.yml up -d
```

This starts `postgres:17-alpine` on `127.0.0.1:5432` (database `vimto`, user `vimto`) and `livekit/livekit-server:v1.14.1` (container `vimto-dev-livekit`, config `infrastructure/livekit/livekit.dev.yaml`) on loopback ports `7880/tcp` (signaling), `7881/tcp` (ICE/TCP), and `50000–50100/udp` (media). See [`infrastructure/README.md`](infrastructure/README.md) for dev LiveKit details and the production templates.

### 3. Run the API

```powershell
cargo run -p vimto-api
```

The API listens on `VIMTO_HOST:VIMTO_PORT` (default `127.0.0.1:8080`), connects to Postgres, and applies its five embedded migrations automatically (creating `users`, `refresh_tokens`, `communities`, `community_members`, `channels`, `messages`, `channel_reads`, `friendships`, and `user_blocks` on first start; a migration failure aborts startup). It fails fast if `DATABASE_URL`, `VIMTO_REGISTRATION_CODE`, `VIMTO_JWT_SECRET`, `LIVEKIT_URL`, `LIVEKIT_API_KEY`, or `LIVEKIT_API_SECRET` is missing/invalid. Check it:

```powershell
curl http://127.0.0.1:8080/healthz
curl http://127.0.0.1:8080/readyz
```

- `/healthz` returns `200` as long as the process is alive (it does not touch the database).
- `/readyz` returns `200` when the database ping succeeds and `503` when it does not.

Endpoints available now (all under `/v1`, plus the WebSocket at `/v1/ws` and the internal LiveKit webhook):

- **Auth & users:** `POST /v1/auth/register`, `/login`, `/refresh`, `/logout`, `/ws-ticket`; `GET/PATCH /v1/users/me`; `GET /v1/users/{id}`; `GET /v1/users?query=` (user search).
- **Friends & blocks:** `GET /v1/friends`, `GET/POST /v1/friends/requests`, `POST /v1/friends/requests/{id}/accept|decline`, `DELETE /v1/friends/{user_id}`, `GET /v1/blocks`, `PUT/DELETE /v1/blocks/{user_id}`.
- **Communities & channels:** `POST/GET /v1/communities`, `GET/PATCH/DELETE /v1/communities/{id}`, `POST /v1/communities/join`, `POST /v1/communities/{id}/invite/rotate`, `GET /v1/communities/{id}/members`, `PATCH/DELETE /v1/communities/{id}/members/{user_id}`, `GET/POST /v1/communities/{id}/channels`, `PATCH/DELETE /v1/channels/{id}`.
- **Messages & read state:** `GET/POST /v1/channels/{id}/messages`, `PATCH/DELETE /v1/messages/{id}`, `POST /v1/channels/{id}/read`.
- **Voice:** `POST /v1/channels/{id}/voice/join`, `GET /v1/channels/{id}/voice/participants`.
- **1:1 calls:** `POST /v1/calls`, `POST /v1/calls/{id}/accept`, `POST /v1/calls/{id}/decline`, `POST /v1/calls/{id}/cancel`, `POST /v1/calls/{id}/end`.
- **Real-time:** `GET /v1/ws?ticket=<ticket>` (obtain a ticket from `POST /v1/auth/ws-ticket`). **Internal:** `POST /internal/livekit/webhook` (LiveKit-signed JWT, never a user token).

Request/response shapes, authorization rules, WebSocket events, and rate limits are documented in [docs/PROTOCOL.md](docs/PROTOCOL.md) (§4 auth, §5 REST, §6 WebSocket). The 1:1 call backend is live; the desktop call UI is still being built.

### 4. Run the frontend

```powershell
pnpm --dir apps/desktop install
pnpm --dir apps/desktop dev        # Vite dev server on http://localhost:1420
# or, in the Tauri desktop shell:
pnpm --dir apps/desktop tauri dev
```

The frontend calls `VITE_API_URL` (default `http://127.0.0.1:8080`). Use **Create account** with the registration code from your `.env` (the placeholder `CHANGE_ME_DEV_CODE` by default), or **Sign in** if you already registered. In the Tauri shell on Windows the refresh token is stored in the OS keychain (session survives restarts); the plain browser dev server keeps it in memory only, so reloading the page signs you out.

In the app you can create a community (which comes with default `general` text and `lounge` voice channels) or join one with its invite code, open **Community settings** (General / Invites / Members / Channels), create/edit/delete channels, chat in text channels (send, edit, delete, load older messages, unread markers, typing indicator), open the **Friends** plate (Friends / Requests / Blocked, search for users, send/accept/decline requests, block/unblock), open a voice channel and click **Join voice** (microphone is requested only after that click) to talk with **Mute**, **Deafen**, and **Leave voice**, start a 1:1 call with **Call** or **Video call** on an accepted friend (incoming calls ring with Accept / Decline; the overlay has Mute, Camera, End call, a timer, and a self-view PiP), edit your profile from the avatar menu, and sign out. Presence, voice state, call signaling, and connection status update live over the WebSocket.

**Local voice and call note:** the desktop voice UI is live (`apps/desktop/src/features/voice/*`, using `livekit-client`), so you can join a voice channel straight from the app; real audio needs a microphone and speakers (the owner + friend live test on the hosted deployment with real devices completed end-to-end; the repo's automated voice/call E2E checks still use headless Edge + fake media against the dev API and dev LiveKit). The dev LiveKit service ships with the webhook **enabled by default** (`webhook.api_key: devkey`, `urls: ["http://host.docker.internal:8080/internal/livekit/webhook"]` in `infrastructure/livekit/livekit.dev.yaml`), so the server-side participant list and `voice.state.updated` populate as people join; the `livekit` service sets `extra_hosts: ["host.docker.internal:host-gateway"]` so this also resolves on Linux Docker Engine. To disable delivery, remove/comment the `webhook:` block and recreate the `livekit` service (see [`infrastructure/README.md`](infrastructure/README.md)). The desktop call UI is live too: open **Friends** and use **Call** or **Video call** on an accepted friend (microphone/camera are requested only after you start or accept). Starting or accepting a call leaves an active voice channel first — voice Join/Switch stays disabled with "Finish your call first." while a call is active. Call rooms (`call:<call_id>`) are managed by the call endpoints themselves (`POST /v1/calls`, accept/decline/cancel/end). For local dev a real microphone/camera and speakers are needed; the owner + friend live test on the hosted deployment (real devices) completed end-to-end, while the automated voice/call E2E checks ran in headless Edge with fake media flags against the dev API and dev LiveKit.

**Hosted web build (cookie sessions):** the live web app at https://vimto.duckdns.org is a static build of the same `apps/desktop` app:

```powershell
$env:VITE_API_URL='https://api.vimto.duckdns.org'
$env:VITE_WEB_COOKIE_SESSIONS='true'
pnpm --dir apps/desktop build
```

In that mode the browser never holds a refresh token in JavaScript: it is kept in the server's `HttpOnly` cookie (`POST /v1/auth/refresh` and `/logout` send `{}`, every fetch uses `credentials: 'include'`, and the API must run with `VIMTO_WEB_SESSION_COOKIES=true` and the web origin in `VIMTO_CORS_ORIGINS`). The flag is ignored inside Tauri, which always keeps the OS keyring + body-token flow. With the flag off, plain browser dev is unchanged (memory-only preview session).

### 5. Run the tests (optional)

With Postgres still running (the `.env` values are read automatically):

```powershell
cargo test --workspace
```

The database-backed integration tests (auth, communities, friends, messages, voice, WebSocket flows, web session cookies) apply the embedded migrations themselves and isolate data with unique names, so they can run against the dev database without cleanup. WebSocket tests use a `tokio-tungstenite` client against the in-process router; voice tests sign webhook JWTs with the test secret and mock LiveKit room deletion through the `MediaAdmin` trait, so they need no running LiveKit server. Current total: **212 tests** (the `web_sessions` suite covers cookie attributes, `{}` refresh/logout, `Origin` checks on cookie paths, body-token precedence, and reuse/clearing behavior).

### 6. Stop the stack

```powershell
docker compose --env-file .env -f infrastructure/docker-compose.yml down
```

For environment variables, migrations, testing, and conventions, see [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

---

## Repository layout

```text
Vimto/
├── apps/
│   └── desktop/              # Tauri 2 + React + TypeScript client (Windows; Android target deferred)
│       ├── src/              # React application (features: auth, communities, chat, realtime, friends, voice, calls, shell; session-mode.ts for hosted web cookie sessions)
│       └── src-tauri/        # Tauri Rust shell (excluded from the root Cargo workspace)
├── crates/
│   ├── common/               # Wire DTOs (users, auth, communities, messages, friends, voice, calls) + authoritative WS protocol types
│   ├── auth/                 # Implemented: accounts, Argon2id, access JWT, refresh-token families, profiles, social (friends/blocks/search, call-eligibility helpers)
│   ├── communities/          # Implemented: communities, members, roles, channels, invite codes
│   ├── messaging/            # Implemented: messages, read state, tombstones, typing coalescing
│   ├── presence/             # Implemented: in-process TicketStore, PresenceStore, EventBus
│   └── voice/                # Implemented (Phases 6–7): LiveKit token minting (voice + call rooms), in-memory voice state and CallRegistry, webhook verification, MediaAdmin room delete
├── server/
│   └── api/                  # Axum 0.8 composition root — package `vimto-api` (routes incl. WS gateway, voice, calls, social; cookies.rs for hosted web sessions; realtime/typing glue; config; error envelope; rate limiter; tests incl. web_sessions.rs)
├── infrastructure/
│   ├── docker-compose.yml        # Dev stack: Postgres 17 + LiveKit v1.14.1
│   ├── docker-compose.prod.yml   # Clean-VPS production template (api, postgres, livekit, caddy, backup) — NOT what the current host uses
│   ├── docker/api.Dockerfile     # Production API image template (docker build --check only; hosted uses the GHCR image)
│   ├── caddy/Caddyfile           # Clean-VPS Caddy template (api.<domain>, livekit.<domain>; hosted uses host nginx)
│   ├── livekit/livekit.dev.yaml  # Dev LiveKit config (committed dev-only credentials; webhook enabled by default)
│   └── livekit/livekit.yaml      # Production LiveKit template (placeholders; TURN/UDP 3478; TURN/TLS 443 disabled)
├── scripts/
│   ├── backup-postgres.sh        # Backup script used by the prod backup service (not run yet)
│   └── restore-postgres.sh       # Restore script (not run yet)
├── migrations/               # SQLx migrations — embedded and applied at API startup (5: auth, token index, communities, messages, friendships)
├── docs/
│   ├── ARCHITECTURE.md       # System design, data model, media, deployment, risks
│   ├── PROTOCOL.md           # REST + WebSocket contracts (Phases 0–7 final + §4.7 web session cookies), errors, rate limits
│   ├── DEVELOPMENT.md        # Setup, env vars, migrations, testing, conventions
│   ├── ROADMAP.md            # Phase plan, acceptance criteria, backlog, hosted-deployment status
│   ├── adr/                  # Architecture Decision Records (0001–0008)
│   ├── reports/              # Phase reports + hosted-deployment addendum (phase-1 … phase-8; phase-3-4 combined)
│   └── design/               # Brand, UX spec, design tokens, components, wireframes
├── .github/
│   └── workflows/
│       ├── ci.yml            # Rust and frontend CI jobs
│       └── docker-publish.yml # Builds/pushes ghcr.io/samueldaone007/vimto-api:latest
├── .env.example              # Environment template (dev placeholders; includes commented VIMTO_WEB_SESSION_COOKIES)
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
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | System context, modular monolith boundaries, data model, auth, real-time, media, client and deployment strategy (incl. the live hosted topology), risks. |
| [docs/PROTOCOL.md](docs/PROTOCOL.md) | REST and WebSocket contracts (Phases 0–7 implemented), error envelope, rate limits, event/command catalogue, LiveKit webhook, web session cookies (§4.7), versioning. |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | Local setup, environment variables, commands, migrations, testing, code conventions. |
| [docs/ROADMAP.md](docs/ROADMAP.md) | Phases 0–8 with current status, acceptance criteria, next-phase backlog, out-of-scope list. |
| [docs/adr/README.md](docs/adr/README.md) | Index of Architecture Decision Records. |
| [docs/reports/phase-1.md](docs/reports/phase-1.md) | Phase 1 report (auth & users). |
| [docs/reports/phase-2.md](docs/reports/phase-2.md) | Phase 2 report (communities & channels). |
| [docs/reports/phase-3-4.md](docs/reports/phase-3-4.md) | Phases 3–4 report (real-time core + messaging). |
| [docs/reports/phase-5.md](docs/reports/phase-5.md) | Phase 5 report (friends, requests, blocks, user search). |
| [docs/reports/phase-6.md](docs/reports/phase-6.md) | Phase 6 report (voice channels: backend, dev LiveKit, desktop voice UI, production templates). |
| [docs/reports/phase-7.md](docs/reports/phase-7.md) | Phase 7 report (1:1 calls: backend + desktop call UI). |
| [docs/reports/phase-8.md](docs/reports/phase-8.md) | Phase 8 report (production templates, deployment readiness, go-live checklist, unverified list). |
| [docs/reports/hosted-deployment.md](docs/reports/hosted-deployment.md) | Hosted deployment & web session persistence report (live endpoints, HttpOnly cookie design, hosted verification, follow-ups) — addendum to Phase 8. |
| [infrastructure/README.md](infrastructure/README.md) | Dev stack (Postgres + LiveKit), live hosted-deployment note, clean-VPS production templates, ports/TURN, deploy checklist and known limitations. |
| [docs/design/BRAND.md](docs/design/BRAND.md) | Brand ("Cordial Press") and visual direction (owned by the design track). |
| [docs/design/UX_SPEC.md](docs/design/UX_SPEC.md) | UX specification (owned by the design track). |
| [docs/design/DESIGN_TOKENS.md](docs/design/DESIGN_TOKENS.md) | Design tokens. |
| [docs/design/COMPONENTS.md](docs/design/COMPONENTS.md) | Component inventory. |
| [docs/design/WIREFRAMES.md](docs/design/WIREFRAMES.md) | Wireframes. |

---

## Hosted deployment (live)

Vimto v1 is deployed on `38.86.78.92`:

| Service | URL | Notes |
| --- | --- | --- |
| Web app | https://vimto.duckdns.org | Static build of `apps/desktop` with `VITE_WEB_COOKIE_SESSIONS=true`; sessions live in the server's `HttpOnly` refresh cookie. |
| API | https://api.vimto.duckdns.org | `vimto-api` container from `ghcr.io/samueldaone007/vimto-api:latest` (built by GitHub Actions); `/healthz`, `/readyz`, REST `/v1/*`, `/v1/ws`. |
| LiveKit | wss://livekit.vimto.duckdns.org | LiveKit SFU container; media/TURN ports `7881/tcp`, `3479/udp` (built-in TURN — `3478/udp` is used by the co-hosted NetBird), `50000–50100/udp`. |
| Source | https://github.com/samueldaone007/vimto | Public repository (MIT). |

The host (Ubuntu 24.04) uses **host nginx + Let's Encrypt** (no Caddy container) and runs `api`, `postgres`, `livekit`, and a daily `backup` sidecar (`/srv/vimto/infrastructure/backups/`) from `/srv/vimto`. Those host-nginx deployment files exist only on the server today (not yet committed as a repo template); the Caddy-based templates under `infrastructure/` remain the documented clean-VPS path. Registration on the hosted instance is invite-only via its configured registration code.

Verified on the hosted site: API `/healthz` + `/readyz`, WSS `/v1/ws`, web + LiveKit reachability, the cookie flow (API tests + curl over HTTPS), a headless-Edge clean-profile reload E2E of cookie sessions (register → reload stays signed in → second tab → synthetic 401 refresh/retry → logout → WS `ready`; `document.cookie` empty), and the owner + friend live test on the hosted deployment with real devices. Still open on the hosted stack: a backup restore drill, a 20-virtual-user load test, trusted-proxy client-IP handling (per-IP rate-limit buckets are shared behind nginx), and committing the host-nginx files as a repo template. See [docs/ARCHITECTURE.md §9](docs/ARCHITECTURE.md#9-deployment-topology-dev-stack-live-hosted-deployment-on-38867892-clean-vps-caddy-templates-for-phase-8), [docs/reports/hosted-deployment.md](docs/reports/hosted-deployment.md), and [infrastructure/README.md](infrastructure/README.md).

---

## License

MIT. See the workspace `Cargo.toml` for the license declaration.
