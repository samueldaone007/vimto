# Vimto — Roadmap

Vimto is built in phases. Each phase ships a coherent slice that is testable on its own and leaves the previous phase working. A phase is **complete** only when all of its acceptance criteria are met and CI is green.

**Legend:** ✅ Complete (all locally verifiable work done) · 🟡 Delivered/deployed; hardening or real-world verification pending · 🔜 Planned. Items marked **unverified — needs a human** require real devices/audio or further live checks and are not claimed as done.

## Phase overview

| Phase | Name | Status | Primary outcome |
| --- | --- | --- | --- |
| 0 | Foundations | ✅ Complete | Repository, modular-monolith workspace, API skeleton, dev Postgres, frontend shell, CI, docs/ADRs. |
| 1 | Auth & users | ✅ Complete | Invite-code registration, Argon2id logins, HS256 access JWT + rotating refresh tokens, profiles and `/users/me`, auth rate limits, desktop auth UI. |
| 2 | Communities & channels | ✅ Complete | Community and channel CRUD, roles, rotatable invite codes, permission tests, Modern Cordial community workspace and settings. |
| 3 | Real-time core | ✅ Complete | WebSocket gateway with tickets, in-process event bus, presence, `ready` snapshot; desktop realtime client, presence indicators, connection status. |
| 4 | Messaging | ✅ Complete | Send/list/edit/tombstone-delete messages, cursor pagination, read state, typing events, message fan-out; desktop chat stream and composer. |
| 5 | Friends & profiles | ✅ Complete | Friend requests, accept/decline, blocks (+ block list), user search, friendship WS events; desktop Friends view (sidebar filters People / Online / Requests / Blocked). |
| 6 | Voice channels | ✅ Complete | LiveKit token minting, verified webhooks, in-memory participant state, voice events, dev LiveKit stack (webhook enabled by default), production templates, and the desktop voice UI (Join voice / Switch here, Mute/Deafen/Leave voice, roster-first ON AIR view + sidebar On Air card, compact mini-bar, live roster). Real audio was exercised by the owner + friend live test on the hosted deployment (real devices/networks); clean-VPS Caddy deployment and physical Android/Tauri checks remain unverified. |
| 7 | 1:1 calls & video | ✅ Complete | Backend + desktop call UI: in-memory call state, WS signaling, ring timeout, mic or mic+camera grants over LiveKit; Call / Video call on friends, incoming/outgoing/active/reconnecting overlays, Mute/Camera/End call. Real media was exercised by the owner + friend live test on the hosted deployment (real devices/networks), which completed end-to-end; no separate quality metrics were recorded. Physical Android/Tauri checks and some live UI waits remain unverified. |
| 8 | Production hardening & deploy | 🟡 Live hosted deployment; hardening + verification pending | Live on 38.86.78.92 (`vimto.duckdns.org`): host nginx + Let's Encrypt, GHCR API image, Postgres/LiveKit/backup containers, HttpOnly-cookie web sessions, installable PWA (manifest + app-shell service worker, Meet V icons), daily backups writing. Verified: browser reload E2E of cookie sessions, PWA hosted E2E 22/22, and owner + friend live test on hosted real devices. Caddy-based clean-VPS templates + runbook also exist. Remaining: real-device PWA install checks, backup restore drill, 20-VU load test, trusted-proxy IPs, host-nginx template, TURN/TLS 443, physical Android/Tauri checks, clean-VPS Caddy deploy; Web Push for installed PWAs is a follow-up. |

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
- Frontend (`apps/desktop`): invite-code registration and sign-in (**Sign In** / **Create Account** segmented tabs; **Registration code** input auto-uppercases), automatic sign-in after registration (fallback: Sign In with username prefilled and a banner), authenticated Phase 1 placeholder with profile editor and Sign out, session restore via refresh token stored in the OS keychain through Tauri `keyring` commands (`com.vimto.desktop` / `vimto-refresh-token`), access token in memory, in-memory fallback for browser dev.
- Tests at Phase 1 completion: 78 passing — 25 `vimto-api` unit, 24 auth integration, 5 health integration, 20 `vimto-auth` unit, 4 `vimto-common` unit. (Workspace total after Phase 4 backend: 140.)
- **Deferred:** `POST /v1/auth/ws-ticket` moved to Phase 3 (no WS tickets exist yet). Deferred hardening (Phase 8/later): trusted-proxy client-IP handling + IPv6 `/64` rate-limit keying behind Caddy, refresh-token pruning job, post-logout access-token residual window (≤ access TTL). Not in scope for v1: password reset, email, account lockout.

**Acceptance criteria**

- [x] Register → login → refresh → old refresh token is rejected → logout revokes the session. (Covered by the auth integration tests. Registration returns only the user; the desktop client signs in automatically via login, falling back to a prefilled Sign In form with a banner if that fails.)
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

- Community workspace and settings (originally a three-pane layout; now the **Vimto — Modern Cordial** single 256 px sidebar + centered stream, with compact/mobile drawer and 44 px touch targets).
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

## Phase 3 — Real-time core ✅ Complete (backend + desktop UI)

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
- [x] Desktop WebSocket client and presence UI — `lib/realtime.ts` + `RealtimeProvider` (ticket auth via single-flight refresh, `ws(s)://…/v1/ws?ticket=`, exponential backoff with jitter, fresh ticket per attempt, `ready` reconciliation, generation guards, reconnect on `online`/visibility), presence on member rows, `ConnectionStatus`/`ConnectionBanner`, unread markers. Verified by the 33/33 headless-Edge CDP E2E against the live API (`docs/reports/phase-3-4.md`).

---

## Phase 4 — Messaging ✅ Complete (backend + desktop UI)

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
- [x] Desktop chat UI — Modern Cordial centered stream (no bubbles): newest 50 + Load older with scroll anchoring, date dividers, author grouping, edited marker, tombstone rows, inline edit, Delete confirm, 4000-character counter, per-channel drafts kept on error, 429 countdown, typing throttle/indicator, unread markers and "New messages" jump, reconnect refresh on `ready`, compact layout (restyled by the Modern Cordial redesign). Verified by the 33/33 headless-Edge CDP E2E against the live API (`docs/reports/phase-3-4.md`).

---

## Phase 5 — Friends & profiles ✅ Complete (backend + desktop UI)

**Delivered — backend**

- Migration `migrations/20261221000005_create_friendship_tables.sql`: `friendships` (`id`, canonical `user_a < user_b`, `requested_by`, status `pending|accepted|declined`, timestamps; `UNIQUE (user_a, user_b)`) and `user_blocks` (`blocker_id`, `blocked_id`, `created_at`; primary key on the pair, no self-blocks).
- `crates/auth/src/social.rs` (`SocialService`), `server/api/src/routes/social.rs`, DTOs in `crates/common/src/friends.rs`:
  - `POST /v1/friends/requests {user_id}` → `201 {request}` (self 400; unknown 404; blocked either direction 403 "Cannot send a friend request to this user"; duplicate outgoing 409 "Friend request already sent"; reverse pending 409 "This user already sent you a friend request"; accepted 409 "Already friends"; a declined row is re-opened in place with the same `id`/`created_at`; rate limit `friend_request:user` 20/h/user).
  - `GET /v1/friends` → `{friends}` (accepted, `username` ASC); `GET /v1/friends/requests` → `{incoming, outgoing}` (pending only, `created_at` DESC).
  - `POST /v1/friends/requests/{id}/accept` → `200 {friend}` (recipient only; requester 403; non-participant/unknown 404; non-pending 409 "Friend request is no longer pending"; blocked 403 "Cannot accept this request"); `POST …/decline` → `204` (same rules).
  - `DELETE /v1/friends/{user_id}` → `204` (accepted only, else 404).
  - `PUT /v1/blocks/{user_id}` → `204` (idempotent; inserts the block and atomically deletes any friendship row between the pair, emitting `friendship.removed` only if a row existed); `DELETE /v1/blocks/{user_id}` → `204` (idempotent, restores nothing); `GET /v1/blocks` → `200 {blocks: PublicUser[]}` (caller's own blocks, `username` ASC, no pagination; added after a frontend request).
  - `GET /v1/users?query=` → `{users}` (ILIKE substring on username/display name with `%`, `_`, `\` matched literally; excludes self and anyone blocked either way; max 20; prefix matches first then `username` ASC; blank or > 64 chars → 400; rate limit `user_search:user` 60/min/user).
- Pair mutations are serialized with `pg_advisory_xact_lock` on the canonical pair, so concurrent A→B and B→A requests yield one `201` and one `409`.
- WS events: `friend.request.created` (recipient's connections only), `friendship.created` and `friendship.removed` (both users' connections).
- Tests: `server/api/tests/friends.rs` (11 integration tests) plus social unit tests in `vimto-auth` (25 unit tests in the crate in total).

**Delivered — desktop UI (`apps/desktop/src/features/friends/*`, `friends-api.ts`, `friends.css`, `PresenceIndicator`)**

- Friends view (Phase 5; now the Modern Cordial shell's Friends view with sidebar filters People / Online / Requests / Blocked, add-by-username card, pending-request badge, and compact/mobile layout).
- Tabs **Friends / Requests / Blocked**; debounced add-friend search (300 ms, Enter to submit, abortable, relationship-aware rows, inline mapped errors, 429 countdown); Accept / Decline; Remove friend and Block with confirmations; blocked list with Unblock.
- Presence text + dot (Online / Offline / Unknown when realtime is disconnected).
- Live handling: `friend.request.created` shows a toast + badge (5 s id dedupe); `friendship.*` triggers a silent refetch; the view refetches on every `ready` reconnect. No fake call/DM buttons existed in Phase 5 (the **Call** / **Video call** buttons arrived with Phase 7); outgoing requests show "Pending" only (there is no cancel-outgoing endpoint).

**Verification notes:** backend flows (search, request, incoming, accept, friends, block, blocks list, blocked-request 403, unblock) were verified live by the lead against the running API. Frontend E2E: 18/18 real 404-fallback checks plus 29/29 mocked-contract CDP checks passed. The first UI E2E used a contract mock because the preview API lagged behind the backend; the real-API Friends UI re-run status is tracked in `docs/reports/phase-5.md`.

**Acceptance criteria**

- [x] Duplicate and reverse friend requests are rejected (`UNIQUE (user_a, user_b)` + `409` rules; concurrent A↔B requests resolve to one `201` and one `409`).
- [x] A blocked user's call attempt is rejected with `403` — enforced by the Phase 7 call backend: `POST /v1/calls` returns `403 "You can only call friends"` when the pair is not accepted friends or a block exists in either direction (covered by `server/api/tests/calls.rs`). Phase 5 itself also enforces blocks on friend requests/accept (`403`), deletes friendship rows on block, and hides blocked users from search.
- [x] Both sides receive friendship events over WS (`friend.request.created` to the recipient; `friendship.created` / `friendship.removed` to both users).

---

## Phase 6 — Voice channels ✅ Complete (backend + dev infrastructure + templates + desktop voice UI)

**Delivered — backend**

- No new migration: voice participant state is in memory (`VoiceStateStore` in `crates/voice`), not persisted.
- Config/env (all required at API startup since Phase 6): `LIVEKIT_URL` (public `ws://`/`wss://` URL returned to clients), `LIVEKIT_API_KEY`, `LIVEKIT_API_SECRET` (≥ 32 chars); optional `VIMTO_VOICE_TOKEN_TTL_SECS` (default 600, bounds 30–3600). Dev values (`ws://127.0.0.1:7880`, `devkey`, `vimto_dev_livekit_secret_0123456789abcdef`) are in `.env.example` and match `infrastructure/livekit/livekit.dev.yaml`.
- Token minting: manual HS256 LiveKit JWTs (`jsonwebtoken` 9) — `iss` = API key, `sub` = user UUID, `name` = display name, `nbf`/`exp`, `metadata` `{"user_id": ...}`, `video` grants `{ roomJoin, room: "ch:<channel_id>", canPublish, canSubscribe, canPublishData, canPublishSources: ["microphone"] }` (voice channels only; microphone only). `livekit-api` 0.12.3 (`services` + `rustls-tls-webpki-roots`, default features off) is used only for `RoomClient::delete_room` behind a `MediaAdmin` trait (mocked in tests); admin-API failures are logged and never fail the REST request.
- `crates/voice` (`token.rs`, `state.rs`, `webhook.rs`, `media.rs`) and `server/api/src/routes/voice.rs`:
  - `POST /v1/channels/{id}/voice/join` (Bearer; member; voice channel) → `200 VoiceJoinResponse { url, token, room_name: "ch:<id>", expires_at, expires_in }`; rate limit `voice_join:user` 30/5 min/user; text channel → 400 "Channel is not a voice channel"; non-member/unknown → 404.
  - `GET /v1/channels/{id}/voice/participants` → `200 {participants: [VoiceParticipant]}` (`{ identity, user_id: Uuid|null, name, joined_at }`, ordered `joined_at` ASC, `identity` ASC).
  - `POST /internal/livekit/webhook` (not under `/v1`, no Bearer): verifies the LiveKit-signed HS256 JWT with `LIVEKIT_API_SECRET`, requires `iss` == `LIVEKIT_API_KEY` and a non-expired token (`401` envelope otherwise); handles `participant_joined`, `participant_left`, `room_finished` for rooms `ch:<uuid>`; ignores other rooms (`call:…`, malformed), unknown events, and unknown channels; returns `200 {"received": true}`.
- WS: `voice.state.updated { channel_id, participants }` is published to the channel's community members on verified webhook state changes (best effort); `ready` now includes `voice_states: [VoiceState]` (the caller's communities' voice channels that currently have participants; may be empty).
- Channel delete: deleting a voice channel best-effort calls `delete_room("ch:<id>")` and clears its voice state.

**Delivered — desktop voice UI (`apps/desktop/src/features/voice/*`, `src/lib/voice.ts`, `src/styles/voice.css`; `livekit-client` 2.26.3)**

- Explicit consent flow: **Join voice** / **Switch here** → fetch token → connect to LiveKit → enable the microphone only after that click (verified 0 `getUserMedia` calls before Join). State machine `idle → joining → connected ⇄ reconnecting` + `error`, with full teardown on failure.
- **Mute** and **Deafen** (Deafen mutes remote audio elements + own mic and restores the previous mute state on undeafen) and **Leave voice**. Automatic disconnect on logout/unmount, `channel.deleted`, missing channel on reconnect, `community.deleted`, and self `community.member.removed`.
- Roster-first ON AIR view with participant tiles/circular avatars and speaking rings, consent line, **Join voice** / **Switch here**, and carmine **Leave**; a sidebar **On Air** card when a voice room is active; compact fixed 44 px mini-bar + focus-trapped bottom sheet; voice channel rows show live participant counts and a speaking accent; the roster merges LiveKit participants with server `voice.state.updated` / `ready.voice_states` (Modern Cordial restyle; behavior unchanged).
- `livekit-client` adds ~1 MB to the JS bundle (no code-splitting yet). Labels follow the API contract; the On Air card lives in the sidebar (Modern Cordial shell).
- Verified: `pnpm typecheck` / `build` pass; headless Edge with fake-media flags against the real API + real dev LiveKit: **39/39** voice checks and **6/6** mic-permission checks; 18/18 real-API Friends E2E (including `GET /v1/blocks`).

**Delivered — development infrastructure**

- `infrastructure/docker-compose.yml` runs `postgres:17-alpine` plus `livekit/livekit-server:v1.14.1` (`vimto-dev-livekit`) with `infrastructure/livekit/livekit.dev.yaml`: loopback ports `127.0.0.1:7880`, `127.0.0.1:7881/tcp`, `127.0.0.1:50000-50100/udp`; healthcheck; no TURN in dev; **webhook enabled by default** (`api_key: devkey`, `urls: ["http://host.docker.internal:8080/internal/livekit/webhook"]`), with `extra_hosts: ["host.docker.internal:host-gateway"]` on the `livekit` service so Linux Docker Engine resolves the host name too. To disable delivery, remove/comment the `webhook:` block and recreate LiveKit. The container is healthy (`GET :7880/` → OK) and can reach the host API at `/healthz`; delivery of real LiveKit room events to the webhook was **not** triggered or observed in the infra check. The dev compose command starts both services.

**Delivered — production templates (Phase 8; validated locally only — NOT deployed or verified on a VPS)**

- `infrastructure/docker-compose.prod.yml` (project `vimto`: services `api`, `postgres`, `livekit`, `caddy`, `backup`; pinned `livekit/livekit-server:v1.14.1`, `caddy:2.11.9-alpine`, `postgres:17-alpine`; passes all optional tuning envs through to `api` with defaults — access/refresh TTLs, WS ticket TTL, presence grace, voice/call token TTL, call ring timeout, `RUST_LOG`), `infrastructure/docker/api.Dockerfile` (multi-stage `rust:1.98.1-bookworm` → `debian:bookworm-slim`, non-root; `docker build --check` passed; full build not yet run), `infrastructure/caddy/Caddyfile` (`api.<domain>` → `api:8080`, `livekit.<domain>` → `livekit:7880`; `caddy validate` passed; env placeholders `API_DOMAIN`, `LIVEKIT_DOMAIN`, `ACME_EMAIL`), `infrastructure/livekit/livekit.yaml` (single-node, no Redis; placeholders for TURN domain, webhook key and URL; schema-checked in a disposable container), `scripts/backup-postgres.sh` and `scripts/restore-postgres.sh` (syntax-checked, not run). Production env placeholders (`LIVEKIT_URL=wss://livekit.<domain>`, `LIVEKIT_*`, `API_DOMAIN`, `LIVEKIT_DOMAIN`, `ACME_EMAIL`, optional TTL/timeout overrides, `RUST_LOG`, `BACKUP_RETENTION_DAYS`, `BACKUP_INTERVAL_SECONDS`, `BACKUP_REMOTE`) are documented in `infrastructure/README.md`.
- Ports/firewall: public TCP `80/443` (Caddy); LiveKit signaling `7880/tcp` only via Caddy at `livekit.<domain>`; direct on the host/firewall: `7881/tcp` (ICE/TCP), `3478/udp` (built-in TURN over UDP + STUN), `50000–50100/udp` (media). **TURN/TLS on 443 is intentionally disabled** (stock Caddy cannot L4-route, and LiveKit v1.14.1 advertises `turns:…:443` whenever `tls_port > 0`); the `caddy-l4` approach and certificate/domain needs are documented in `infrastructure/README.md`. No separate coturn.
- Tests at this milestone: **181 passing** — 29 `vimto-api` unit, 24 auth, 10 communities, 11 friends, 5 health, 7 messages, 7 voice integration, 11 ws, 25 `vimto-auth` unit, 11 `vimto-common` unit, 9 `vimto-communities` unit, 3 `vimto-messaging` unit, 11 `vimto-presence` unit, 18 `vimto-voice` unit. (After the Phase 7 backend: **202 passing** — adds 12 call integration tests and extends `vimto-voice` unit tests to 27.)

**Not verified locally / remaining follow-ups:** physical Android device mic/touch and the Tauri-shell WebRTC/Android spike; delivery of real LiveKit room events to the dev-container webhook was not separately observed in the infra check (config enabled and host API reachable; the owner + friend live test on the hosted deployment with real devices/networks exercised real media over the hosted LiveKit end-to-end, with no separate quality/webhook metrics recorded); for the clean-VPS Caddy template: real VPS deploy, DNS, firewall rules, ACME certificates, TURN/TLS on 443, full API image build/run, Caddy→LiveKit WebSocket proxying, backup/restore execution, and real-network TURN paths. Known limitation: API rate limits key by TCP peer, so behind Caddy all clients share Caddy's IP until trusted-proxy support lands (same on the hosted host-nginx stack).

**Acceptance criteria**

- [x] A test proves the LiveKit webhook signature is verified (missing, forged, wrong-issuer, and expired JWTs are rejected with 401; `server/api/tests/voice.rs`).
- [x] Backend: token minting, participant list, `voice.state.updated` + `ready.voice_states`, and channel-delete room teardown (mocked `MediaAdmin`) are implemented and tested.
- [x] Desktop voice UI: Join voice / Switch here (microphone enabled only after the explicit click — verified 0 `getUserMedia` calls before Join; never on app open), Mute, Deafen, Leave voice, roster-first ON AIR view + sidebar On Air card (Modern Cordial restyle; behavior unchanged), compact mini-bar, live roster merging LiveKit with server state, and full teardown on failure/channel/community/removal — verified by the 39/39 voice checks and 6/6 mic-permission checks (headless Edge + fake media against the real API and dev LiveKit).
- [ ] Deleting a voice channel empties its LiveKit room against a real LiveKit instance (endpoint implemented with a mocked `MediaAdmin`; the UI's disconnect on `channel.deleted` is verified, but real room teardown has not been observed live).
- [x] Real microphone capture and audible playback/quality — exercised in practice by the owner + friend live test on the hosted deployment (real devices/networks), which completed end-to-end; no separate acoustic/quality metrics were recorded.
- [x] Two clients hear each other over the hosted deployment — exercised end-to-end by the owner + friend live test (real devices/networks); no separate per-channel/network metrics were recorded.
- [ ] WebRTC verification inside the Tauri shell (and the deferred Android/Tauri spike, with Capacitor as fallback) — pending.

---

## Phase 7 — 1:1 calls & video ✅ Complete (backend + desktop call UI)

**Delivered — backend**

- No migration: calls are ephemeral and live in memory (`CallRegistry` in `crates/voice/src/calls.rs`, mutex-guarded, single-instance). `state` is `ringing` or `accepted`; terminal calls are removed immediately, so any later operation returns `404 "Call not found"`.
- DTOs in `crates/common/src/call.rs`: `Call { id, caller_id, callee_id, video, state, created_at, accepted_at }`, `CallMedia { url, token, room_name: "call:<call_id>", expires_at, expires_in }` (debug output redacts `token`), `StartCallRequest { callee_id, video }`, `CallResponse { call, media }`.
- Config: `VIMTO_CALL_RING_TIMEOUT_SECS` (optional, default 30, bounds 5–120; `Config.call_ring_timeout`). Calls reuse `LIVEKIT_URL`/`LIVEKIT_API_KEY`/`LIVEKIT_API_SECRET` and `VIMTO_VOICE_TOKEN_TTL_SECS` (600 s default). New rate-limit bucket `call_create:user` = 30/5 min/user (consume-on-request on `POST /v1/calls`) → `429` + `Retry-After`.
- Code: `crates/voice/src/calls.rs` (`CallRegistry`), `crates/voice/src/token.rs` (`call_room_name`, `mint_call_token`), `crates/auth/src/social.rs` (`are_friends`, `is_blocked_between`), `server/api/src/routes/calls.rs`, `server/api/tests/calls.rs` (12 integration tests). WS protocol types in `crates/common/src/protocol.rs`; fan-out via `realtime.rs`.
- Endpoints (full rules in [PROTOCOL.md §5.6](PROTOCOL.md#56-11-calls-implemented--phase-7-backend)):
  - `POST /v1/calls { callee_id, video }` → `201 { call, media }` with the **caller's** token (room `call:<call_id>`); starts the ring timer and emits `call.ring` to the callee's connections only. Errors: self `400 "Cannot call yourself"`; unknown callee `404 "User not found"`; not accepted friends or blocked either way `403 "You can only call friends"`; caller busy `409 "You are already in a call"`; callee busy `409 "User is busy"`; `429` when rate-limited.
  - `POST /v1/calls/{id}/accept` (callee, ringing) → `200 { call (accepted, accepted_at set), media }` with the **callee's** token; the ring timer becomes a no-op; `call.accepted` to both participants. The callee never receives a token before accepting.
  - `POST /v1/calls/{id}/decline` (callee, ringing) → `204`; emits `call.declined` **then** `call.ended { reason: "declined" }` to both.
  - `POST /v1/calls/{id}/cancel` (caller, ringing) → `204`; emits `call.ended { reason: "cancelled" }`.
  - `POST /v1/calls/{id}/end` (either participant, accepted) → `204`; emits `call.ended { reason: "ended" }`.
  - Errors follow participant/unknown (`404 "Call not found"`) → role (`403`: "Only the callee can accept/decline this call", "Only the caller can cancel this call") → state (`409`: "Call is no longer ringing" for accept/decline/cancel on an accepted call; "Call has not been accepted" for `end` while ringing).
- Tokens: LiveKit JWT (HS256 with `LIVEKIT_API_SECRET`), `iss` = API key, `sub` = user UUID, `name` = display name, `metadata` = `{"call_id": "<id>"}`, room `call:<call_id>`, grants `roomJoin`/`canPublish`/`canSubscribe`/`canPublishData` true, `canPublishSources` = `["microphone"]` for audio calls or `["microphone","camera"]` for video calls; TTL = `VIMTO_VOICE_TOKEN_TTL_SECS`.
- Ring timeout: the timer starts on create and sleeps `call_ring_timeout`; if the call is still ringing it is removed, `call.ended { call_id, reason: "timeout" }` goes to both participants, and room `call:<call_id>` is deleted (best effort). After accept the timer is a no-op (no timeout event).
- Room cleanup: best-effort `MediaAdmin::delete_room("call:<call_id>")` on decline/cancel/end/timeout only (not on create or accept); failures are logged and never affect the REST response.
- Busy = any ringing or accepted call for that user; both participants stay busy until the call is declined, cancelled, ended, or times out.
- WS events: `call.ring { call_id, caller_id, callee_id, video }` (callee's connections only), `call.accepted { call_id }`, `call.declined { call_id }`, `call.ended { call_id, reason }` with lowercase `declined | cancelled | timeout | ended` (both participants' connections; outsiders receive nothing).
- Tests: workspace total **202 passing** (was 181) — 12 new call integration tests plus extended `vimto-voice` unit tests (registry state machine, call token claims for audio vs. video, cleanup); the calls suite was run twice with no flakes.

**Delivered — desktop call UI (`apps/desktop/src/features/calls/*`, `src/lib/calls-api.ts`, `src/styles/calls.css`; reuses `livekit-client` 2.26.3, no new dependencies)**

- Friends rows expose **Call** / **Video call** buttons on accepted friends (44 px targets on compact/coarse; disabled while a call is active or ringing).
- State machine `idle → outgoing | incoming → connecting → active ⇄ reconnecting → idle` plus ended/error states. Incoming calls show a focus-trapped `alertdialog` ring with **Accept** / **Decline** (caller info via `GET /v1/users/{id}`; Escape declines). Outgoing calls show "Calling…" with **Cancel** (Escape cancels). Toasts announce declined / cancelled / timeout (missed call) / ended. Escape never ends an active call.
- Active voice call; active video call with the remote video full-bleed, a remote camera-off placeholder, a muted mirrored self-view PiP (120×160; 96×128 compact), a call timer, `aria-pressed` **Mute** and **Camera** toggles, and a 60 px **End call** button; plus reconnecting, ended, and error states.
- Permissions: microphone/camera are requested only after the explicit accept/start action (verified 0 `getUserMedia` calls before Accept while ringing). Mic denied → error overlay with **Try again** / **End call** (no half-connected media). Camera denied → the call continues audio-only with a notice, the camera toggle is disabled, and the peer sees the camera-off placeholder. Connect failure → cleanup + best-effort `end` + Close.
- Voice-channel exclusivity: starting or accepting a call leaves an active voice channel first; while a call is active or ringing, voice **Join** / **Switch here** are disabled with "Finish your call first."; declining a call keeps voice connected.
- Busy/error copy mapped (409 busy, 403 friends-only, 404, 429 + Retry-After). Cleanup on logout/unmount, remote hang-up, LiveKit disconnect/participant-left, and reconnect timeout; call ids are remembered to ignore duplicate/echo events; a single hidden `<audio>` element per remote audio track; speaking measure.
- Vite reports the expected chunk-size warning for the ~1 MB LiveKit bundle (no code-splitting yet).

**Verification**

- Backend: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` — **202 passed** (12 calls integration tests run twice, extended `vimto-voice` unit tests). Lead live smoke on the rebuilt API (18/18): token claims for voice vs. video, `call:<id>`, TTL 600; busy / role / state / not-found / self / non-friend / tokenless statuses; accept / decline / cancel / end flows.
- Frontend: `pnpm typecheck` and `pnpm build` pass (chunk-size warning only). Headless Edge + fake media against the real API and real dev LiveKit: calls E2E **32/32** (incoming video ring, no pre-accept media, decline/cancel/missed, accepted real-LiveKit video call both directions, self PiP, timer, camera off/on both sides, mute propagation, compact 390 px layout, End-call cleanup both sides, voice-call variant, remote end), exclusivity **7/7**, camera-denied **5/5**, mic-denied **3/3**. Lead final run: `cargo fmt --check`, `cargo test --workspace` (202), `pnpm typecheck`, `pnpm build` all pass.

**Unverified / remaining**

- Physical Android/Tauri permissions and touch behaviour, Android build / Tauri Android WebRTC spike, and macOS client (not part of v1).
- Live 30 s ring-timeout and 10 s reconnect-timeout UI waits were not exercised in browser E2E (backend timeout path is covered by tests; shorter waits are used in unit/integration configs).
- Live 409 busy UI mapping was not exercised end-to-end in the browser (API 409 smoke only).
- Real-device calls and the hosted webhook/participant path were exercised by the **owner + friend live test on the hosted deployment (real devices/networks)**, which completed end-to-end; no separate quality metrics or targeted webhook diagnostics were recorded. Dev-container webhook delivery was not separately observed in the infra check.

**Acceptance criteria**

- [x] Blocked and non-friend callers are rejected (`403 "You can only call friends"` for non-friends or a block in either direction; self-call `400`).
- [x] Calling a user who is already in a call is rejected as busy (`409 "User is busy"`; caller already busy → `409 "You are already in a call"`).
- [x] Decline, cancel, and timeout all emit `call.ended` (reasons `declined`, `cancelled`, `timeout`; decline also emits `call.declined` first; ending an accepted call emits `ended`). Backend path is covered by tests; the live 30 s ring-timeout UI wait is unverified — needs a human.
- [x] Backend signaling and tokens: caller rings (`call.ring` to the callee) → callee accepts (`call.accepted` to both) with `accepted_at` set; the caller receives a token at create and the callee only on accept; video calls grant `["microphone","camera"]`, audio calls `["microphone"]`; rooms are cleaned up on terminal states (mocked `MediaAdmin`).
- [x] Desktop call UI: Friends **Call** / **Video call**; incoming ring (Accept/Decline, Escape declines), outgoing "Calling…" (Cancel, Escape cancels), connecting, active voice/video overlay (remote video, camera-off placeholder, muted mirrored self-view PiP, timer, Mute/Camera toggles, End call), reconnecting, ended/error states, toasts for declined/cancelled/timeout/ended; mic/camera requested only after explicit accept/start; mic-denied and camera-denied handling; voice-channel exclusivity ("Finish your call first."). Verified by calls E2E 32/32, exclusivity 7/7, camera-denied 5/5, mic-denied 3/3 (headless Edge + fake media against the real API and real dev LiveKit).
- [x] Caller rings → callee accepts → both connect to the real LiveKit room with video: verified with fake media in the headless Edge E2E (real LiveKit video both directions, self PiP, camera/mute propagation, End-call cleanup on both sides).
- [x] Real-device call over the hosted deployment — the **owner + friend live test on the hosted deployment (real devices/networks)** completed end-to-end with real media over the hosted LiveKit; no separate quality metrics were recorded.
- [ ] **Unverified:** physical Android/Tauri permissions and touch (and the Tauri Android WebRTC spike), live 30 s ring-timeout / 10 s reconnect-timeout UI waits, and live 409 busy UI.

---

## Phase 8 — Production hardening & deploy 🟡 Live hosted deployment; hardening and verification pending

**Delivered — live hosted deployment (`38.86.78.92`)** — see [reports/hosted-deployment.md](reports/hosted-deployment.md)

- Public repo `https://github.com/samueldaone007/vimto`. GitHub Actions `.github/workflows/docker-publish.yml` builds and pushes `ghcr.io/samueldaone007/vimto-api:latest` (public package; pull verified on the server); `ci.yml` tests stay green.
- Host `38.86.78.92` (Ubuntu 24.04; 1 vCPU / ~1.9 GB RAM): **host nginx** terminates TLS with Let's Encrypt certificates (no Caddy container): `https://vimto.duckdns.org` serves the static web build from `/srv/vimto/web`; `https://api.vimto.duckdns.org` → `127.0.0.1:8080`; `https://livekit.vimto.duckdns.org` → `127.0.0.1:7880`.
- Compose at `/srv/vimto/infrastructure/docker-compose.yml`: `api` (GHCR image pulled on the host — not built on the 1-CPU VPS), `postgres`, `livekit`, `backup` — no Caddy service. `/srv/vimto/.env` (chmod 600) holds generated secrets, `VIMTO_CORS_ORIGINS` = Tauri origins + `https://vimto.duckdns.org`, `VIMTO_WEB_SESSION_COOKIES=true`, and the registration code (secrets are never written into docs).
- LiveKit container: node IP `38.86.78.92`; public media/TURN ports `7881/tcp`, **`3479/udp`** (built-in TURN — `3478/udp` belongs to the co-hosted NetBird), `50000–50100/udp`; webhook → internal `http://api:8080/internal/livekit/webhook`. Co-hosted NetBird (`netbird-server`, `netbird-dashboard`, volume `root_netbird_data`) was restored and runs alongside Vimto.
- Daily backup sidecar writes `pg_dump` files to `/srv/vimto/infrastructure/backups/` (first dump verified).
- Web app: static build of `apps/desktop` with `VITE_API_URL=https://api.vimto.duckdns.org` and `VITE_WEB_COOKIE_SESSIONS=true`, served at `https://vimto.duckdns.org` (current **Modern Cordial + PWA** bundle `index-BtTa4Ivs.js` 1,073,078 B + `index-BvN-JU-D.css` 103,031 B + `sw.js` 4,093 B / `BUILD_ID = 6da32d8121aa` + `manifest.webmanifest` 716 B + `icons/*`; old bundles 404).
- Verified hosted: API `/healthz` + `/readyz` 200; login / register / community / message / voice-join smoke; WSS `/v1/ws` ticket → `ready`; web index + assets 200; LiveKit root 200; CORS; the cookie flow over HTTPS; first backup dump; **browser reload E2E of the hosted cookie sessions** (headless Edge clean profile against `https://vimto.duckdns.org`: first visit shows a quiet Login; startup `POST /v1/auth/refresh {}` with credentials → 401; register with invite code → auto login setting `vimto_refresh=…; HttpOnly; Secure; SameSite=Lax; Path=/v1/auth; Max-Age=2592000`; reload stays signed in via a silent 200 refresh with no Login flash; second tab signed in; create community + send message after reload work; synthetic 401 → one cookie refresh + retry succeeds; logout → 204 + clearing cookie and reload stays signed out; WS ticket + `wss` connect + `ready` (status Live); `document.cookie` empty; 0 console errors; build matches deployment; no frontend bugs found; test accounts cleaned up); and the **owner + friend live test on the hosted deployment (real devices/networks)**, which completed end-to-end with real media over the hosted LiveKit (no separate quality metrics or targeted webhook diagnostics were recorded).
- **Not verified / follow-ups:** a restore drill (and offsite copy); a 20-virtual-user load test with p95; the host-nginx deployment files exist only on the server (not committed as a repo template — follow-up); trusted-proxy client-IP handling (API rate limits behind nginx key on the proxy's loopback address, so IP-keyed buckets are shared on the hosted stack); TURN/TLS on 443 if UDP `3479` is blocked on real networks; Android build / Tauri Android WebRTC permissions spike, macOS client (not part of v1), and physical Android touch.

**Delivered — web session persistence via `HttpOnly` cookie**

- Backend: `VIMTO_WEB_SESSION_COOKIES` (optional bool, default `false`; `true`/`1` enable, `false`/`0`/blank disable, any other value is a startup config error; `Config.web_session_cookies`), new `server/api/src/cookies.rs`. When enabled: login sets `vimto_refresh=<43-char token>; HttpOnly; Secure; SameSite=Lax; Path=/v1/auth; Max-Age=<refresh TTL>` (JSON response unchanged — still returns `refresh_token` for native clients); refresh/logout accept `{}` (body `refresh_token` optional; a non-empty body token wins — native path needs no `Origin`); cookie-token refresh/logout require an `Origin` header present and matching the CORS allowlist (missing/foreign → `401`, no state change); refresh rotates + re-sets the cookie; any refresh `401` and every logout clear it (`Max-Age=0`); logout still requires Bearer; no other route sets cookies. CORS uses `allow_credentials(true)` with the explicit allowlist.
- Frontend: `VITE_WEB_COOKIE_SESSIONS=true` (string; ignored inside Tauri, which always keeps keyring + body tokens). In cookie mode every fetch uses `credentials: 'include'`, the refresh token is never stored or kept in JS, startup restore calls `POST /v1/auth/refresh` with `{}`, a `401` triggers a single-flight cookie refresh + retry, logout sends `{}` and clears local state, and the UI note reads "This session is kept by a secure HttpOnly cookie in this browser." Flag off/browser dev is unchanged (memory-only preview). New `src/lib/session-mode.ts`, `SessionPersistenceNote.tsx`; `apps/desktop/.env.example` documents the flag.
- Tests: `cargo test --workspace` **212 passed** (202 + 4 `vimto-api` unit cookie/config tests + 6 `web_sessions` integration tests; the web-sessions suite was run twice).
- Verified hosted (lead, curl over HTTPS): preflight `Access-Control-Allow-Credentials: true`; login `Set-Cookie` exact attributes; cookie refresh `{}` + `Origin` rotates; missing `Origin` → 401; stale-cookie reuse → 401 + clearing cookie + family revoked; cookie logout 204 + clear; native body-token refresh without `Origin` still 200. **Browser reload E2E verified** (headless Edge clean profile against `https://vimto.duckdns.org`: register → auto login with the `HttpOnly; Secure; SameSite=Lax; Path=/v1/auth; Max-Age=2592000` cookie; reload stays signed in via a silent 200 refresh with no Login flash; second tab signed in; creating a community and sending a message work after reload; synthetic 401 → one cookie refresh + retry; logout 204 + clearing cookie → reload stays signed out; WS ticket + `wss` → `ready`; `document.cookie` empty; 0 console errors; deployed bundle matches).

**Delivered — Modern Cordial redesign + "Meet V" logo (deployed 2026-12-21)** — see [reports/modern-cordial-redesign.md](reports/modern-cordial-redesign.md)

- Owner feedback on the previous identity (serif + warm paper + stamps/seals + numbered ledger, drift toward the beverage brand) → owner-approved Google Stitch export direction **Vimto — Modern Cordial** with Concept A **"Meet V"** logo.
- Palette: Radix-style sand/charcoal dark (`#111110` canvas, `#191918` sidebar, `#1E1E1C` container, `#262624` high, `#31312E` highest, `#2E2E2B` hairline) + carmine `#C82838` primary fill / white text (dark accent `#FFB3B1`, hover `#B91B2F`, active `#A50423`), success `#30A46C` (text grade `#3DD68C` dark / `#146C43` light), warning `#E5A000` (`#8A5A00` light text), error `#FFB4AB`/`#93000A`; full light theme (`#FDFDFC`..`#E2E1DE`, primary `#A50423`); control borders `#7C7B74` dark / `#8D8D86` light; focus ring `#FFB3B1` dark / `#A50423` light.
- Type/logo: **Instrument Sans** (all UI/display/wordmark; 30 KB variable woff2) + **JetBrains Mono** (metadata; 40 KB variable woff2), OFL self-hosted; **Fraunces and Azeret Mono removed** (no serif); **Meet V** rounded-tile mark (dark: tile `#1E1E1C`, hairline `#2E2E2B`, left `#EEEEEC`, right `#E5484D`; light: tile `#EEEEEC`, hairline `#D8D6D0`, left `#111110`, right `#C82838`), sizes 92/48/32/20, `Vimto` wordmark Instrument Sans 800 (-0.03em), no dot/tittle/droplet; new app icon master + regenerated Tauri icon set + web `favicon.ico`.
- Shell: single **256 px sidebar** (community switcher incl. Create/Join/Friends/Profile/Sign out, plain channel rows with carmine active/unread dots, On Air voice card, footer user + wordmark + status) + centered content stream (`max-w-3xl` chat = 768 px; Friends `max-w-4xl` = 896 px); no server icon rail, no permanent right member column, no numbered ledger/stamps/seals/overlines, no dead Search/attach/emoji controls. Friends = sidebar filters (People / Online / Requests / Blocked) + add-by-username card + Voice/Video/Remove rows; auth = centered `max-w-md` card + segmented **Sign In | Create Account** tabs with **Registration code** only on Create Account; voice/call = roster-first ON AIR view, circular avatars/speaking rings, dark stage, carmine End Call/Leave. Existing auth/cookie-session/Tauri-keyring, chat, friends, voice, calls, realtime behavior unchanged.
- Files: new `src/components/LogoMark.tsx`, `src/features/communities/WorkspaceSidebar.tsx`, `instrument-sans-latin-wght-normal.woff2` + `jetbrains-mono-latin-wght-normal.woff2` (+ OFLs); deleted `CordialMotifs.tsx`, `CommunityPlate.tsx`, `UnreadDropMarker.tsx`, `CommunityRail.tsx`, `ChannelSidebar.tsx`, old Fraunces/Azeret fonts; rest of the components restyled in place.
- Verification: `pnpm typecheck` + build (default + hosted) pass; headless Edge two-account E2E **35/35** (incl. light theme + 390 px compact) + auth visual **7/7**; 87 contrast pairs 0 mismatches; greps clean (raw hex only `tokens.css`/logo assets, 0 storage calls, 0 old-brand refs); backend unchanged **212 tests**.
- Deployed: `/srv/vimto/web` rebuilt with the redesign and then redeployed with the PWA assets — current bundle `index-BtTa4Ivs.js` (1,073,078 B), `index-BvN-JU-D.css` (103,031 B), Instrument Sans (30,092 B), JetBrains Mono (40,404 B), `sw.js` (4,093 B, `BUILD_ID = 6da32d8121aa`), `manifest.webmanifest` (716 B), Meet V `icons/*` + `favicon.ico`; old bundles 404. Installers rebuilt with hosted API + new assets/icon: `Vimto_0.1.0_x64_en-US.msi` (3.02 MiB), `Vimto_0.1.0_x64-setup.exe` (2.12 MiB), release exe 8.6 MB.
- Nginx hardening (server-side): query-stripped `vimto_masked` log format + per-site `/var/log/nginx/vimto-{api,web,livekit}.access.log` (0 tickets/tokens in new logs); SPA catch-all removed (unknown paths 404), dotfiles/sourcemaps blocked, real `/favicon.ico`, `/robots.txt` Disallow, security headers on web responses; backups `/root/nginx-backups-vimto-20261221/`. Host-nginx configs remain server-side only (repo template follow-up).
- Follow-ups from the redesign: native keyring E2E + real mic/camera on the new installer build (automated tests used fake media/local API); local dev LiveKit webhook returned 401 during E2E due to local `LIVEKIT_API_SECRET` vs dev-container mismatch (hosted webhook path unaffected).

**Delivered — PWA (installable hosted web, iOS-first) (deployed 2026-12-21)** — see [reports/pwa.md](reports/pwa.md)

- Manifest `apps/desktop/public/manifest.webmanifest`: name/short_name `Vimto`, description, id/start_url/scope `/`, `display: standalone`, orientation any, theme/background `#111110`, icons `/icons/icon-192.png` (192 any), `/icons/icon-512.png` (512 any), `/icons/maskable-512.png` (512 maskable, mark ~72% inside safe zone), categories social/communication; `index.html` adds the manifest link, 180 `apple-touch-icon`, `apple-mobile-web-app-capable=yes`, `apple-mobile-web-app-status-bar-style=black-translucent`, `apple-mobile-web-app-title=Vimto` (existing `theme-color` + inline SVG favicon kept). `public/icons/` generated from the Meet V geometry, all opaque `#111110`: icon-192 (2,786 B), icon-512 (8,586 B), maskable-512 (7,681 B), apple-touch-icon 180×180 (2,562 B).
- Service worker `public/sw.js` (hand-written template) + build-only Vite plugin in `vite.config.ts` injecting a content-hashed precache list and `BUILD_ID` (`__VIMTO_PRECACHE__`, `__VIMTO_BUILD_ID__`) into `dist/sw.js`: cache `vimto-shell-<BUILD_ID>`; install `cache.addAll` + `skipWaiting`; activate deletes old caches + `clients.claim`; GET + same-origin only; navigations network-first → cached `/index.html`; `/assets/*`, `/icons/*`, `/manifest.webmanifest`, `.woff2` cache-first; occasional other same-origin GET network-first; **never intercepts/caches cross-origin API (`api.vimto.duckdns.org`), LiveKit `wss://`, non-GET, `/v1/*`, `/internal/*`, `/sw.js`, or cookies/auth/API data**. Registration `src/lib/pwa.ts` (`initPwa`, `registerServiceWorker`) from `main.tsx` only when `import.meta.env.PROD && !isTauriRuntime() && 'serviceWorker' in navigator` — no SW in Vite dev or inside Tauri.
- Install hints (`src/components/PwaInstallHint.tsx` + `pwa.ts`): Chrome/Android/desktop `beforeinstallprompt` → **Install app** item in the desktop community-switcher menu + compact nav sheet (calls `prompt()` once; hidden while standalone/dev/Tauri/after install); iOS Safari (not standalone/not Tauri; other iOS browsers excluded) → in-flow dismissible note “Add Vimto to your Home Screen: tap Share, then Add Home Screen.” State is in-memory only (zero `localStorage`/`sessionStorage`).
- Deployed `https://vimto.duckdns.org`: `index-BtTa4Ivs.js` (1,073,078 B), `index-BvN-JU-D.css` (103,031 B), Instrument Sans (30,092 B), JetBrains Mono (40,404 B), `sw.js` (4,093 B, `BUILD_ID = 6da32d8121aa`), `manifest.webmanifest` (716 B), `icons/{icon-192,icon-512,maskable-512,apple-touch-icon}.png`, `favicon.ico`; old bundles 404; hosted SW precache verified to include the current JS/CSS/fonts/icons. Host nginx (`vimto-web`, server-side): `/etc/nginx/mime.types` gained `application/manifest+json webmanifest`; explicit `location = /sw.js` (`Cache-Control: no-cache, no-store, must-revalidate`, `Service-Worker-Allowed: /`, security headers, `access_log off`) and `location = /manifest.webmanifest` (no-cache, security headers); icons served as real files; no SPA catch-all needed (offline fallback = cached `/index.html`); backups `/root/nginx-backups-vimto-20261221/{mime.types,vimto-web.pre-pwa}`.
- Verification: `pnpm typecheck` + builds (default + hosted) pass; `node --check dist/sw.js`; local PWA suite **15/15** + install UI **8/8**; **hosted live HTTPS E2E 22/22** (headless Edge clean profile: manifest 200 JSON; one SW registration scope `/`; controller set after reload; Cache Storage only `vimto-shell-6da32d8121aa` with 11 same-origin shell entries — no `/v1/`, `/internal/`, cross-origin, or `/sw.js`; CDP offline reload + fresh navigation render cached shell — title Vimto, `#111110`, RestoreFailed “You're offline / Your saved session is still in this browser. Reconnect and try again.” — both fonts loaded from cache offline, online recovery back to Login; iPhone UA 390 px hint visible exact copy + dismiss + no overflow + storage length 0, hidden with `navigator.standalone=true`; live headers/icons verified; zero uncaught exceptions/console errors; no throwaway hosted users created). Backend unchanged (212 tests). Local dev test user `pwa_check_01` exists only in the local dev DB.
- iPhone meaning / limits: installed PWA (Share → **Add to Home Screen**) gives a home-screen Meet V icon, full-screen standalone window, its own persistent cookie storage (sign in once inside the installed app; separate from Safari), and faster launches. Still **does not keep calls alive when iOS backgrounds/locks the app** (WebKit/WebRTC suspended) and **no ringing while closed** — needs Web Push for installed PWAs (iOS 16.4+: VAPID, push subscription storage in backend, send on `call.ring`, notification → open app → Accept within ring window) and/or native Android (FCM + foreground service). Offline = shell only (no cached messages/data).
- Real-device checks pending: iPhone Safari hint → Share → Add to Home Screen → standalone launch (black-translucent status bar + apple-touch icon) → sign-in cookie persistence in standalone → airplane-mode relaunch shows cached shell/offline restore; Android/desktop Chrome genuine install prompt → standalone + offline launch (hosted live test used synthetic `beforeinstallprompt`).

**Delivered — clean-VPS Caddy-based templates + runbook (validated locally only — NOT used by the current host, not deployed on a VPS)**

- `infrastructure/docker-compose.prod.yml` (project `vimto`: `api`, `postgres` on a private network with a persistent volume and no published port, `livekit` (`livekit/livekit-server:v1.14.1`), `caddy` (`caddy:2.11.9-alpine`, 80/443), and a `backup` sidecar running `pg_dump`). All optional tuning envs pass through to `api` with defaults (access 900 s, refresh 30 d, WS ticket 60 s, presence grace 30 s, voice/call token 600 s, call ring 30 s, `VIMTO_WEB_SESSION_COOKIES` false, `RUST_LOG`). `docker compose config` passed.
- `infrastructure/docker/api.Dockerfile` — multi-stage `rust:1.98.1-bookworm` → `debian:bookworm-slim`, non-root, internal `:8080` only; `docker build --check` passed (full image build/run not yet exercised; the hosted server uses the GHCR image instead).
- `infrastructure/caddy/Caddyfile` — `api.<domain>` → `api:8080` (REST, `/v1/ws`, `/internal/livekit/webhook`), `livekit.<domain>` → `livekit:7880`; env placeholders `API_DOMAIN`, `LIVEKIT_DOMAIN`, `ACME_EMAIL`; `caddy validate` passed.
- `infrastructure/livekit/livekit.yaml` — single-node production template (built-in TURN, `7881/tcp`, `3478/udp`, `50000–50100/udp`; webhook placeholders for API key and `https://api.<domain>/internal/livekit/webhook`; TURN/TLS on 443 disabled with the `caddy-l4` path documented); schema-checked in a disposable container.
- `scripts/backup-postgres.sh`, `scripts/restore-postgres.sh` — retention + optional offsite hook; syntax-checked (`bash -n` / `sh -n`), not executed; the restore drill is documented in `infrastructure/README.md`.
- `.dockerignore`; `.gitignore` adds `infrastructure/backups/` and `infrastructure/livekit/certs/`.
- `infrastructure/README.md` — deployment runbook (ports/firewall, TURN, backup/restore, go-live checklist, unverified list, known limitations) plus a short note on the live host-nginx deployment.

**Remaining work / hardening:** backup restore drill + offsite copy; 20-virtual-user load test with p95 recorded; trusted-proxy client-IP handling (+ IPv6 `/64` keying) so per-IP limits work behind nginx/Caddy; commit the host-nginx deployment files as a repo template; optionally TURN/TLS on 443 if UDP `3479` is blocked on real networks; optionally monitoring/alerts; real-device PWA checks (iPhone Safari Add to Home Screen/standalone/airplane relaunch/sign-in persistence, Android/desktop Chrome genuine install prompt) and Web Push for installed PWAs (follow-up after v1); physical Android/Tauri devices (Tauri Android WebRTC/permissions spike, Android touch) and macOS client (not part of v1); and, for the clean-VPS Caddy template, a real end-to-end deploy (`docker compose --env-file .env -f infrastructure/docker-compose.prod.yml up -d --build`).

**Acceptance criteria**

- [x] **First real hosted deployment live** — web (`https://vimto.duckdns.org`), API (`https://api.vimto.duckdns.org`), and LiveKit (`wss://livekit.vimto.duckdns.org`) on `38.86.78.92`; hosted `/healthz` + `/readyz` 200; WSS `/v1/ws` ticket → `ready`; web + LiveKit reachable; CORS and the cookie flow verified over HTTPS; first backup dump written.
- [x] **Modern Cordial redesign + "Meet V" logo deployed** — owner-approved Stitch direction implemented; `pnpm typecheck` + default/hosted builds pass; headless Edge two-account E2E 35/35 + auth visual 7/7; 87 contrast pairs 0 mismatches; backend unchanged (212 tests). Hosted web rebuilt (`index-BtTa4Ivs.js` with PWA assets, old bundles 404, unknown paths 404, Meet V icons/favicon 200), Windows installers rebuilt, host nginx hardened (query-masked per-site logs, no SPA catch-all, headers).
- [x] **PWA (installable hosted web, iOS-first) deployed** — manifest + Meet V 192/512/maskable/apple-touch icons + app-shell service worker (`vimto-shell-6da32d8121aa`, 11 shell entries; no API/cookies/LiveKit cached; no SW in dev/Tauri); local PWA 15/15 + install UI 8/8; hosted live HTTPS E2E 22/22 (manifest, SW scope `/`, controller, CDP offline reload + fresh navigation cached shell with fonts, online recovery, iOS hint show/dismiss/standalone-hidden, live headers/icons, zero errors); nginx `application/manifest+json`, `sw.js` no-store + `Service-Worker-Allowed: /`, manifest no-cache; backend 212 unchanged.
- [ ] **Unverified (real-device PWA):** iPhone Safari hint → Share → Add to Home Screen → standalone launch → sign-in cookie persistence → airplane relaunch; Android/desktop Chrome genuine install prompt (hosted test used synthetic `beforeinstallprompt`).
- [x] **Web sessions persist via an `HttpOnly` refresh cookie** on the hosted web build — server (`VIMTO_WEB_SESSION_COOKIES=true`, `cookies.rs`) + web build (`VITE_WEB_COOKIE_SESSIONS=true`), covered by 4 unit + 6 `web_sessions` integration tests (212 total), hosted curl-over-HTTPS checks, and the **browser reload E2E verified** (headless Edge clean profile against `https://vimto.duckdns.org`: reload stays signed in via a silent refresh with no Login flash, second tab signed in, synthetic 401 → one refresh + retry, logout clears and reload stays signed out, WS `ready`, `document.cookie` empty, 0 console errors; deployed bundle matches; test accounts cleaned up).
- [x] **Owner + friend live test on the hosted deployment (real devices/networks)** completed end-to-end, exercising real media over the hosted LiveKit (and the hosted webhook/participant path); no separate quality metrics or targeted webhook diagnostics were recorded.
- [x] Container health checks pass on the hosted stack (`/healthz`, `/readyz`); healthchecks are also defined in the clean-VPS templates.
- [x] No production secrets are committed — `.env` is gitignored, `.env.example` carries clearly fake dev placeholders only, and hosted secrets live in `/srv/vimto/.env` (chmod 600) on the server.
- [ ] **Unverified:** a 20-virtual-user smoke test with p95 latency recorded.
- [ ] **Unverified:** restore-from-backup into a fresh Postgres volume succeeds (the hosted backup sidecar is writing daily dumps and the first dump is verified; the restore drill has not been executed and there is no offsite copy yet).
- [ ] **Unverified:** a clean-VPS deployment from the repo's Caddy-based template following the README/runbook works end to end (templates validated locally; the current host uses host nginx with server-side files that are not yet committed as a template).
- [ ] **Follow-up:** commit the host-nginx deployment files as a repo template; add trusted-proxy client-IP handling (IP-keyed rate-limit buckets are shared behind nginx/Caddy); TURN/TLS on 443 if UDP `3479` is blocked on real networks.
- [ ] **Unverified (device coverage):** Android build / Tauri Android WebRTC permissions spike, macOS client (not part of v1), and physical Android touch.

---

## Next-phase backlog (after v1)

Items intentionally deferred, in rough priority order:

- **Screen sharing** — LiveKit supports it; add publish sources and UI after calls are stable.
- **File sharing / attachments** — deferred schema (`attachments`); needs storage design and limits.
- **Group video** — more than two participants in a video call.
- **Push notifications** — needed for reliable ringing/notifications when the Android app is backgrounded.
- **Web Push for installed PWAs (iOS 16.4+)** — VAPID keys, push subscription storage in the backend, send on `call.ring`, notification → open app → Accept within the ring window; needed for closed-app ringing/notifications on the installed iPhone PWA (and native Android with FCM + foreground service as the alternative). Real-device install checks for the current PWA are a prerequisite.
- **Redis when needed** — swap the in-process `EventBus`, `PresenceStore`, `TicketStore`, and rate limiter for Redis adapters only when measurements justify scaling beyond one API instance.
- **Deferred schema conveniences** — multi-use/expiring community invites (`community_invites`), reactions.

## Out of scope for v1

- Screen sharing
- File sharing (attachments)
- Group video calls
- Redis / external broker or cache
- Message search
- Push notifications (post-v1: Web Push for installed PWAs and/or native Android FCM are in the backlog)
- Horizontal scaling (multiple API replicas)
- Linux desktop client
- Password reset / email delivery / account lockout (no email addresses are collected)

## Status reporting

Each phase update should state: phase status, which acceptance criteria are met, any deferred or changed criteria (with an updated ADR if a decision changed), and the next phase's readiness. Keep this file and [PROTOCOL.md](PROTOCOL.md)/[ARCHITECTURE.md](ARCHITECTURE.md) accurate as phases land.
