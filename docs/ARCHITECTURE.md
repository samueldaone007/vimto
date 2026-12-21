# Vimto — Architecture

> **Scope of this document.** Final v1 status: **Phases 0–7 are complete — backend + desktop UI for every phase; the full v1 feature set is present — and the first real hosted deployment is live on `38.86.78.92`.** Public URLs: web app `https://vimto.duckdns.org` (static web build served by host nginx + Let's Encrypt), API `https://api.vimto.duckdns.org` (→ `127.0.0.1:8080`), LiveKit `wss://livekit.vimto.duckdns.org` (→ `127.0.0.1:7880`). Hosted web sessions persist through an `HttpOnly` refresh cookie when the API runs with `VIMTO_WEB_SESSION_COOKIES=true` (Tauri keeps the OS keyring + body-token flow). The API image is built in GitHub Actions and pulled from GHCR; the host-side compose lives at `/srv/vimto` (services `api`, `postgres`, `livekit`, `backup` — host nginx, not the repo's Caddy container). The repo's Phase 8 templates remain the clean-VPS Caddy-based option. Verified end-to-end since go-live: a headless-Edge clean-profile **reload E2E of the hosted cookie sessions** (reload stays signed in via a silent 200 refresh, second tab signed in, synthetic 401 → refresh + retry, logout clears and reload stays signed out, WS ticket + `wss` → `ready`, `document.cookie` empty, 0 console errors) and the **owner + friend live test on the hosted deployment (real devices)**, which exercised real media over the hosted LiveKit. Still unverified / follow-up: Android build and the Tauri Android WebRTC/permissions spike, macOS client (not part of v1), physical Android touch, live 30 s ring-timeout / 10 s reconnect-timeout UI waits, live 409 busy UI, TURN/TLS on 443, trusted-proxy client-IP handling (per-IP rate-limit buckets are shared behind nginx/Caddy), a backup restore drill, a 20-virtual-user load test, host-nginx deployment files as a repo template, and the clean-VPS Caddy template deploy. See [reports/hosted-deployment.md](reports/hosted-deployment.md). Implemented today: health probes; auth and users; communities, channels, members/roles, invite codes; the WebSocket gateway with single-use tickets, `ready` snapshot (including `voice_states`), presence with a grace window, event fan-out, and 1:1 call signaling (`call.ring|accepted|declined|ended`); messages with cursor pagination, edit/tombstone delete, read state, typing; friends, friend requests, blocks, and user search; LiveKit token minting for voice channels (`POST /v1/channels/{id}/voice/join`), participant list, and a signature-verified LiveKit webhook feeding the in-memory voice map; 1:1 call state in memory (`POST /v1/calls`, accept/decline/cancel/end, busy checks, configurable ring timeout, microphone-only or microphone+camera call-room tokens, best-effort room cleanup); five SQLx migrations (Phases 6–7 added none); the Cordial Press desktop app (workspace, chat ledger, Friends plate, profile, the voice UI: Join voice / Switch here, Mute, Deafen, Leave voice, ON AIR pane + sidebar strip, compact mini-bar, live roster; and the call UI: Call / Video call on accepted friends, incoming Accept/Decline ring, outgoing "Calling…" with Cancel, active voice/video overlay with self-view PiP, timer, Mute/Camera toggles, End call, reconnecting/ended/error states — all on `livekit-client` 2.26.3); a dev stack with Postgres + LiveKit (webhook enabled by default); hosted web sessions via an `HttpOnly` refresh cookie (`VIMTO_WEB_SESSION_COOKIES` + `VITE_WEB_COOKIE_SESSIONS`, cookie-token `Origin` checks, clearing cookie on `401`/logout); a **live hosted deployment** on `38.86.78.92` (host nginx + Let's Encrypt, GHCR API image built by GitHub Actions, host-side compose `api`/`postgres`/`livekit`/`backup`, LiveKit TURN on `3479/udp`); clean-VPS Caddy-based templates under `infrastructure/` and `scripts/` (validated locally; not deployed); and CI. Automated voice/call E2E checks used headless Edge + fake media against the real API and dev LiveKit, not physical devices. Everything labelled **Planned** below is the agreed design for later phases — see [ROADMAP.md](ROADMAP.md) for the phase schedule and [PROTOCOL.md](PROTOCOL.md) for wire-level detail.

## 1. Goals and constraints

Vimto is a private communication platform for a friend group — text channels, direct messages, presence, voice channels, and 1:1 calls/video. There is no public sign-up and no discovery.

| Goal | Implication |
| --- | --- |
| Initial release serves 5–10 users | Optimize for simplicity and operability, not sharding or clustering. |
| Growth must not force a rewrite | Clean crate boundaries, trait-abstracted in-process state, stable HTTP/WS protocol, cursor pagination, UUIDv7 ids. |
| Private by default | Invite-code registration, hidden non-member resources, no public exposure of Postgres, tokens never in URLs. |
| Small operational surface | One VPS, Docker Compose, one API process, one database; no Redis, no microservices, no background workers until measured need. |

## 2. System context

```mermaid
flowchart LR
    subgraph clients["Clients (Tauri 2 + React + TypeScript)"]
        win["Windows PC<br/>apps/desktop"]
        android["Android<br/>Tauri 2 mobile target<br/>(deferred)"]
    end

    subgraph vps["Single Linux VPS — Docker Compose (Phase 8)"]
        caddy["Caddy<br/>HTTPS / WSS reverse proxy<br/>livekit.[domain]"]
        api["vimto-api<br/>Axum 0.8 composition root<br/>in-process EventBus, presence, tickets"]
        db[("PostgreSQL 17<br/>private Docker network<br/>persistent volume")]
        livekit["LiveKit SFU<br/>+ built-in TURN"]
    end

    offsite["Offsite backup storage"]

    win -- "HTTPS / WSS" --> caddy
    android -- "HTTPS / WSS" --> caddy
    caddy -- "HTTP / WS" --> api
    caddy -- "WSS signaling (7880/tcp)" --> livekit
    api -- "SQLx pool" --> db
    livekit -- "JWT-signed webhooks<br/>POST /internal/livekit/webhook" --> api
    api -. "short-lived LiveKit join tokens" .-> clients
    win -. "WebRTC media + TURN<br/>7881/tcp, 3478/udp, 50000-50100/udp (direct)" .-> livekit
    android -. "WebRTC media + TURN (direct)" .-> livekit
    db -. "daily pg_dump" .-> offsite
```

| Component | Responsibility | Status |
| --- | --- | --- |
| `vimto-api` | Single Rust/Axum process: REST API, WebSocket gateway, auth, permission checks, LiveKit token minting, LiveKit webhook receiver, in-memory call registry; optional `HttpOnly` refresh-cookie web sessions (`cookies.rs`). | Backend through Phase 7 + cookie web sessions: health probes, auth/users, communities/channels, WS gateway + tickets + presence + event fan-out + call signaling, messages/read state/typing, friends/blocks/search, voice join/participants + LiveKit webhook, calls (start/accept/decline/cancel/end, ring timeout). Hosted as the GHCR image `ghcr.io/samueldaone007/vimto-api:latest`. |
| PostgreSQL 17 | Single relational datastore for all persistent state. | Dev compose; migrations `…0001`–`…0005`: `users`, `refresh_tokens`, `communities`, `community_members`, `channels`, `messages`, `channel_reads`, `friendships`, `user_blocks`. Voice and call state are in memory (no Phase 6/7 migration). |
| LiveKit | Self-hosted SFU for voice, video, and future screen share; source of truth for live voice participants; built-in TURN. | Dev service in `docker-compose.yml` (Phase 6); call rooms `call:<call_id>` minted by the API (Phase 7). **Hosted container on `38.86.78.92`** (behind nginx at `livekit.vimto.duckdns.org`; media `7881/tcp`, `3479/udp`, `50000–50100/udp`; webhook → internal `http://api:8080/internal/livekit/webhook`). Production template for clean VPS exists (not deployed). |
| Caddy | TLS termination and reverse proxy for HTTPS/WSS (`api` and `livekit.<domain>`). Media ports bypass Caddy. | Production template `infrastructure/caddy/Caddyfile` validated locally; **not used on the current host** — the hosted deployment uses host nginx + Let's Encrypt instead (see §9) |
| Desktop/mobile client | Tauri 2 + React + TypeScript in `apps/desktop`. Talks only HTTP/WS to the API and WebRTC to LiveKit. | Desktop UI complete through Phase 7 (full v1 feature set): auth, Cordial Press workspace, chat ledger, Friends plate (requests/blocks/search + Call / Video call), presence + reconnect, profile dialog, **voice UI** (explicit Join voice / Switch here, Mute, Deafen, Leave voice, ON AIR pane + sidebar strip, compact mini-bar, live roster), and **call UI** (incoming Accept/Decline ring, outgoing "Calling…" with Cancel, active voice/video overlay with remote video, camera-off placeholder, self-view PiP, timer, Mute/Camera toggles, End call, reconnecting/ended/error states, voice-channel exclusivity). The same React app is also built as the hosted web app (`https://vimto.duckdns.org`) with `VITE_WEB_COOKIE_SESSIONS=true`: sessions live in the server's `HttpOnly` refresh cookie (no JS-accessible refresh token; `credentials: 'include'`; `{}` refresh/logout), while Tauri always keeps the OS keyring + body-token flow. Real media on the hosted deployment was exercised by the owner + friend live test (real devices/networks), which completed end-to-end; physical Android/Tauri devices remain unverified. Android deferred. |

## 3. Modular monolith and crate boundaries

Vimto is a **modular monolith**: one deployable API process, internally divided into domain crates with enforced dependency direction. See [ADR-0001](adr/0001-modular-monolith.md).

```mermaid
flowchart BT
    direction BT
    common["crates/common<br/>IDs · WS protocol types · protocol version"]

    auth["crates/auth<br/>users · credentials · refresh-token families"]
    communities["crates/communities<br/>communities · members · roles · channels · invites"]
    messaging["crates/messaging<br/>messages · read state · tombstones"]
    presence["crates/presence<br/>presence model & store"]
    voice["crates/voice<br/>LiveKit tokens · voice/call rules"]

    api["server/api (vimto-api)<br/>composition root: routers · middleware · auth extractors<br/>WS gateway · cross-domain orchestration"]

    auth --> common
    communities --> common
    messaging --> common
    presence --> common
    voice --> common

    api --> auth
    api --> communities
    api --> messaging
    api --> presence
    api --> voice
    api --> common
```

**Rules**

1. Dependency direction is `crates/common ← domain crates ← server/api`. `crates/common` depends on no other workspace crate.
2. Domain crates **never depend on each other directly**. Cross-domain checks (for example, authorizing a voice join requires membership from `communities`, friendship/block state from `auth`, and token minting from `voice`) are orchestrated in `server/api`.
3. Domain crates contain **no Axum or HTTP code** — no routers, extractors, status codes, or HTTP DTOs. They expose services, SQLx queries, domain errors, and domain DTOs.
4. `server/api` is the only crate that knows about HTTP, WebSockets, middleware, CORS, and the wire protocol; it maps domain errors to the JSON error envelope.
5. Domain crates own their tables and queries; no cross-domain SQL joins that bypass another domain's service boundary. (Read models needed by `server/api` orchestration are assembled there from domain calls.)

| Crate | Responsibility | Phase / status |
| --- | --- | --- |
| `crates/common` | Wire DTOs (users, auth, communities/channels, messages, read state, friends/blocks, voice, calls in `call.rs`), WebSocket envelope, event/command types, protocol version (`PROTOCOL_VERSION = 1`). Authoritative protocol types live in `protocol.rs`. | 0–7, implemented |
| `crates/auth` | Users/profile validation, Argon2id, HS256 access tokens, refresh-token rotation, plus social domain (`social.rs`): friendships, friend requests, blocks, user search, and call-eligibility helpers (`are_friends`, `is_blocked_between`). | 1, 5, and 7, implemented |
| `crates/communities` | Communities, membership and roles, invite codes, channels, role/permission rules within a community. | 2, implemented |
| `crates/messaging` | Messages, edit and tombstone delete, cursor pagination, channel read state, typing validation and coalescing helpers. | 4, implemented |
| `crates/presence` | In-process `TicketStore`, `PresenceStore`, `EventBus` trait implementations, presence grace handling, bus capacity and lag behavior. | 3, implemented |
| `crates/voice` | Token minting (manual HS256 LiveKit JWTs for voice and call rooms), room naming (`ch:<id>`, `call:<id>`), in-memory `VoiceStateStore` fed by webhooks, LiveKit webhook parsing/verification, in-memory `CallRegistry` (`calls.rs`: ringing/accepted states, busy lookup, terminal removal), `MediaAdmin` trait for best-effort room deletion (`livekit-api` `RoomClient`, mocked in tests). | 6 and 7, implemented |
| `server/api` | Composition root: Axum routers under `/v1`, auth/community extractors, CORS, error mapping, rate limiting, WS gateway and tickets (`routes/ws.rs`, `realtime.rs`), event fan-out, voice routes + LiveKit webhook (`routes/voice.rs`), call routes + ring timers (`routes/calls.rs`), orchestration across domain services. | 0–7, implemented |

`apps/desktop/src-tauri` is the Tauri shell and is intentionally **excluded** from the root Cargo workspace. `apps/desktop` contains no backend internals; its only contract with the server is the HTTP/WS protocol in [PROTOCOL.md](PROTOCOL.md).

## 4. Data model (Phases 1, 2, 4, and 5 tables implemented; Phases 6–7 added no tables)

PostgreSQL 17 with SQLx 0.8 using **runtime queries** (`query` / `query_as` with bound parameters — compile-time-checked `query!` macros and `cargo sqlx prepare` are not used yet and remain an option for later). Migrations live in the root `migrations/` directory and are embedded in the API binary via `sqlx::migrate!("../../migrations")`, applied automatically at startup (a migration failure exits nonzero). Five migrations exist: `20261221000001_create_auth_tables.sql` (`users`, `refresh_tokens`), `20261221000002_refresh_tokens_expires_at_idx.sql` (index on `refresh_tokens(expires_at)`), `20261221000003_create_communities_tables.sql` (`communities`, `community_members`, `channels`), `20261221000004_create_messages_tables.sql` (`messages`, `channel_reads`), and `20261221000005_create_friendship_tables.sql` (`friendships`, `user_blocks`). Phases 6 and 7 added no migration — voice participant state and active 1:1 calls are in memory. `sqlx-cli` is used to author migrations. All primary entities and messages use **UUIDv7**; UUIDv4 is acceptable for opaque tokens. All timestamps are UTC (`timestamptz`).

| Table | Status | Key columns | Constraints / notes |
| --- | --- | --- | --- |
| `users` | Implemented (Phase 1) | `id`, `username` (citext), `display_name`, `password_hash`, `avatar_url?`, `bio?`, `created_at`, `updated_at` | `username` unique, case-insensitive, stored lowercase (3–32 chars `[a-z0-9_.]`). `display_name` 1–64 chars; `bio` ≤ 280; `avatar_url` ≤ 512, absolute `http(s)` URL. `password_hash` is Argon2id. |
| `refresh_tokens` | Implemented (Phase 1) | `id`, `user_id`, `family_id`, `token_hash` (`bytea UNIQUE`), `expires_at`, `revoked_at?`, `replaced_by?`, `created_at`, `last_used_at?`, `user_agent?` | `user_id` FK → `users(id)` `ON DELETE CASCADE`; `replaced_by` FK → `refresh_tokens(id)` (the replacement row is inserted first). Indexes on `user_id`, `family_id`, and `expires_at` (`refresh_tokens_expires_at_idx`, migration `…0002`). Stores only SHA-256 of the opaque refresh token. Rotation copies `user_agent` from the presented row to the replacement. Reuse of a rotated/revoked token revokes the whole `family_id` and logs a `warn!` with `user_id`/`family_id` only. Expired/revoked row pruning is deferred (no background workers in Phase 1); the `expires_at` index is in place for that future job. |
| `friendships` | Implemented (Phase 5) | `id` (UUID, PK — the identifier used by `POST /v1/friends/requests/{id}/accept\|decline`), `user_a`, `user_b` (canonical, `user_a < user_b`), `requested_by`, `status` (`pending` \| `accepted` \| `declined`), `created_at`, `updated_at` | `UNIQUE (user_a, user_b)` prevents duplicate and reverse-duplicate rows. `requested_by` records direction; only the recipient (not `requested_by`) may accept or decline while `pending`. A declined row is re-opened in place (same `id`/`created_at`). Pair mutations are serialized with `pg_advisory_xact_lock` on the canonical pair. |
| `user_blocks` | Implemented (Phase 5) | `blocker_id`, `blocked_id`, `created_at` | Primary key `(blocker_id, blocked_id)`; self-blocks rejected. Blocking inserts the block and atomically deletes any `friendships` row between the pair (pending/accepted/declined); unblocking restores nothing. Used by friend-request/search rules and call authorization (blocks either way → `403 "You can only call friends"`). |
| `communities` | Implemented (Phase 2) | `id`, `name`, `description?`, `icon_url?`, `owner_id`, `invite_code` (text, unique), `created_at`, `updated_at` | `name` 1–64 after trim; `description` ≤ 512; `icon_url` ≤ 512 absolute `http(s)` URL. `owner_id` FK → `users(id)` `ON DELETE CASCADE`. `invite_code` is 8 chars from `ABCDEFGHJKMNPQRSTUVWXYZ23456789` (no `I`/`L`/`O`/`0`/`1`), returned only to owner/admin, rotatable (old code immediately invalid). Deleting a community is owner-only. |
| `community_members` | Implemented (Phase 2) | `community_id`, `user_id`, `role` (`owner` \| `admin` \| `member`), `joined_at` | `PRIMARY KEY (community_id, user_id)`. Partial unique index enforces at most one `owner` per community (ownership transfer swaps roles atomically). |
| `channels` | Implemented (Phase 2) | `id`, `community_id`, `name` (citext), `topic?`, `kind` (`text` \| `voice`), `position`, `created_at` | `name` trimmed + lowercased, 1–32 chars `[a-z0-9_-]`; `topic` ≤ 256; `position` 0–1000. `UNIQUE (community_id, name)` (case-insensitive via `citext`). New communities get default channels `general` (text, 0) and `lounge` (voice, 0). |
| `messages` | Implemented (Phase 4) | `id` (UUIDv7), `channel_id`, `author_id`, `content`, `created_at`, `edited_at?`, `deleted_at?` | `channel_id` FK → `channels(id)` `ON DELETE CASCADE`; `author_id` FK → `users(id)` `ON DELETE CASCADE`. `content` non-empty after trim, ≤ 4000 Unicode chars, stored raw. Soft delete = tombstone: `deleted_at` set, DB content replaced with `''` and served as `null`; clients render "message deleted". Index `(channel_id, id DESC)` for history and cursor pagination. |
| `channel_reads` | Implemented (Phase 4) | `user_id`, `channel_id`, `last_read_message_id`, `updated_at` | `PRIMARY KEY (user_id, channel_id)`; `last_read_message_id` FK → `messages(id)` `ON DELETE CASCADE`. Forward-only upsert by UUID order. |

**Deferred (not in v1 schema):** attachments, `community_invites` (multi-use/expiring invites), reactions.

**Not persisted:** voice participant state. LiveKit is the source of truth for who is in a voice room; the API keeps an in-memory `VoiceStateStore` (in `crates/voice`) updated by verified LiveKit webhooks. An API restart empties the map — it repopulates only as new `participant_joined`/`participant_left`/`room_finished` webhooks arrive.

## 5. Authentication and sessions (Phase 1 — implemented)

Registration is **invite-code only**. New accounts must present the platform registration code, configured server-side via the required environment variable `VIMTO_REGISTRATION_CODE`. The server trims and uppercases both the submitted and configured values and compares them in constant time. Community invite codes (`communities.invite_code`) are a separate mechanism for joining a specific community. Wire-level detail is in [PROTOCOL.md §4](PROTOCOL.md#4-authentication-and-users-implemented-phases-1-and-3).

| Mechanism | Design (as implemented) |
| --- | --- |
| Password storage | Argon2id with default parameters (`argon2` 0.5), computed on `spawn_blocking`. Unknown usernames still run a dummy Argon2id verification to avoid timing leaks. Passwords are 8–128 chars, not trimmed. |
| Access token | HS256 JWT signed with `VIMTO_JWT_SECRET` (required, ≥ 32 bytes), `jsonwebtoken` 9.3. TTL `VIMTO_ACCESS_TOKEN_TTL_SECS` (default 900 s ≈ 15 min; config validation enforces 1–3600). Claims: `sub`, `iat`, `exp`, `iss="vimto"`, `jti`, `typ="access"`; leeway 0. Sent as `Authorization: Bearer <token>`; held in client memory. |
| Refresh token | Opaque 32 random bytes, base64url without padding. Only the SHA-256 hash is stored (`token_hash bytea UNIQUE`). TTL `VIMTO_REFRESH_TOKEN_TTL_DAYS` (default 30 days; config validation enforces 1–365). Rotated on every refresh: the replacement row is inserted first in the same `family_id` (inheriting `user_agent` from the presented row), then the old row is marked revoked with `replaced_by` + `last_used_at`. Reuse of an already-rotated or revoked token revokes the entire `family_id` and logs a `warn!` with `user_id`/`family_id` only. |
| Registration | `POST /v1/auth/register` returns `201 { "user": PublicUser }` and **no tokens**. The desktop client then signs in automatically via login; if that fails it falls back to the Sign in form with the username prefilled and a banner. |
| Login / refresh responses | Both return `{ access_token, refresh_token, token_type: "Bearer", expires_in, user }`. Login failure is always `401 UNAUTHORIZED` "Invalid username or password". Over-long login inputs (username > 32 bytes, password > 128 chars) get the same generic 401 before any DB/Argon2 work. |
| Client storage | Tauri keeps the refresh token in the OS keychain through `keyring` commands (service `com.vimto.desktop`, account `vimto-refresh-token`); the plain browser-dev fallback keeps it in memory only. The **hosted web build** (served over HTTPS) instead lets the server hold the refresh token in an `HttpOnly; Secure; SameSite=Lax` cookie (`vimto_refresh`, `Path=/v1/auth`, `Max-Age` = refresh TTL) so it is never readable by JavaScript. **Never** `localStorage`. |
| Web session cookies | Optional via `VIMTO_WEB_SESSION_COOKIES` (bool, default `false`; hosted uses `true`). Login sets the cookie (JSON body unchanged); refresh/logout accept `{}` — a non-empty body token always wins (native path, no `Origin` needed), otherwise the cookie is used and an allowlisted `Origin` header is required (absent/foreign → `401`, no state change). Refresh rotates and re-sets the cookie; any refresh `401` and every successful logout clear it (`Max-Age=0`). CORS enables credentials for the explicit origin allowlist (never wildcard). Frontend build flag `VITE_WEB_COOKIE_SESSIONS=true` switches fetches to `credentials: 'include'`, restores with `refresh {}`, refreshes single-flight on `401`, and is ignored inside Tauri. CSRF posture: cookie scoped to `/v1/auth` + `SameSite=Lax` + `Origin` allowlist check; access tokens stay in memory and never travel in cookies. |
| Logout | `POST /v1/auth/logout` (Bearer) with `{refresh_token}` (or `{}` in cookie mode) → `204` empty body, idempotent. Revokes the presented token only if it belongs to the caller; the user's other login sessions (different families) stay active, and logging out with an already-rotated token is a no-op that leaves the current token active. Already-issued access tokens remain valid until expiry (≤ access-token TTL). `401` only for a missing/invalid access token (a cookie-only logout with a missing/foreign `Origin` is rejected with `401` and no state change). With cookies enabled every `204` clears the cookie. |
| Rate limiting | In-process sliding-window log limiter behind the `RateLimiter` trait (`check` / `consume` / `record`), keyed by TCP peer IP (via `ConnectInfo<SocketAddr>`; `X-Forwarded-For` is not trusted), the normalized username for login, and the user id for per-user buckets. Register (5/hour/IP), refresh (60/5 min/IP), community join (`join:ip` 10/5 min/IP), WS ticket (`ws_ticket:user` 30/5 min/user), and message send (`message_send:user` 60/min/user) consume a slot on every request; **login checks 10/5 min/IP + 5/5 min/username before authentication and records a slot only on invalid credentials** — successful logins don't consume slots, but an exhausted bucket still blocks even correct credentials. `Retry-After` is the time until the window frees up (for login, until the oldest recorded failure leaves it), exposed via CORS. Extended through Phase 7 with friend requests, user search, voice join, and call creation buckets. |

Implemented in Phase 3: `POST /v1/auth/ws-ticket` (see §6). Not implemented in v1: password reset, email, account lockout, direct messages.

**Web session mode (hosted web build):** the server-side pieces are `server/api/src/cookies.rs` plus `routes/auth.rs`; the client pieces are `apps/desktop/src/lib/session-mode.ts`, `SessionPersistenceNote.tsx`, and cookie-aware fetches. The hosted site (`https://vimto.duckdns.org`) is same-site with the API (`https://api.vimto.duckdns.org`), so `SameSite=Lax` cookies are sent on top-level navigation and the `Origin` check covers cross-origin API calls. Full contract in [PROTOCOL.md §4.7](PROTOCOL.md#47-web-session-cookies-hosted-web-builds--implemented).

```mermaid
sequenceDiagram
    autonumber
    participant C as Client
    participant A as vimto-api
    participant D as PostgreSQL

    C->>A: POST /v1/auth/register {username, display_name, password, registration_code}
    A->>A: rate limit (5/h per IP); trim + uppercase codes, constant-time compare
    A->>A: validate fields; Argon2id hash on blocking pool
    A->>D: insert users row (username stored lowercase, citext unique)
    A-->>C: 201 {user} — no tokens

    C->>A: POST /v1/auth/login {username, password}
    A->>A: check login buckets (IP + normalized username); record a slot only if auth fails
    A->>D: load user by citext username
    A->>A: verify Argon2id password_hash (dummy verify if user unknown)
    A->>D: insert refresh_tokens row (family_id, SHA-256(token_hash), expires_at)
    A-->>C: 200 {access_token (HS256 JWT, ~15 min), refresh_token (opaque 32 bytes), token_type, expires_in, user}
    Note over C: refresh_token → OS keychain, never localStorage

    C->>A: POST /v1/auth/refresh {refresh_token}
    A->>D: look up SHA-256(refresh_token)
    alt current, unrevoked, unexpired
        A->>D: insert replacement in same family_id (copy user_agent); revoke old row (revoked_at, last_used_at, replaced_by)
        A-->>C: 200 {new access_token, new refresh_token, token_type, expires_in, user}
    else already rotated or revoked (reuse detected)
        A->>D: revoke all refresh_tokens in family_id
        A-->>C: 401 UNAUTHORIZED
    end
```

**WebSocket ticket flow (implemented, Phase 3):**

```mermaid
sequenceDiagram
    autonumber
    participant C as Client
    participant A as vimto-api

    C->>A: POST /v1/auth/ws-ticket (Authorization: Bearer access JWT)
    A->>A: rate limit ws_ticket:user (30/5 min); TicketStore::issue(user_id)
    Note over A: single-use ticket, SHA-256 hash only, 60 s TTL (5–300), max 20 live per user
    A-->>C: 200 {ticket, expires_in}

    C->>A: GET /v1/ws?ticket=... (WebSocket upgrade; Origin must match allowlist if present)
    A->>A: TicketStore::consume(ticket) — atomic, single use
    alt valid ticket (and allowed Origin)
        A-->>C: 101 Switching Protocols
        A-->>C: {"v":1,"type":"ready","payload":{user, communities, online_user_ids, read_state}}
        A-->>co-members: presence.updated online
    else invalid, expired, reused, or missing ticket / disallowed Origin
        A-->>C: 401 UNAUTHORIZED (upgrade refused)
    end
```

Access tokens are never placed in URLs. The ticket is single-use, short-lived, and only valid for the WebSocket upgrade; if the connection drops, the client obtains a new ticket and reconciles against REST / the `ready` snapshot.

## 6. Real-time layer (Phases 3–7 — backend + desktop client implemented; voice and call UIs complete)

### 6.1 Gateway and protocol

- `GET /v1/ws?ticket=...` upgrades to a WebSocket after validating a single-use ticket from `POST /v1/auth/ws-ticket` (32 random bytes, only its SHA-256 hash held in memory; TTL `VIMTO_WS_TICKET_TTL_SECS` default 60 s, bounds 5–300; max 20 live per user, oldest evicted). If an `Origin` header is present it must match `VIMTO_CORS_ORIGINS` (ASCII case-insensitive) or the request fails with `401` without consuming the ticket; an absent `Origin` is allowed (native clients, tests). The hosted web build sends `Origin: https://vimto.duckdns.org`, which is on the hosted allowlist; browsers connect with `wss://api.vimto.duckdns.org/v1/ws?ticket=…` (upgraded by host nginx on the hosted stack).
- Every frame uses the versioned envelope `{ "v": 1, "type": "...", "payload": { ... } }`. Wire types are authoritative in `crates/common/src/protocol.rs`. Malformed JSON, unknown client commands, and unsupported `v` values are silently ignored.
- **Immediately after upgrade** the gateway sends `ready`: `{ user: PublicUser, communities: [{ community: Community, channels: [Channel] }], online_user_ids: [Uuid], read_state: [ChannelRead], voice_states: [VoiceState] }`. Communities are ordered by `joined_at` ASC, channels in REST order, `online_user_ids` is the sorted set of online users sharing at least one community with the caller plus the caller, `read_state` is the caller's `channel_reads` rows ordered by `channel_id` ASC (may be empty), and `voice_states` lists voice channels in the caller's communities that currently have participants (in-memory; empty channels omitted; ordered `channel_id` ASC; may be empty).
- **Server → client events (implemented):** `ready`, `presence.updated`, `channel.created|updated|deleted`, `community.member.joined|updated|removed`, `community.updated`, `community.deleted`, `message.created|updated|deleted`, `typing.started`, `friend.request.created`, `friendship.created`, `friendship.removed`, `voice.state.updated`, `call.ring`, `call.accepted`, `call.declined`, `call.ended`. `community.updated { community_id }` deliberately carries no per-recipient fields (no `invite_code`), so clients refetch via REST; `community.deleted { community_id }` tells clients the community is gone. `voice.state.updated { channel_id, participants: [VoiceParticipant] }` is emitted to the community's members when a verified LiveKit webhook changes a room's participants. Call events go only to the two participants' connections: `call.ring { call_id, caller_id, callee_id, video }` to the callee; `call.accepted { call_id }` to both; `call.declined { call_id }` then `call.ended { call_id, reason: "declined" }` to both; `call.ended { call_id, reason }` with `cancelled`, `timeout`, or `ended` to both. `ServerEvent` in `protocol.rs` is the complete v1 event list.
- **Client → server commands (implemented):** `typing.start { channel_id }` — validated (member of a text channel) and coalesced per `(user, channel)` to at most one broadcast per 3 s (internal `Config.typing_coalesce_window`, no env var).
- **Connection health:** server Ping every 25 s; a socket with no inbound frame (data or pong) for 75 s is closed. Bus capacity per subscriber is 1024 events; a slow consumer whose subscription lags (`Lagged`) has its socket closed so the client reconnects with a fresh ticket and a fresh `ready` snapshot.
- **Delivery semantics:** WebSocket events are best-effort notifications emitted after commit. REST is the source of truth; after any reconnect (or suspected gap) the client re-fetches the `ready` snapshot and REST resources. See [PROTOCOL.md §6](PROTOCOL.md#6-websocket-protocol-implemented--phase-3-gateway-phases-47-events) for the full catalogue.
- **Fan-out:** community-scoped mutations go to members of the community after commit: community create → `community.member.joined` to the creator; join → `community.member.joined` to all current members; leave/kick → `community.member.removed` to remaining members and the removed user; role change → `community.member.updated` to the target (ownership transfer emits two: old owner → admin, target → owner); community PATCH → `community.updated`; community DELETE → `community.deleted`; channel create/update/delete → `channel.*`; invite rotation emits no event; same-role no-op emits nothing. `message.created`/`updated` go to all community members including the sender's own connections; `message.deleted` on the first tombstone only; `typing.started` goes to community members excluding the sender's connections; `voice.state.updated` goes to the channel's community members. Friend events are user-scoped: `friend.request.created` to the recipient's connections only; `friendship.created` (on accept) and `friendship.removed` (on unfriend, or on block when a friendship row existed) to both users' connections.

**Status:** the real-time backend (Phase 3), chat (Phase 4), friends (Phase 5), voice events (Phase 6), and call signaling (Phase 7) are implemented and covered by `server/api/tests/ws.rs` (11 integration tests), `crates/presence` unit tests (11), voice integration tests (7), and call integration tests (12); the workspace total is **202 passing tests** at this milestone (212 at the final v1 state including the 4 cookie/config unit tests and 6 `web_sessions` integration tests). The desktop client (`lib/realtime.ts`, `RealtimeProvider`) connects with ticket auth, exponential backoff, fresh tickets per attempt, and re-syncs on `ready`; it drives presence indicators, workspace updates, chat, friends, voice state, and connection status. The desktop **voice UI** is implemented (`features/voice/*`, `lib/voice.ts`, `livekit-client` 2.26.3): Join voice / Switch here (microphone enabled only after the explicit click — 0 `getUserMedia` calls before Join), Mute, Deafen, Leave voice, ON AIR pane + sidebar strip, compact 44 px mini-bar with focus-trapped sheet, live participant counts/speaking accent, and a roster merging LiveKit participants with server state; verified by 39/39 voice checks + 6/6 mic-permission checks (headless Edge + fake media against the real API + dev LiveKit). The desktop **call UI** is implemented (`features/calls/*`, `lib/calls-api.ts`, `styles/calls.css`, reusing `livekit-client` 2.26.3, no new dependencies): Friends rows expose **Call** / **Video call**; incoming calls ring as a focus-trapped `alertdialog` (Accept / Decline, Escape declines), outgoing shows "Calling…" with Cancel (Escape cancels), then connecting → active voice/video overlay (remote full-bleed video, remote camera-off placeholder, muted mirrored self-view PiP, timer, `aria-pressed` Mute/Camera toggles, 60 px End call) with reconnecting, ended, and error states and toasts for declined/cancelled/timeout/ended; Escape never ends an active call. Microphone/camera are requested only after explicit accept/start (0 `getUserMedia` before Accept while ringing); mic denied → error overlay with Try again / End call, camera denied → audio-only with a notice and a disabled camera toggle; starting/accepting a call leaves an active voice channel first ("Finish your call first." disables voice Join/Switch while a call is active or ringing). Verified by calls E2E 32/32, exclusivity 7/7, camera-denied 5/5, mic-denied 3/3 (headless Edge + fake media against the real API + dev LiveKit). The owner + friend live test on the hosted deployment (real devices) completed end-to-end with real media over the hosted LiveKit; still unverified: Android build / Tauri Android WebRTC spike, macOS client (not part of v1), physical Android touch, live 30 s ring-timeout / 10 s reconnect-timeout UI waits, and live 409 busy UI.

### 6.2 In-process event bus and state

To avoid operating Redis for a 5–10 user deployment, shared coordination is kept in-process behind traits (see [ADR-0006](adr/0006-single-instance-presence-event-bus.md)). All four traits now have in-process implementations: `RateLimiter` (Phase 1), and `TicketStore`, `PresenceStore`, `EventBus` in `crates/presence` (Phase 3).

| Abstraction | In-process implementation | Future adapter |
| --- | --- | --- |
| `EventBus` | `tokio::broadcast` channel (capacity 1024 per subscriber); subscribers receive protocol events and the WS gateway forwards them to authorized connections; `Lagged` subscribers are disconnected — **implemented Phase 3** | Redis pub/sub |
| `PresenceStore` | In-memory connection registry per user; first connection publishes `online`, last close starts a grace window (`VIMTO_PRESENCE_GRACE_SECS`, default 30 s, bounds 1–300) before publishing `offline`; reconnect inside the window cancels the transition — **implemented Phase 3** | Redis presence with TTLs |
| `TicketStore` | In-memory single-use WS tickets (SHA-256 hash only, TTL default 60 s, max 20 per user, oldest evicted, atomic consume) — **implemented Phase 3** | Redis with atomic consume |
| `RateLimiter` | In-process sliding-window log (`check` / `consume` / `record`) keyed by TCP peer IP, login username, or user id — **implemented Phase 1**, extended through Phase 6 (join, ws-ticket, message send, friend request, user search, voice join buckets); limits live on server config for tests | Redis-backed limiter |

Voice room state lives in an in-memory `VoiceStateStore` (`crates/voice`) fed only by verified LiveKit webhooks; it is not persisted and is single-instance like the other in-process state (a restart empties it until new webhooks arrive). `MediaAdmin` (LiveKit room deletion) is a trait so tests can mock the admin API.

Presence is keyed by user id and derived from active WS connections. Multiple connections for the same user (e.g., PC and phone) collapse into one online presence. The first connection's `online` event goes to all co-members and includes the user's own id (so the user's other connections learn about it) — the newly connected socket itself does not receive its own `online` event. When the last connection closes, the user stays online during the grace window; reconnecting inside it cancels the offline transition with no extra events, and once the window elapses `offline` is published to co-members (including the user's own id). Presence is not persisted; a restart drops it until clients reconnect. Fan-out is filtered per connection at delivery time using current membership.

### 6.3 Single-instance constraint and scale path

The in-process design supports **exactly one API instance**. Running a second replica today would split presence, drop cross-instance events, and make tickets non-portable.

When growth requires it (in order):

1. Vertical scale and query/index tuning on the single instance (profile first).
2. Swap the trait adapters for Redis-backed `EventBus`, `PresenceStore`, `TicketStore`, and rate limiter — no domain or protocol rewrite.
3. Only then run multiple API replicas behind the proxy (WS connections are naturally distributed; Redis pub/sub fans out events; presence and tickets become shared).

## 7. Media: voice, video, and calls (Phases 6–7 backend + desktop voice and call UIs implemented; owner + friend live test on the hosted deployment passed with real devices/networks; physical Android/Tauri pending)

LiveKit is the self-hosted SFU for all real-time audio/video. The Rust backend never touches media; it authorizes users, mints short-lived LiveKit tokens, and tracks voice room state from LiveKit webhooks. See [ADR-0005](adr/0005-livekit-and-builtin-turn.md).

### 7.1 Rooms and tokens (voice + calls implemented)

| Item | Implementation |
| --- | --- |
| Room names | `ch:{channel_id}` for a community voice channel and `call:{call_id}` for a 1:1 call (both implemented; helpers in `crates/voice/src/token.rs`). |
| Token minting | LiveKit JWTs are minted directly (HS256 with `jsonwebtoken` 9, key `LIVEKIT_API_KEY`, secret `LIVEKIT_API_SECRET`): `POST /v1/channels/{id}/voice/join` authorizes community membership and the voice-channel type; `POST /v1/calls` (caller) and `POST /v1/calls/{id}/accept` (callee only) mint per-call tokens. |
| Token TTL | `VIMTO_VOICE_TOKEN_TTL_SECS` (default 600 s, bounds 30–3600), shared by voice and call tokens. |
| Claims | `iss` = `LIVEKIT_API_KEY`, `sub` = user UUID, `name` = display name, `nbf`/`exp`, `metadata` = `{"user_id":"<uuid>"}` for voice or `{"call_id":"<call_id>"}` for calls, and `video` grants `{ "roomJoin": true, "room": "<room>", "canPublish": true, "canSubscribe": true, "canPublishData": true, "canPublishSources": [...] }`. |
| Publish sources | Voice channels: `["microphone"]`. Calls: `["microphone"]` when `video: false`, `["microphone","camera"]` when `video: true`. |
| Empty timeout | 60 s (`room.empty_timeout: 60`, `departure_timeout: 20` in both LiveKit configs); an empty room closes on its own. |
| Room deletion | Best-effort LiveKit admin API call (`livekit-api` 0.12 `RoomClient::delete_room`, behind a `MediaAdmin` trait that tests mock; failures are logged and never fail the REST request). Called when a voice channel is deleted, and on terminal call states (decline, cancel, end, ring timeout — not on call create/accept). `livekit-api` is used only for that admin call — token minting does not depend on it. |
| Env | `LIVEKIT_URL` (public `ws://`/`wss://` URL returned to clients), `LIVEKIT_API_KEY`, `LIVEKIT_API_SECRET` (≥ 32 chars) — all required at API startup since Phase 6. Dev values match `infrastructure/livekit/livekit.dev.yaml`. `VIMTO_CALL_RING_TIMEOUT_SECS` (default 30 s, bounds 5–120) tunes the call ring timer. |
| Authorization | Voice join requires community membership and a `voice` channel (non-member/unknown → 404; text channel → 400). A 1:1 call requires accepted friendship, no block in either direction, and neither participant already in a ringing/accepted call. |
| Client UX | The microphone is acquired only after an explicit user **Join voice / Switch here** (or call accept) — never on app open (verified: 0 `getUserMedia` calls before Join). Mute and deafen are client-side state only; Deafen mutes remote audio elements and the own mic, restoring the previous mute state on undeafen. The desktop **voice UI** is implemented (`features/voice/*`, `livekit-client` 2.26.3): `idle → joining → connected ⇄ reconnecting` + `error` states with full teardown on failure, Leave voice, disconnect on logout/unmount, `channel.deleted`, missing channel on reconnect, `community.deleted`, and self removal. The desktop **call UI** is implemented too: microphone/camera are requested only after explicit accept or start (0 `getUserMedia` before Accept while ringing); mic denied shows an error overlay (Try again / End call), camera denied continues audio-only with a notice and a disabled camera toggle; starting or accepting a call leaves an active voice channel first, and declining keeps voice. The owner + friend live test on the hosted deployment (real devices) passed end-to-end; physical Android/Tauri devices remain unverified. |

### 7.2 Webhooks and participant state (implemented)

- LiveKit sends webhooks to `POST /internal/livekit/webhook` (not under `/v1`, no user Bearer token). The API verifies the HS256 JWT in the `Authorization` header with `LIVEKIT_API_SECRET` and requires `iss` == `LIVEKIT_API_KEY`; missing, invalid, wrong-issuer, or expired tokens get `401 UNAUTHORIZED`. Covered by tests in `server/api/tests/voice.rs`.
- Handled events for rooms named `ch:<channel_id>`: `participant_joined` (upsert participant), `participant_left` (remove identity), `room_finished` (clear channel). Events for other rooms (`call:…`, malformed), unknown events, and unknown channels are acknowledged and ignored. Every verified, parseable webhook returns `200 { "received": true }`.
- State changes update the in-memory `VoiceStateStore` (`crates/voice`) and publish `voice.state.updated { channel_id, participants }` to the channel's community members (best effort). Nothing is persisted to Postgres.
- `GET /v1/channels/{id}/voice/participants` and `ready.voice_states` read the same map (participants ordered `joined_at` ASC, `identity` ASC).
- **Dev note:** the `webhook` block in `infrastructure/livekit/livekit.dev.yaml` is **enabled by default** (`api_key: devkey`, `urls: ["http://host.docker.internal:8080/internal/livekit/webhook"]`), and the dev `livekit` service declares `extra_hosts: ["host.docker.internal:host-gateway"]` so this also resolves on Linux Docker Engine (Docker Desktop maps it automatically). Remove or comment the `webhook:` block and recreate the `livekit` service to disable delivery. The container is healthy and can reach the host API's `/healthz`; delivery of real LiveKit room events to the webhook was not itself observed in the infra check. The production template uses a placeholder public webhook URL.

### 7.3 TURN and network ports

| Port | Protocol | Purpose | Exposure |
| --- | --- | --- | --- |
| `80`, `443` | TCP | Caddy: HTTPS/WSS for the API (`api.<domain>`) and LiveKit signaling (`livekit.<domain>`) | Public on the VPS firewall |
| `7880` | TCP | LiveKit HTTP/WebSocket signaling | Internal only — through Caddy at `livekit.<domain>` |
| `7881` | TCP | LiveKit ICE/TCP media fallback | Direct on the VPS firewall — never proxied through Caddy |
| `3478` | UDP | LiveKit built-in TURN (relay) + STUN | Direct on the VPS firewall |
| `50000–50100` | UDP | LiveKit WebRTC media | Direct on the VPS firewall — never proxied through Caddy |

- No separate coturn: TURN is LiveKit's built-in implementation.
- **TURN/TLS on TCP 443 is intentionally disabled** in the production template (`turn.tls_port: 0`): stock Caddy owns TCP 443 and cannot L4-route, and LiveKit v1.14.1 advertises `turns:<turn.domain>:443` whenever `tls_port > 0`. Enabling it needs a layer-4 SNI router (e.g. a `caddy-l4` build) plus a certificate for the TURN domain; details are in `infrastructure/README.md` ("TURN"). Clients on UDP-blocked networks cannot relay until that work lands.
- Single-node LiveKit needs no Redis.

### 7.4 1:1 calls (implemented — Phase 7 backend + desktop call UI)

Call signaling runs over the existing WebSocket channel; media runs through LiveKit in room `call:{call_id}`. Call state lives in memory in `CallRegistry` (`crates/voice/src/calls.rs`, a mutex-guarded map) — there is no migration, nothing is persisted, and the registry is single-instance like presence and voice state (an API restart drops any ringing/accepted calls). Routes are in `server/api/src/routes/calls.rs`, DTOs in `crates/common/src/call.rs`, and eligibility checks (`are_friends`, `is_blocked_between`) in `crates/auth/src/social.rs`.

1. **Create** — caller calls `POST /v1/calls { callee_id, video }` (rate-limited `call_create:user` 30/5 min/user). The API rejects self-calls (`400`), unknown callees (`404`), non-friends or blocked pairs (`403 "You can only call friends"`), a busy caller (`409 "You are already in a call"`), and a busy callee (`409 "User is busy"`). On success it stores a `ringing` call, returns `201 { call, media }` with the **caller's** LiveKit token, starts a ring timer (`VIMTO_CALL_RING_TIMEOUT_SECS`, default 30 s, bounds 5–120), and emits `call.ring` to the callee's connections only.
2. **Accept** — the callee calls `POST /v1/calls/{id}/accept` and receives `200 { call, media }` with the now-`accepted` call (`accepted_at` set) and the **callee's** token; `call.accepted` goes to both participants. The ring timer becomes a no-op. Only the callee may accept (`403` for the caller); a non-participant or unknown call gets `404`; an accepted call returns `409 "Call is no longer ringing"`.
3. **Decline** — the callee calls `POST /v1/calls/{id}/decline` → `204`; the call is removed, `call.declined` then `call.ended { reason: "declined" }` go to both participants, and room `call:<call_id>` is deleted (best effort).
4. **Cancel** — the caller calls `POST /v1/calls/{id}/cancel` while ringing → `204`; `call.ended { reason: "cancelled" }` goes to both and the room is deleted (best effort).
5. **End** — either participant calls `POST /v1/calls/{id}/end` on an accepted call → `204`; `call.ended { reason: "ended" }` goes to both and the room is deleted (best effort). Ending a ringing call returns `409 "Call has not been accepted"`.
6. **Timeout** — if the call is still ringing when the timer fires, it is removed, `call.ended { reason: "timeout" }` is sent to both participants, and the room is deleted (best effort). Accepted calls never time out.

**Busy rule:** a user is busy while they have any `ringing` or `accepted` call; both participants stay busy until the call is declined, cancelled, ended, or times out. Terminal calls are removed immediately, so any later operation on that id returns `404 "Call not found"`. Error precedence for accept/decline/cancel/end is participant/unknown (`404`) → wrong role (`403`) → wrong state (`409`). Full error tables are in [PROTOCOL.md §5.6](PROTOCOL.md#56-11-calls-implemented--phase-7-backend).

**Desktop call UI (implemented):** `features/calls/{CallsProvider,CallOverlay}.tsx`, `lib/calls-api.ts`, `styles/calls.css`, reusing `livekit-client` 2.26.3. Friends rows expose **Call** / **Video call** (44 px on compact/coarse; disabled while a call is active or ringing). Incoming calls ring as a focus-trapped `alertdialog` with Accept / Decline (Escape declines; caller info via `GET /v1/users/{id}`); outgoing shows "Calling…" with Cancel (Escape cancels); then connecting → active voice or video overlay (remote full-bleed video, remote camera-off placeholder, muted mirrored self-view PiP 120×160 / 96×128 compact, timer, `aria-pressed` Mute + Camera toggles, 60 px End call), with reconnecting, ended, and error states and toasts for declined/cancelled/timeout (missed call)/ended; Escape never ends an active call. Microphone/camera are requested only after the explicit start/accept action; mic denied shows Try again / End call, camera denied continues audio-only with a notice, a disabled camera toggle, and a camera-off placeholder for the peer; connect failure cleans up and best-effort calls `end`. Starting or accepting a call leaves an active voice channel first and voice Join/Switch is disabled with "Finish your call first." while a call is active or ringing; declining keeps voice. Cleanup runs on logout/unmount, remote hang-up, LiveKit disconnect/participant-left, and reconnect timeout; call ids are remembered to ignore duplicate/echo events. Verified with 32/32 calls E2E + 7/7 exclusivity + 5/5 camera-denied + 3/3 mic-denied checks (headless Edge + fake media against the real API and dev LiveKit); real media on the hosted deployment was exercised by the owner + friend live test (real devices/networks), which completed end-to-end (no separate quality metrics were recorded).

## 8. Client strategy (Windows PC + Android)

See [ADR-0008](adr/0008-client-strategy-pc-and-android.md).

| Aspect | Design |
| --- | --- |
| Codebase | One React + TypeScript app (Vite, pnpm) in `apps/desktop`, hosted in a Tauri 2 shell (`apps/desktop/src-tauri`). |
| Windows PC | Primary target; `pnpm --dir apps/desktop tauri dev` for development. |
| Android | Same React app via the Tauri 2 mobile target (Android System WebView is Chromium-based). Android project init and the WebRTC-in-shell spike remain deferred; the desktop voice UI is implemented and the desktop call UI is next. |
| Linux desktop | Not supported; no Linux desktop client is planned. |
| Backend coupling | Frontend depends only on the HTTP/WS protocol, never on backend crate internals, so additional clients (or a different shell) can be added later. |
| Workspace | `apps/desktop/src-tauri` is excluded from the root Cargo workspace. |
| Media permissions | Microphone/camera are requested only after an explicit Join/accept action. |
| Token storage | Refresh token in OS secure storage, never `localStorage`. |

**Open risk — real media coverage and Tauri Android:** the desktop voice and call UIs are implemented and were verified with headless Edge + fake-media flags against the real API and dev LiveKit (voice 39/39 + 6/6 mic-permission; calls 32/32 + 7/7 exclusivity + 5/5 camera-denied + 3/3 mic-denied), and real media on the hosted deployment was exercised by the owner + friend live test (real devices/networks), which completed end-to-end (no separate quality metrics were recorded). Still unverified: physical Android/Tauri permissions and touch (including the Tauri Android runtime permissions/audio-routing spike; Android build and WebRTC spike pending), macOS client (not part of v1), live 30 s ring-timeout / 10 s reconnect-timeout UI waits, live 409 busy UI, and voice/video on restrictive (UDP-blocked) networks (TURN/TLS on 443 is disabled). For Android, if Tauri mobile proves inadequate, the fallback is a Capacitor shell wrapping the same web app.

## 9. Deployment topology (dev stack; live hosted deployment on 38.86.78.92; clean-VPS Caddy templates for Phase 8)

**Development (`infrastructure/docker-compose.yml`):** runs `postgres:17-alpine` on `127.0.0.1:5432` (database/user `vimto`, named volume; holds the Phase 1–5 schema once the API applies its embedded migrations at startup) and `livekit/livekit-server:v1.14.1` as `vimto-dev-livekit` with the committed dev config `infrastructure/livekit/livekit.dev.yaml` (dev-only credentials; loopback ports `127.0.0.1:7880`, `127.0.0.1:7881/tcp`, `50000-50100/udp`; no TURN in dev). The dev webhook is **enabled by default** (`api_key: devkey`, `urls: ["http://host.docker.internal:8080/internal/livekit/webhook"]`), with `extra_hosts: ["host.docker.internal:host-gateway"]` on the `livekit` service for Linux Docker Engine; remove/comment the `webhook:` block and recreate the service to disable delivery. Start both with `docker compose --env-file .env -f infrastructure/docker-compose.yml up -d`.

**Live hosted deployment (current — host nginx variant):** server `38.86.78.92` (Ubuntu 24.04); public repo `https://github.com/samueldaone007/vimto`.

- **Build & release:** GitHub Actions `.github/workflows/docker-publish.yml` builds and pushes the API image `ghcr.io/samueldaone007/vimto-api:latest` (public package; pull verified on the server); `ci.yml` tests stay green. The image is pulled on the VPS, not built there (the host has 1 vCPU and ~1.9 GB RAM).
- **TLS & routing:** host nginx (already present on the server) terminates TLS with Let's Encrypt certificates: `https://vimto.duckdns.org` serves the static web build from `/srv/vimto/web`; `https://api.vimto.duckdns.org` proxies to `127.0.0.1:8080`; `https://livekit.vimto.duckdns.org` proxies to `127.0.0.1:7880`.
- **Compose on the host:** `/srv/vimto/infrastructure/docker-compose.yml` runs `api` (GHCR image), `postgres`, `livekit`, and `backup` — **no Caddy container**. `/srv/vimto/.env` (mode 600) holds generated secrets, `VIMTO_CORS_ORIGINS` = Tauri origins + `https://vimto.duckdns.org`, `VIMTO_WEB_SESSION_COOKIES=true`, and the registration code (never reproduced in docs).
- **LiveKit container:** node IP `38.86.78.92`; public media/TURN ports `7881/tcp`, **`3479/udp`** (built-in TURN — `3478/udp` belongs to the co-hosted NetBird), and `50000–50100/udp`; signaling via nginx at `livekit.vimto.duckdns.org`; webhook → internal `http://api:8080/internal/livekit/webhook`. Co-hosted NetBird (`netbird-server`, `netbird-dashboard`, volume `root_netbird_data`) was restored and runs alongside Vimto.
- **Backups:** the backup sidecar writes daily dumps to `/srv/vimto/infrastructure/backups/` (first dump verified; a restore drill has not been executed yet).
- **Web app:** static build of `apps/desktop` served at `/srv/vimto/web` with `VITE_API_URL=https://api.vimto.duckdns.org` and `VITE_WEB_COOKIE_SESSIONS=true`; sessions persist via the `HttpOnly` refresh cookie (§5).
- **Verified live:** API `/healthz` + `/readyz` 200; login/register/community/message/voice-join smoke; WSS `/v1/ws` ticket → `ready`; web index/assets 200; LiveKit root 200; CORS preflight with `Access-Control-Allow-Credentials: true`; the cookie flow over HTTPS (login `Set-Cookie` attributes, cookie refresh `{}` + `Origin` rotates, missing `Origin` → 401, stale-cookie reuse → 401 + clearing cookie + family revoked, cookie logout → 204 + clear, native body-token refresh without `Origin` still 200); first backup dump. **Browser reload E2E of the hosted cookie sessions** (headless Edge, clean profile against `https://vimto.duckdns.org`: first-visit quiet Login; startup `refresh {}` → 401; register → auto login with `Set-Cookie: vimto_refresh=…; HttpOnly; Secure; SameSite=Lax; Path=/v1/auth; Max-Age=2592000`; reload stays signed in via a silent 200 refresh with no Login flash; second tab signed in; create community + send message after reload; synthetic 401 → one cookie refresh + retry; logout → 204 + clearing cookie and reload stays signed out; WS ticket + `wss` connect + `ready`; `document.cookie` empty; 0 console errors). **Owner + friend live test on the hosted deployment (real devices)** completed end-to-end, exercising real media over the hosted LiveKit.
- **Not yet verified / follow-ups:** host-nginx deployment files live only on the server (not committed as a repo template — follow-up); a backup restore drill (and offsite copy); a 20-virtual-user load test with p95; trusted-proxy client-IP handling (per-IP rate-limit buckets are shared behind nginx); a separate diagnostic measurement of webhook delivery / audio-video quality was not recorded. See [reports/hosted-deployment.md](reports/hosted-deployment.md).

**Production templates (clean-VPS Caddy-based option — exist in the repo, validated only locally; NOT used by the current host, not deployed on a VPS):**

- `infrastructure/docker-compose.prod.yml` — Compose project `vimto` with services `api`, `postgres` (private network, persistent volume, no host port), `livekit` (`livekit/livekit-server:v1.14.1`), `caddy` (`caddy:2.11.9-alpine`, ports `80/443`), and `backup` (scheduled `pg_dump` loop). `api` is built from `infrastructure/docker/api.Dockerfile` (multi-stage `rust:1.98.1-bookworm` → `debian:bookworm-slim`, non-root; `docker build --check` passed, full image build not yet verified) and receives every optional tuning env with documented defaults (`VIMTO_ACCESS_TOKEN_TTL_SECS` 900, `VIMTO_REFRESH_TOKEN_TTL_DAYS` 30, `VIMTO_WS_TICKET_TTL_SECS` 60, `VIMTO_PRESENCE_GRACE_SECS` 30, `VIMTO_VOICE_TOKEN_TTL_SECS` 600, `VIMTO_CALL_RING_TIMEOUT_SECS` 30, `VIMTO_WEB_SESSION_COOKIES` false, `RUST_LOG`).
- `infrastructure/caddy/Caddyfile` — validated with `caddy validate`: `api.<domain>` → `api:8080` (REST, `/v1/ws`, `/internal/livekit/webhook`), `livekit.<domain>` → `livekit:7880`; `API_DOMAIN`, `LIVEKIT_DOMAIN`, `ACME_EMAIL` come from the root `.env`.
- `infrastructure/livekit/livekit.yaml` — single-node production template (no Redis needed) with placeholders for the TURN domain, webhook `api_key`, and public webhook URL; schema-checked in a disposable container. API keys come from Compose (`LIVEKIT_KEYS` = `LIVEKIT_API_KEY`/`LIVEKIT_API_SECRET`).
- `scripts/backup-postgres.sh` and `scripts/restore-postgres.sh` — syntax-checked; not executed. `BACKUP_RETENTION_DAYS`, `BACKUP_INTERVAL_SECONDS`, and optional `BACKUP_REMOTE` configure the backup service.
- **Firewall:** public TCP `80/443` (Caddy), `7881/tcp` (ICE/TCP fallback), `3478/udp` (built-in TURN/STUN), and `50000–50100/udp` (WebRTC media). LiveKit signaling `7880/tcp` is never published directly — only via Caddy at `livekit.<domain>`. TURN/TLS on 443 is disabled (see §7.3 and `infrastructure/README.md`).
- **Backups:** the `backup` service runs `backup-postgres.sh` on an interval (default daily) into `./backups/` with retention and optional remote sync; a restore drill on production data has **not** been run.
- **Observability:** structured `tracing` logs from the API; `/healthz` is used by the container health check, `/readyz` pings Postgres.
- **Deliberately absent:** Redis, microservices, Kubernetes, multi-region. Add only when measurements justify it.

**Not yet verified / follow-up:** on the hosted stack — a restore drill (and offsite copy), a 20-virtual-user load test, committing the host-nginx deployment files as a repo template, and trusted-proxy client-IP handling; browser reload E2E of the cookie sessions and the owner + friend live test on the hosted deployment (real devices) have passed. On the clean-VPS Caddy template — real VPS deploy, DNS/firewall/ACME, TURN/TLS on 443, a full `vimto-api` image build/run from `api.Dockerfile`, Caddy→LiveKit WebSocket proxying, restore execution. Also known: behind nginx/Caddy, IP-keyed rate limits see the proxy's address (hosted: every client appears as nginx's loopback address; the Caddy template: Caddy's container IP) until trusted-proxy support lands. **Not device-verified:** Android build / Tauri Android WebRTC spike, macOS client (not part of v1), physical Android touch. See `infrastructure/README.md` and [reports/hosted-deployment.md](reports/hosted-deployment.md) for the full checklist.

## 10. Performance and security decisions

| Area | Decision | Why / trade-off |
| --- | --- | --- |
| Architecture | Modular monolith with domain crates | One deploy and one process; microservices would add operational cost with no benefit at this scale. Boundaries keep a future extraction possible. |
| Storage | PostgreSQL 17 + SQLx 0.8 (runtime `query`/`query_as`), no ORM, no cache layer | Strong consistency and relational integrity in one datastore. Runtime queries with bound parameters keep SQL explicit and buildable without a live database; compile-time `query!` macros + `cargo sqlx prepare` offline cache remain a later option. |
| IDs | UUIDv7 for primary entities and messages | Time-ordered for index locality and stable `(channel_id, id DESC)` pagination; safe to expose; avoids enumerable ids. |
| Passwords | Argon2id (default params, on `spawn_blocking`) | Memory-hard, resistant to offline cracking; dummy verification for unknown usernames avoids timing-based enumeration. |
| Access tokens | HS256 JWT signed with `VIMTO_JWT_SECRET`, ~15 min (default 900 s, configurable 1–3600) | Stateless verification on every request; short lifetime limits exposure. |
| Refresh tokens | Opaque 32-byte random (base64url), SHA-256 stored, rotated per use (replacement inherits `user_agent`), family revocation on reuse; TTL default 30 days, configurable 1–365; reuse logs `warn!` with `user_id`/`family_id` only | A database leak does not yield usable tokens; token theft via replay is detected and kills the family. |
| Token storage (client) | Tauri: refresh token in OS secure storage (OS keychain via `keyring` commands); hosted web build: server-managed `HttpOnly; Secure; SameSite=Lax` cookie (`vimto_refresh`, `Path=/v1/auth`) never readable by JavaScript; plain browser-dev: memory only; access token in memory; never `localStorage` | Protects refresh tokens from XSS and casual disk inspection; the browser never holds a refresh token in JS in the hosted mode. |
| Web sessions (hosted web) | Opt-in via `VIMTO_WEB_SESSION_COOKIES` (default off; hosted `true`) + `VITE_WEB_COOKIE_SESSIONS=true` web build. Login sets the cookie (JSON unchanged); refresh/logout accept `{}` (body token still wins for native clients). Cookie-authenticated refresh/logout require an allowlisted `Origin` (absent/foreign → `401`, no state change). Refresh rotates and re-sets the cookie; any refresh `401` and every logout clear it (`Max-Age=0`). CORS `allow_credentials(true)` with the explicit origin allowlist (never wildcard). | Session survives browser reloads without any JS-accessible token. CSRF posture: cookie scoped to `/v1/auth` + `SameSite=Lax` + `Origin` allowlist check; access tokens stay in memory and never travel in cookies. Native/Tauri flow is untouched when the flag is off. |
| Logout | Revokes only the presented refresh-token family (idempotent, caller-scoped); other sessions stay active; an already-rotated token is a no-op; with cookie mode enabled every `204` clears the cookie; already-issued access tokens live until expiry (≤ access TTL) | Signing out on one device doesn't sign out the others; the post-logout residual window is bounded by the short access-token TTL. |
| Response caching | `Cache-Control: no-store` on every `/v1/*` response, success and errors | Keeps authenticated data out of browser and proxy caches; `/healthz` and `/readyz` are unchanged. |
| WebSocket auth | Single-use ticket from `POST /v1/auth/ws-ticket` (32 random bytes, only SHA-256 hash kept in memory, TTL default 60 s / bounds 5–300, max 20 live per user, oldest evicted, atomic consume) plus an `Origin` allowlist check on upgrade when `Origin` is present (absent `Origin` allowed for native clients/tests) | Keeps access tokens out of URLs, browser history, and proxy logs. Costs one extra request per connect. |
| Registration | Invite-code only (`VIMTO_REGISTRATION_CODE`; trimmed + uppercased, constant-time compare) | Private platform, blocks drive-by sign-ups. Code distribution is manual and must be rotated if leaked. Register returns only the user; the client signs in separately. |
| Authorization | Community roles `owner`/`admin`/`member`, no per-channel overrides. Non-members get `404` on community-scoped routes (existence hidden); members lacking a role get `403`. `invite_code` is visible only to owner/admin. | Simple to reason about and test. Ownership transfers swap roles atomically (`role: "owner"` on the target → previous owner becomes admin); the owner cannot leave. Finer-grained permissions are a later feature. |
| Community invites | 8-character codes from `ABCDEFGHJKMNPQRSTUVWXYZ23456789` (no ambiguous `I`/`L`/`O`/`0`/`1`), unique, rotatable by owner/admin with immediate effect, join rate-limited `join:ip` | Easy to read aloud; rotation is the revocation mechanism. |
| Friends & blocks | One `friendships` row per unordered pair (`user_a < user_b`, `UNIQUE`), status `pending`/`accepted`/`declined`, declined rows re-opened in place; pair mutations serialized with `pg_advisory_xact_lock`; blocking deletes any friendship row atomically and emits `friendship.removed`; unblocking restores nothing; user search excludes self and blocked-either-way, is literal-escaped `ILIKE`, capped at 20, prefix-first, rate-limited 60/min/user | Duplicate and reverse requests are impossible by schema; concurrent A↔B requests resolve to one `201` and one `409`; blocks are a clean cut with no hidden state. No withdraw-request endpoint in v1. |
| Deletion | Message tombstones (`deleted_at`); DB content replaced with `''`, API/WS return `content: null` | Preserves pagination and read-state coherence; rendered as "message deleted". Deleting is idempotent and emits an event only once. |
| Messaging | Keyset pagination by UUIDv7 `id` DESC (`limit` 1–100, default 50, `limit + 1` lookahead), forward-only read markers, `typing.start` coalesced per `(user, channel)` to one broadcast per 3 s, message send limited to 60/min/user | Stable pagination without gaps or duplicates, cheap unread tracking, and typing spam control without extra storage. |
| Real-time delivery | Best-effort WS fan-out over the in-process broadcast (1024-event subscriber buffer; ping every 25 s; socket closed after 75 s with no inbound frame; lagging subscribers are disconnected rather than silently dropping events); REST is the source of truth after reconnect | Simplicity, with bounded memory and an explicit reconnect-and-resync path (`ready` snapshot + REST). No per-event acknowledgment or replay log. |
| Rate limiting | In-process sliding-window log behind the `RateLimiter` trait (`check`/`consume`/`record`): register (5/h/IP), refresh (60/5 min/IP), community join (10/5 min/IP), WS ticket (30/5 min/user), message send (60/min/user), friend requests (20/h/user), user search (60/min/user), voice join (30/5 min/user), and call creation (30/5 min/user) consume on every request; login checks IP (10/5 min) + normalized username (5/5 min) before auth and records only failed logins | Stops brute force and abuse without Redis; single-instance only. Successful logins don't consume slots, but an exhausted bucket still blocks correct credentials. `Retry-After` = time until the window frees up (login: oldest recorded failure leaves). Keyed by TCP peer IP / username / user id (`X-Forwarded-For` not trusted); `Retry-After` exposed via CORS. |
| CORS | Explicit allowlist from `VIMTO_CORS_ORIGINS` with `allow_credentials(true)` (never wildcard); allowed origins are echoed and `Access-Control-Allow-Credentials: true` is returned; `Retry-After` is exposed | Development default: `http://localhost:1420`, `tauri://localhost`, `https://tauri.localhost`, `http://tauri.localhost`. With `VIMTO_ENV=production` the allowlist must be set explicitly — unset/blank fails startup. The hosted API allowlist is the Tauri origins + `https://vimto.duckdns.org`. |
| Media | LiveKit SFU (`v1.14.1`) + built-in TURN; room state only in memory, rebuilt from webhooks | Dev: TURN off. Hosted: TURN over UDP **3479** (`3478/udp` belongs to the co-hosted NetBird). Clean-VPS template: TURN over UDP 3478. No Redis for single-node LiveKit. TURN/TLS on 443 is disabled (stock Caddy cannot L4-route). |
| Media tokens | LiveKit JWT minted directly (HS256 with the API secret), TTL `VIMTO_VOICE_TOKEN_TTL_SECS` default 600 s (30–3600); `iss`/`sub`/`name`/`metadata` + `video` grants limited to room `ch:<id>` (voice, `canPublishSources: ["microphone"]`) or `call:<id>` (calls: microphone only, or microphone + camera when `video: true`) | Short-lived, least-privilege publishing; clients request a fresh token per join/accept. Call tokens carry `metadata: {"call_id": …}`. `livekit-api` is used only for best-effort room deletion (`MediaAdmin` trait, mockable in tests). |
| Media state | In-memory `VoiceStateStore` fed only by LiveKit webhooks verified with the API secret and issuer check | LiveKit is the source of truth; nothing extra to persist. Trade-off: an API restart empties the map until new webhooks arrive. |
| 1:1 calls | Ephemeral in-memory `CallRegistry` (`ringing` → `accepted`, terminal calls removed immediately); busy = any ringing or accepted call for either user; only the callee gets a token and only after accepting; ring timer `VIMTO_CALL_RING_TIMEOUT_SECS` default 30 s (5–120) emits `call.ended { reason: "timeout" }` if still ringing; decline/cancel/end/timeout emit `call.ended` (decline also emits `call.declined` first) and best-effort delete room `call:<id>`; create/accept do not delete the room | No migration and no persisted call history in v1. The caller can join the room while ringing; busy checks stop double-booking both parties; a restart drops active calls (clients fall back to REST `404 "Call not found"`). |
| Hosting (v1 live) | Single host `38.86.78.92` (Ubuntu 24.04, 1 vCPU / ~1.9 GB RAM): host nginx + Let's Encrypt for `vimto.duckdns.org`, `api.vimto.duckdns.org`, `livekit.vimto.duckdns.org`; API image `ghcr.io/samueldaone007/vimto-api:latest` built by GitHub Actions and pulled on the host; compose at `/srv/vimto/infrastructure/docker-compose.yml` runs `api`, `postgres`, `livekit`, `backup` (no Caddy container); co-hosted NetBird occupies `3478/udp`, so LiveKit TURN uses `3479/udp`; repo's Caddy template remains the clean-VPS option. Verified live: browser reload E2E of cookie sessions (headless Edge) and the owner + friend live test with real devices. | Cheap and matched to 5–10 users on a host that already runs NetBird; trade-off is modest CPU/RAM headroom and deployment files (nginx sites, server compose) that live only on the server and are not yet committed as a repo template. |
| Network exposure | Postgres private (no published port). Hosted: host nginx on `80/443` fronts the web build, API, and LiveKit signaling; `7881/tcp`, `3479/udp`, `50000–50100/udp` direct on the host firewall; `7880/tcp` and `8080/tcp` loopback/internal only. Clean-VPS template: Caddy fronts `api.<domain>`/`livekit.<domain>` with `7881/tcp`, `3478/udp`, `50000–50100/udp` direct | Minimizes attack surface without proxying UDP; `7880/tcp` is never published directly. |
| Data protection | Hosted: the `backup` sidecar writes daily `pg_dump` files to `/srv/vimto/infrastructure/backups/` (first dump verified). Template: `scripts/backup-postgres.sh` adds retention + optional remote sync; `restore-postgres.sh` exists | Single host is a single point of failure; the restore drill and offsite copy have not yet been executed (follow-up). |
| Logging | Structured `tracing` | Request/event correlation without logging secrets, tokens, or message content. Refresh-token reuse detection logs a `warn!` with `user_id`/`family_id` only. |
| Optimization | Profile before optimizing | Avoids premature complexity (caches, workers, Redis). |

## 11. Out of scope for v1

- Screen sharing (LiveKit is chosen partly so it can be added later)
- File sharing / attachments
- Group video calls (1:1 video calls are in scope, Phase 7)
- Redis / external cache or message broker
- Message search
- Push notifications
- Horizontal scaling (multiple API replicas)
- Reactions, multi-use or expiring community invites (deferred schema)
- Linux desktop client

## 12. Risks and mitigations

| Risk | Impact | Mitigation / trigger |
| --- | --- | --- |
| **Real media is verified in practice, but device/network coverage and some UI waits remain** — the Phase 6–7 backends, dev LiveKit service, desktop voice/call UIs, and hosted LiveKit all exist; UI checks were headless Edge + fake media (voice 39/39, calls 32/32 + exclusivity 7/7 + camera-denied 5/5 + mic-denied 3/3), and the **owner + friend live test on the hosted deployment (real devices)** completed end-to-end with real media. Still unverified: Android build / Tauri Android WebRTC spike, macOS client (not part of v1), physical Android touch, live 30 s ring-timeout / 10 s reconnect-timeout UI waits, live 409 busy UI, and voice/video on restrictive (UDP-blocked) networks — only UDP `3479` TURN is enabled, TURN/TLS on 443 is disabled, and no quality metrics were recorded. | Real devices not yet covered could hit permission/audio-routing gaps; UDP-blocked clients cannot relay until TURN/TLS (L4 routing) is added. | Keep the live test as the baseline; verify on physical Android/Tauri devices and a restrictive network when available; keep hosted ports (`7881/tcp`, `3479/udp`, `50000–50100/udp`) documented in the runbook; add `caddy-l4`/TURN-TLS routing only if a real network fails. |
| **Tauri Android WebRTC + permissions** — mic/camera capture inside the Tauri Android shell may hit runtime-permission, WebView, or audio-routing gaps. | Android client blocked; calls unusable on phones. | Android init + WebRTC spike remain deferred (desktop voice UI first). Fallback: Capacitor shell around the same React app. |
| **Hosted deployment is live and in real use, but several operational checks remain** — the hosted stack (API/web/LiveKit on `38.86.78.92`, host nginx, GHCR image, cookie sessions, first backup dump) is live; the browser reload E2E of cookie sessions and the owner + friend live test (real devices) passed. Still open: a restore drill (and offsite copy), a 20-VU load test, committing the host-nginx files as a repo template, trusted-proxy client-IP handling, and the clean-VPS Caddy template (deploy, Caddy→LiveKit WS proxy, full `api.Dockerfile` build/run). The host-nginx deployment files exist only on the server, and the host is modest (1 vCPU / ~1.9 GB, co-hosted NetBird). | Losing the host without a tested restore would lose data; a rebuild from the repo alone would need the server-side nginx files recreated; capacity beyond 5–10 users is unmeasured. | Run a backup restore drill and add an offsite copy; commit the host-nginx deployment as a template; run a 20-VU load test; keep the Caddy template as the clean-install path. |
| **Single-instance presence/event bus/tickets/voice + call state** — in-memory state (presence, tickets, event bus subscriptions, rate-limit counters, voice participant map, active calls) is lost on restart and cannot be shared across replicas. | Brief presence/voice-list loss on restart; ringing/accepted calls are dropped (later API calls return `404 "Call not found"`, live tokens for those rooms may still connect until TTL); outstanding WS tickets and sockets die and clients must reconnect with fresh tickets; no zero-downtime deploys or horizontal scaling without changes. | Explicitly run one API replica; WS clients reconnect with a fresh ticket and take a new `ready` snapshot; in-process state sits behind traits (`TicketStore`, `PresenceStore`, `EventBus`, `RateLimiter`) or swappable stores (`VoiceStateStore`, `CallRegistry`, `MediaAdmin`) so shared adapters can be added later. Monitor CPU/memory before scaling. |
| **Single host failure / data loss** | Full outage (Vimto and co-hosted NetBird); potential message loss. | Hosted backup sidecar writes daily dumps to `/srv/vimto/infrastructure/backups/` (first dump verified); add offsite copy and run a restore drill; infrastructure documented for rebuild. |
| **Invite/registration code leakage** | Unwanted users can register or join a community. | Keep codes out of Git and logs; rotate community invite codes via the API; rotate `VIMTO_REGISTRATION_CODE` and redeploy if leaked. |
| **Rate limiting behind the reverse proxy (live on the hosted stack)** — the limiter keys by TCP peer address and does not trust `X-Forwarded-For`; behind host nginx (or Caddy on the template), requests all appear to come from the proxy's address (`127.0.0.1` on the hosted host). | Per-IP buckets (register, login-by-IP, refresh, join, user search, etc.) are effectively shared by all clients on the hosted deployment: spurious 429s are possible and IP-based brute-force throttling is weaker. | Deferred hardening: trusted-proxy client-IP handling (`X-Forwarded-For` accepted only from configured trusted proxies, e.g. loopback nginx/Caddy) plus IPv6 `/64` rate-limit keying. Per-username login and per-user buckets still apply independently. Documented as a known limitation in `infrastructure/README.md`. |
| **Post-logout access-token residual window** — logout revokes the refresh-token family, not already-issued JWTs. | A stolen access token stays usable until it expires (at most the access-token TTL, default 15 min). | Bounded by the short access TTL (configurable 1–3600 s); a token denylist is not planned for v1. |
| **Tauri version/toolchain drift** | Build failures on dev machines and CI. | CI runs fmt/clippy/tests/build and frontend typecheck/build with frozen lockfile; pin toolchains in project config. |

### Deferred hardening (Phase 8 / later)

Tracked deliberately, not forgotten:

- **Trusted-proxy client-IP handling:** accept `X-Forwarded-For` only from configured trusted proxies (host nginx on the hosted stack, Caddy on the template), and key IPv6 clients by `/64`. Today the limiter keys by TCP peer address only, so per-IP limits are effectively shared behind the proxy (see `infrastructure/README.md`).
- **TURN/TLS on TCP 443:** intentionally disabled on the template (`turn.tls_port: 0`) because stock Caddy cannot L4-route; enabling it needs a layer-4 SNI router (e.g. `caddy-l4`), a certificate for the TURN domain, and a domain record — documented in `infrastructure/README.md` ("TURN"). Hosted TURN runs over UDP `3479` only.
- **Host-nginx deployment as a repo template:** the hosted nginx sites/certbot setup and `/srv/vimto` compose live only on the server; commit them as a reproducible template alongside the Caddy-based one.
- **Refresh-token pruning job:** expired and revoked `refresh_tokens` rows are not pruned yet (no background workers); migration `…0002` adds `refresh_tokens_expires_at_idx` for that future job.
- **Post-logout access-token residual window:** logout revokes the refresh-token family only; already-issued access tokens remain valid until expiry (≤ access-token TTL, default 15 min).
- **Oversized request bodies** return `400 BAD_REQUEST` (not `413 Payload Too Large`); this behavior is pinned by a test. The body limit is 1 MiB.
- **Reuse-detection telemetry:** refresh-token reuse logs a `warn!` with `user_id` and `family_id` only; richer alerting/metrics are deferred.
- **Hosted verification still open:** a backup restore drill (+ offsite copy), a 20-virtual-user load test, trusted-proxy client-IP handling, committing the host-nginx deployment as a repo template, and physical Android/Tauri device checks (browser reload E2E of cookie sessions and the owner + friend live test on the hosted deployment have passed). For the clean-VPS Caddy template: full deploy, ACME, full `api.Dockerfile` build/run, and Caddy→LiveKit WS proxying.

## 13. Related documents

- [PROTOCOL.md](PROTOCOL.md) — REST and WebSocket contracts (Phases 0–7 implemented; Phase 8 is deployment only), error codes, rate limits, versioning.
- [`infrastructure/README.md`](../infrastructure/README.md) — dev stack, live hosted deployment note, clean-VPS production templates, ports/TURN, deploy checklist and known limitations.
- [reports/hosted-deployment.md](reports/hosted-deployment.md) — hosted deployment & web session persistence report (live endpoints, cookie design, hosted verification, follow-ups).
- [DEVELOPMENT.md](DEVELOPMENT.md) — environment, commands, migrations, testing, conventions.
- [ROADMAP.md](ROADMAP.md) — phases, acceptance criteria, backlog.
- [`context.md`](../context.md) — single-file agent/contributor quick context.
- ADRs: [0001 Modular monolith](adr/0001-modular-monolith.md) · [0002 PostgreSQL and SQLx](adr/0002-postgresql-and-sqlx.md) · [0003 UUIDv7](adr/0003-uuidv7-identifiers.md) · [0004 Auth tokens and WS tickets](adr/0004-auth-tokens-and-ws-tickets.md) · [0005 LiveKit and built-in TURN](adr/0005-livekit-and-builtin-turn.md) · [0006 Single-instance presence and event bus](adr/0006-single-instance-presence-event-bus.md) · [0007 Roles, invite registration, tombstone deletes](adr/0007-roles-invite-registration-tombstone-deletes.md) · [0008 Client strategy](adr/0008-client-strategy-pc-and-android.md)
