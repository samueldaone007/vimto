# Vimto — Roadmap

Vimto is built in phases. Each phase ships a coherent slice that is testable on its own and leaves the previous phase working. A phase is **complete** only when all of its acceptance criteria are met and CI is green.

**Legend:** ✅ Complete · 🟡 Backend complete; frontend pending · 🔜 Planned

## Phase overview

| Phase | Name | Status | Primary outcome |
| --- | --- | --- | --- |
| 0 | Foundations | ✅ Complete | Repository, modular-monolith workspace, API skeleton, dev Postgres, frontend shell, CI, docs/ADRs. |
| 1 | Auth & users | ✅ Complete | Invite-code registration, Argon2id logins, HS256 access JWT + rotating refresh tokens, profiles and `/users/me`, auth rate limits, desktop auth UI. |
| 2 | Communities & channels | ✅ Complete | Community and channel CRUD, roles, rotatable invite codes, permission tests, Cordial Press community workspace and settings. |
| 3 | Real-time core | 🟡 Backend complete; frontend pending | WebSocket gateway with tickets, in-process event bus, presence, `ready` snapshot. Desktop WS client/presence UI still pending. |
| 4 | Messaging | 🟡 Backend complete; frontend pending (next) | Send/list/edit/tombstone-delete messages, cursor pagination, read state, typing events, message fan-out. Chat UI still pending. |
| 5 | Friends & profiles | 🔜 Planned | Friend requests, accept/decline, blocks, user search, real-time friendship events. Backend work in progress (not yet available). |
| 6 | Voice channels | 🔜 Planned | Client WebRTC spike, LiveKit container/config, token minting, verified webhooks, participant list, desktop voice UI. |
| 7 | 1:1 calls & video | 🔜 Planned | Call state, WebSocket signaling, ring timeout, video grants over LiveKit. |
| 8 | Production hardening & deploy | 🔜 Planned | Production compose, Caddy, LiveKit public ports, backups + restore drill, monitoring, smoke/load test, runbook. |

---

## Phase 0 — Foundations ✅ Complete

**Delivered**

- Cargo workspace with the modular-monolith layout: `crates/common`, `crates/auth`, `crates/messaging`, `crates/presence`, `crates/communities`, `crates/voice`, and the composition root `server/api` (Axum 0.8, package `vimto-api`).
- Implemented endpoints: `GET /healthz` (liveness, no database) and `GET /readyz` (pings Postgres; `200` ready / `503` unavailable with a `{"status","database"}` body).
- Development Postgres 17 via `infrastructure/docker-compose.yml` (`postgres:17-alpine` on `127.0.0.1:5432`, database/user `vimto`), started with `docker compose --env-file .env -f infrastructure/docker-compose.yml up -d`.
- Root `.env.example` with the Phase 0 variables (`VIMTO_HOST`, `VIMTO_PORT`, `VIMTO_ENV`, `DATABASE_URL`, `POSTGRES_PASSWORD`, `VIMTO_CORS_ORIGINS`).
- Frontend shell in `apps/desktop` (Tauri 2 + React + TypeScript, Vite, pnpm; Vite on port 1420, `VITE_API_URL` default `http://127.0.0.1:8080`).
- CI (`.github/workflows/ci.yml`): Rust job (fmt check, clippy `-D warnings`, tests, build with a Postgres service) and frontend job (frozen-lockfile install, typecheck, build).
- Documentation: `README.md`, architecture, protocol, development guide, roadmap, and ADRs 0001–0008.

**Acceptance criteria**

- [x] Server boots: `cargo run -p vimto-api` starts and serves requests.
- [x] `GET /healthz` returns 200 without touching the database.
- [x] `GET /readyz` returns 200 when Postgres answers and 503 otherwise.
- [x] Development Postgres container starts healthy via the dev compose command.
- [x] CI workflow is green (Rust + frontend jobs).
- [x] `docs/` and ADRs are committed in the repository.

---

## Phase 1 — Auth & users ✅ Complete

**Delivered**

- `crates/auth` implemented: validation, Argon2id password hashing (`argon2` 0.5.3, default params, on `spawn_blocking`, dummy verification for unknown usernames), HS256 access JWTs (`jsonwebtoken` 9.3.1; claims `sub`, `iat`, `exp`, `iss="vimto"`, `jti`, `typ="access"`; leeway 0; default TTL 900 s, range 1–3600), opaque 32-byte base64url refresh tokens stored as SHA-256 (TTL default 30 days, range 1–365), rotation via `replaced_by` with full `family_id` revocation on reuse (reuse logs `warn!` with `user_id`/`family_id` only), profile updates. SQLx runtime queries (`query`/`query_as`), not macros.
- Migrations embedded via `sqlx::migrate!("../../migrations")` and applied automatically at API startup (failure exits nonzero): `20261221000001_create_auth_tables.sql` (`citext` extension, `users`, `refresh_tokens` with indexes on `user_id`/`family_id`) and `20261221000002_refresh_tokens_expires_at_idx.sql` (index on `refresh_tokens(expires_at)` for a future pruning job; pruning itself is deferred — no background workers in Phase 1).
- Endpoints: `POST /v1/auth/register` (`201 {user}`, `403 FORBIDDEN` invalid registration code, `409 CONFLICT` username taken), `POST /v1/auth/login`, `POST /v1/auth/refresh` (both return the token bundle including `user`; rotation copies `user_agent` to the replacement), `POST /v1/auth/logout` (`204`, idempotent, revokes only the caller's presented token — other login sessions stay active, and an already-rotated token is a no-op), `GET/PATCH /v1/users/me` (optional fields; explicit `null` clears only `avatar_url`/`bio`; `"display_name": null` behaves as omitted; unknown fields ignored), `GET /v1/users/{id}` (unknown id `404`, malformed UUID `400`). All `/v1/*` responses carry `Cache-Control: no-store`. Oversized bodies return `400 BAD_REQUEST` (pinned by a test). Login inputs over 32-byte username / 128-char password get the generic `401` before DB/Argon2 work.
- Config: `VIMTO_REGISTRATION_CODE` (required; trimmed + uppercased, constant-time compare), `VIMTO_JWT_SECRET` (required, ≥ 32 bytes), `VIMTO_ACCESS_TOKEN_TTL_SECS` (default 900, 1–3600), `VIMTO_REFRESH_TOKEN_TTL_DAYS` (default 30, 1–365), `VIMTO_CORS_ORIGINS` (dev default; mandatory when `VIMTO_ENV=production`). Fail-fast startup; `Config` `Debug` redacts secrets. `.env.example` updated with fake dev placeholders and comments.
- In-process sliding-window rate limiter behind a `RateLimiter` trait (`check`/`consume`/`record`), keyed from `ConnectInfo<SocketAddr>` (no `X-Forwarded-For` trust): register 5/hour/IP and refresh 60/5 min/IP consume on every request; login checks 10/5 min/IP + 5/5 min/normalized username before authentication and records **only failed logins** — successful logins don't consume slots, but an exhausted bucket still blocks correct credentials. `Retry-After` = seconds until the oldest recorded failure leaves the window, exposed via CORS. Limits are configurable on `Config` for tests.
- Frontend (`apps/desktop`): sign-in and invite-code registration ("Sign in" / "Create account"; registration code input auto-uppercases), automatic sign-in after registration (fallback: Sign in with username prefilled and a banner), authenticated Phase 1 placeholder with profile editor and Sign out, session restore via refresh token stored in the OS keychain through Tauri `keyring` commands (`com.vimto.desktop` / `vimto-refresh-token`), access token in memory, in-memory fallback for browser dev.
- Tests at Phase 1 completion: 78 passing — 25 `vimto-api` unit, 24 auth integration, 5 health integration, 20 `vimto-auth` unit, 4 `vimto-common` unit. (Workspace total after Phase 4 backend: 140.)
- **Deferred:** `POST /v1/auth/ws-ticket` moved to Phase 3 (no WS tickets exist yet). Deferred hardening (Phase 8/later): trusted-proxy client-IP handling + IPv6 `/64` rate-limit keying behind Caddy, refresh-token pruning job, post-logout access-token residual window (≤ access TTL). Not in scope for v1: password reset, email, account lockout.

**Acceptance criteria**

- [x] Register → login → refresh → old refresh token is rejected → logout revokes the session. (Covered by the auth integration tests. Registration returns only the user; the desktop client signs in automatically via login, falling back to a prefilled Sign in form with a banner if that fails.)
- [x] Duplicate username (including different casing) is rejected — username trimmed/lowercased into `citext`, `409 CONFLICT` "Username is already taken".
- [x] Login is rate-limited — failed logins are counted per IP and per normalized username (successful logins don't consume slots, and an exhausted bucket still blocks); attempts over the limit return `429 TOO_MANY_REQUESTS` with `Retry-After`.
- [x] No plaintext tokens are stored in the database — refresh tokens are stored only as SHA-256 hashes (`token_hash bytea UNIQUE`); access tokens are stateless JWTs. (WS tickets are deferred to Phase 3 and will be in-memory only.)

---

## Phase 2 — Communities & channels ✅ Complete (backend + desktop UI)

**Delivered — backend**

- Migration `migrations/20261221000003_create_communities_tables.sql`: `communities` (name 1–64, description ≤ 512, `icon_url` ≤ 512 `http(s)`, `owner_id` FK → `users` CASCADE, unique 8-char `invite_code` from `ABCDEFGHJKMNPQRSTUVWXYZ23456789` with no `I`/`L`/`O`/`0`/`1`, timestamps), `community_members` (PK `(community_id, user_id)`, role `owner|admin|member`, partial unique index enforcing one owner per community), `channels` (`name` citext, `topic` ≤ 256, `kind` `text|voice`, `position` 0–1000, `UNIQUE (community_id, name)`).
- `crates/communities` implemented: validation, role rules, invite codes, services with SQLx queries.
- Endpoints (final contracts in [PROTOCOL.md §5.3](PROTOCOL.md#53-communities-members-and-channels-implemented-phase-2)): create (creator `owner`; atomically creates default channels `general` text pos 0 and `lounge` voice pos 0), list (`joined_at` ASC), get/patch/delete (delete `204`, owner only), join by invite code (trimmed + uppercased; `join:ip` 10/5 min/IP; unknown code → `404` "Invalid invite code"; already a member → `409` "Already a member"), invite rotate (owner/admin; old code immediately invalid), members list (`{ user: PublicUser, role, joined_at }`), role PATCH (`role: "owner"` on another member = ownership transfer: target owner, previous owner admin; admin may set admin/member on non-owner targets only and cannot touch the owner or own role → `403`; owner self-change → `400`; same-role no-op `200`), member DELETE (`204`; self-leave for admin/member; owner cannot leave → `400` "Owner cannot leave; transfer ownership or delete the community"; owner kicks admin/member, admin kicks members only → `403` otherwise; non-member target → `404`), channels list (text then voice, `position`, `created_at`, `id`) and create/update/delete (owner/admin; name trimmed + lowercased 1–32 `[a-z0-9_-]`; default position max + 1 in kind; duplicate name case-insensitive → `409`).
- Visibility/authorization: non-members on community-scoped routes get `404` (existence hidden); members lacking a role get `403`; `invite_code` is present only for owner/admin (`null` for members); malformed UUID → `400`. `Community` and `Channel` DTOs as in PROTOCOL §5.3.
- Tests: `server/api/tests/communities.rs` (10 integration tests) and `crates/communities` unit tests (9).

**Delivered — desktop UI (`apps/desktop`)**

- Cordial Press three-pane workspace: on desktop ≥ 1024 px a 72 px numbered community spine, 240 px channel index, and a content area with a `CHANNEL 01 · TEXT` masthead; on compact widths (< 1024 px) a single-pane stack Communities → Channels → Content with 44 px targets.
- Create and join dialogs; community settings tabs **General / Invites / Members / Channels** — rename/description/icon, invite code Copy + Rotate, member role actions following the server rules with typed-username confirmation for Transfer ownership and typed-name confirmation for Leave/Delete, channel create/edit/delete.
- Profile moved into a Profile dialog opened from the avatar menu; health colophon.
- Text channels show a Phase 4 placeholder; voice channels show an honest "arrives in a later phase" placeholder (no fake composer, Join button, or mic). A `409` already-member join response refreshes the list and offers "Close and view list".
- **Still pending:** messaging UI (Phase 4 frontend, next) and voice UI (Phase 6).

**Acceptance criteria** (community invite codes are separate from the Phase 1 platform registration code)

- [x] Non-members receive `404 NOT_FOUND` on community and channel routes (existence hidden); members lacking the required role receive `403 FORBIDDEN`.
- [x] Joining a community with a valid invite code works; rotated/old codes are rejected.
- [x] Owner/admin-only mutations (channels, invite rotate, member management, community delete/transfer) are enforced for every route, including the admin and ownership-transfer edge cases.
- [x] Deleting a channel removes it from listings.

---

## Phase 3 — Real-time core 🟡 Backend complete; desktop frontend pending

**Delivered — backend**

- `crates/presence` implements the in-process `TicketStore`, `PresenceStore`, and `EventBus` behind traits (single-instance); `server/api/src/realtime.rs` and `routes/ws.rs` provide the gateway and fan-out; protocol types in `crates/common/src/protocol.rs` are authoritative.
- `POST /v1/auth/ws-ticket` (Bearer; `ws_ticket:user` 30/5 min/user, consume-on-request) → `200 { ticket, expires_in }`. Tickets are 32 random bytes base64url without padding; only the SHA-256 hash is kept in memory; single-use atomic consume; TTL default 60 s via `VIMTO_WS_TICKET_TTL_SECS` (bounds 5–300); at most 20 live tickets per user (oldest evicted).
- `GET /v1/ws?ticket=<ticket>`: missing/blank/unknown/expired/reused tickets → HTTP `401 UNAUTHORIZED` JSON envelope (no upgrade). If an `Origin` header is present it must match `VIMTO_CORS_ORIGINS` (ASCII case-insensitive) or the request is rejected with `401` without consuming the ticket; an absent `Origin` is allowed (native clients/tests). On success: upgrade, consume ticket, send `ready`, fan out presence.
- `ready` payload: `{ user: PublicUser, communities: [{ community: Community, channels: [Channel] }], online_user_ids: [Uuid], read_state: [ChannelRead] }` — communities `joined_at` ASC, channels in REST order, `online_user_ids` = sorted online users sharing ≥ 1 community with the caller plus the caller, `read_state` = caller's `channel_reads` rows ordered `channel_id` ASC (may be empty).
- Events implemented (server → client): `presence.updated { user_id, status: "online"|"offline" }`, `channel.created|updated { channel }`, `channel.deleted { id, community_id }`, `community.member.joined { community_id, user_id, role, joined_at }`, `community.member.updated { community_id, user_id, role }`, `community.member.removed { community_id, user_id }`, `community.updated { community_id }`, `community.deleted { community_id }`, plus the Phase 4 message/typing events. Phase 2 mutations fan out after commit (best effort): community create → `community.member.joined` to creator; join → joined to all current members; leave/kick → removed to remaining members + removed user; role change → updated to target; ownership transfer → two updated events (old owner admin, target owner); community PATCH → `community.updated`; community DELETE → `community.deleted`; channel create/update/delete → `channel.*`; invite rotation emits no event; same-role no-op emits nothing.
- Presence semantics: first connection publishes `online` to all co-members (recipients include the user's own id, so their other connections learn; the newly connected socket itself gets no self `online`); last connection close starts a grace window (`VIMTO_PRESENCE_GRACE_SECS`, default 30 s, bounds 1–300) during which the user stays online; reconnecting inside grace cancels the offline transition with no extra events; after grace `offline` is published to co-members (incl. own id). Multiple connections per user supported.
- Connection health: server Ping every 25 s; no inbound frame for 75 s closes the socket; event-bus capacity 1024, slow consumer (`Lagged`) socket closed (client reconnects for a fresh `ready`). Unknown client commands, unsupported `v`, and bad JSON are ignored.
- Tests: `server/api/tests/ws.rs` (11 integration tests), `crates/presence` (11 unit tests).

**Acceptance criteria**

- [x] Two WS clients connect and each receives a `ready` snapshot.
- [x] Connect/disconnect emits `presence.updated` within the grace window.
- [x] Invalid, expired, and reused tickets are rejected at upgrade.
- [x] Reconnecting replays a fresh `ready` snapshot.
- [ ] Desktop WebSocket client and presence UI (pending frontend work; the backend protocol is ready).

---

## Phase 4 — Messaging 🟡 Backend complete; chat UI pending (next)

**Delivered — backend**

- Migration `migrations/20261221000004_create_messages_tables.sql`: `messages` (`id` UUIDv7, `channel_id` FK → `channels` CASCADE, `author_id` FK → `users` CASCADE, `content`, `created_at`, `edited_at`, `deleted_at`; index `(channel_id, id DESC)`) and `channel_reads` (`user_id`, `channel_id`, `last_read_message_id` FK → `messages` CASCADE, `updated_at`; PK `(user_id, channel_id)`).
- `crates/messaging` implemented (validation, services, cursor pagination, read state, typing coalescing).
- Endpoints (final contracts in [PROTOCOL.md §5.4](PROTOCOL.md#54-messages-and-read-state-implemented-phase-4)): `POST /v1/channels/{id}/messages` `{content}` → `201 {message}` (text channels, members only; non-empty after trim, ≤ 4000 Unicode chars, stored raw; `message_send:user` 60/min/user); `GET /v1/channels/{id}/messages?before=<uuid>&limit=` → `{messages, next_before}` (`limit` 1–100, default 50; newest-first by `id` DESC; `before` strictly older; `limit + 1` fetch; tombstones included with `content: null`); `PATCH /v1/messages/{id}` `{content}` → `200 {message}` (author or community owner/admin; plain member editing others `403`; non-member `404`; tombstoned `409` "Message has been deleted"; sets `edited_at`); `DELETE /v1/messages/{id}` → `200 {message}` tombstone (author or owner/admin; `deleted_at` set, DB content `''`, API `content: null`; idempotent `200` no-op after first delete with no event); `POST /v1/channels/{id}/read` `{last_read_message_id}` → `200 {read: {channel_id, last_read_message_id, updated_at}}` (member + text channel; message must exist in that channel else `400` "Invalid message reference"; forward-only upsert by UUID order; older/equal returns the existing row unchanged).
- `Message = { id, channel_id, author_id, author: PublicUser, content: string|null, created_at, edited_at|null, deleted_at|null }`. Voice channel on message/read routes → `400` "Channel is not a text channel" for members (non-members `404`).
- Events: `message.created`/`message.updated { message }` to all community members (including the sender's own connections); `message.deleted { id, channel_id, deleted_at }`; `typing.started { channel_id, user_id }` to community members excluding the sender (all sender connections). Client command `typing.start { channel_id }` validated (member of a text channel), coalesced per `(user, channel)` to ≤ 1 broadcast per 3 s default (`Config.typing_coalesce_window`, no env var, test-overridable); invalid/non-member/voice/unknown silently ignored.
- Tests: `server/api/tests/messages.rs` (7 integration tests), `crates/messaging` unit tests (3). Workspace total at the Phase 4 backend milestone: **140 passing** (29 `vimto-api` unit, 24 auth, 10 communities, 5 health, 7 messages, 11 ws integration, 20 `vimto-auth` unit, 11 `vimto-common` unit, 9 `vimto-communities` unit, 3 `vimto-messaging` unit, 11 `vimto-presence` unit).

**Acceptance criteria**

- [x] A message sent by A appears live for B (`message.created` fan-out to community members, covered by the WS tests).
- [x] Cursor pagination across a channel has no gaps or duplicates.
- [x] A non-member cannot read or post messages.
- [x] Only the author or a community admin/owner can edit or delete a message; deletion is a tombstone rendered as "message deleted".
- [ ] Desktop chat UI: message history, composer, edit/delete, read markers, typing indicator (pending — Phase 4 frontend is next).

---

## Phase 5 — Friends & profiles 🔜 Planned

**Status:** planned — backend work (friends, blocks, user search) is in progress and **not yet available**; no Phase 5 endpoints or events are live.

**Scope:** friend requests (`GET/POST /v1/friends/requests`, accept/decline), friends list, remove friend, blocks (`PUT/DELETE /v1/blocks/{user_id}`), user search (`GET /v1/users?query=`), canonical `friendships` with `user_a < user_b`, WS events (`friend.request.created`, `friendship.created`, `friendship.removed`), authorization rules used later for DMs/calls.

**Acceptance criteria**

- [ ] Duplicate and reverse friend requests are rejected.
- [ ] A blocked user's call attempt is rejected with `403`.
- [ ] Both sides receive friendship events over WS.

---

## Phase 6 — Voice channels 🔜 Planned

**Scope:** **client WebRTC spike first** (mic/camera in the Tauri shell on Windows and Android, including Tauri Android runtime permissions; Capacitor is the fallback shell), LiveKit container/config, token minting via `livekit-api` (TTL ~10 min, room `ch:{channel_id}`, microphone source, `canPublishSources`), `POST /v1/channels/{id}/voice/join`, `GET /v1/channels/{id}/voice/participants`, JWT-verified `POST /internal/livekit/webhook` updating the in-memory voice map and emitting `voice.state.updated`, channel delete ends the room, desktop voice UI (mic only after explicit Join; mute/deafen client-side).

**Acceptance criteria**

- [ ] The Phase 6 WebRTC spike is signed off (or the Capacitor fallback is adopted) before call UI work starts.
- [ ] Two clients on different networks hear each other in a voice channel.
- [ ] The microphone prompt appears only after the user clicks Join (never on app open).
- [ ] Deleting a voice channel empties its LiveKit room.
- [ ] A test proves the LiveKit webhook signature is verified (forged requests are rejected).

---

## Phase 7 — 1:1 calls & video 🔜 Planned

**Scope:** call state machine in the API, `POST /v1/calls`, accept/decline/cancel, WS signaling (`call.ring`, `call.accepted`, `call.declined`, `call.ended`), ~30 s ring timeout, LiveKit room `call:{call_id}`, callee receives a token only after accepting, camera grant when the video flag is set, busy/blocked/non-friend rejections.

**Acceptance criteria**

- [ ] Caller rings → callee accepts → both join the LiveKit room with video.
- [ ] Decline, cancel, and timeout all emit `call.ended`.
- [ ] Blocked and non-friend callers are rejected.
- [ ] Calling a user who is already in a call is rejected as busy.

---

## Phase 8 — Production hardening & deploy 🔜 Planned

**Scope:** production Docker Compose (`api`, `postgres`, `livekit`, `caddy`), Caddyfile for HTTPS/WSS and `livekit.<domain>`, LiveKit public ports (`7881/tcp`, `50000–50100/udp` direct on the VPS firewall; `7880/tcp` internal behind Caddy), built-in TURN, daily automated offsite backups (`pg_dump`) + tested restore, structured `tracing` and monitoring/alerts, smoke and load testing, deployment runbook.

**Acceptance criteria**

- [ ] Restore-from-backup into a fresh Postgres volume succeeds and is documented.
- [ ] A clean-VPS deployment following the README/runbook works end to end.
- [ ] Container health checks pass (`/healthz`, `/readyz`).
- [ ] A 20-virtual-user smoke test has been run and its p95 latency recorded.
- [ ] No secrets are present in Git.

---

## Next-phase backlog (after v1)

Items intentionally deferred, in rough priority order:

- **Screen sharing** — LiveKit supports it; add publish sources and UI after calls are stable.
- **File sharing / attachments** — deferred schema (`attachments`); needs storage design and limits.
- **Group video** — more than two participants in a video call.
- **Push notifications** — needed for reliable ringing/notifications when the Android app is backgrounded.
- **Redis when needed** — swap the in-process `EventBus`, `PresenceStore`, `TicketStore`, and rate limiter for Redis adapters only when measurements justify scaling beyond one API instance.
- **Deferred schema conveniences** — multi-use/expiring community invites (`community_invites`), reactions.

## Out of scope for v1

- Screen sharing
- File sharing (attachments)
- Group video calls
- Redis / external broker or cache
- Message search
- Push notifications
- Horizontal scaling (multiple API replicas)
- Linux desktop client
- Password reset / email delivery / account lockout (no email addresses are collected)

## Status reporting

Each phase update should state: phase status, which acceptance criteria are met, any deferred or changed criteria (with an updated ADR if a decision changed), and the next phase's readiness. Keep this file and [PROTOCOL.md](PROTOCOL.md)/[ARCHITECTURE.md](ARCHITECTURE.md) accurate as phases land.
