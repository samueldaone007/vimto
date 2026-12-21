# Vimto — Architecture

> **Scope of this document.** Status after the Phase 2–4 work: **Phase 0, Phase 1, and Phase 2 are complete (backend + desktop UI). Phase 3 (real-time core) and Phase 4 (messaging) are complete on the backend**; their desktop UIs (WebSocket client, presence, chat) are still pending. Implemented today: health probes; auth and users; communities, channels, members/roles, invite codes; the WebSocket gateway with single-use tickets, `ready` snapshot, presence with a grace window and event fan-out; messages with cursor pagination, edit/tombstone delete, read state, typing; four SQLx migrations; the Cordial Press desktop workspace (sign-in, communities/channels, settings tabs, profile dialog); and CI. Everything labelled **Planned** below is the agreed design for later phases — see [ROADMAP.md](ROADMAP.md) for the phase schedule and [PROTOCOL.md](PROTOCOL.md) for wire-level detail.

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
        android["Android<br/>Tauri 2 mobile target<br/>(Phase 6 spike)"]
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
    win -. "WebRTC media + TURN relay<br/>7881/tcp, 50000-50100/udp (direct)" .-> livekit
    android -. "WebRTC media + TURN relay (direct)" .-> livekit
    db -. "daily pg_dump" .-> offsite
```

| Component | Responsibility | Status |
| --- | --- | --- |
| `vimto-api` | Single Rust/Axum process: REST API, WebSocket gateway, auth, permission checks, LiveKit token minting, LiveKit webhook receiver. | Backend through Phase 4: health probes, auth/users, communities/channels, WS gateway + tickets + presence + event fan-out, messages/read state/typing. Friends (Phase 5) in progress, not yet available. |
| PostgreSQL 17 | Single relational datastore for all persistent state. | Dev compose; migrations `…0001`–`…0004`: `users`, `refresh_tokens`, `communities`, `community_members`, `channels`, `messages`, `channel_reads` |
| LiveKit | Self-hosted SFU for voice, video, and future screen share; source of truth for live voice participants; built-in TURN. | Phase 6 (planned) |
| Caddy | TLS termination and reverse proxy for HTTPS/WSS (`api` and `livekit.[domain]`). Media ports bypass Caddy. | Phase 8 (planned) |
| Desktop/mobile client | Tauri 2 + React + TypeScript in `apps/desktop`. Talks only HTTP/WS to the API and WebRTC to LiveKit. | Desktop UI through Phase 2: sign-in/registration/session restore, Cordial Press workspace (community spine, channel index, settings tabs, profile dialog). WS client/presence UI and chat UI pending (Phases 3–4 frontend). Android deferred. |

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
| `crates/common` | Wire DTOs (users, auth, communities/channels, messages, read state), WebSocket envelope, event/command types, protocol version (`PROTOCOL_VERSION = 1`). Authoritative protocol types live in `protocol.rs`. | 0–4, implemented (grows with later phases) |
| `crates/auth` | Users and profile validation, Argon2id hashing/verification, HS256 access tokens, refresh-token families and rotation. | 1, implemented; blocks/friendships/friend requests arrive in Phase 5 (in progress) |
| `crates/communities` | Communities, membership and roles, invite codes, channels, role/permission rules within a community. | 2, implemented |
| `crates/messaging` | Messages, edit and tombstone delete, cursor pagination, channel read state, typing validation and coalescing helpers. | 4, implemented |
| `crates/presence` | In-process `TicketStore`, `PresenceStore`, `EventBus` trait implementations, presence grace handling, bus capacity and lag behavior. | 3, implemented |
| `crates/voice` | LiveKit token requests/claims via `livekit-api`, room naming, in-memory voice participant map fed by webhooks, 1:1 call state rules. | 6, 7 — placeholder |
| `server/api` | Composition root: Axum routers under `/v1`, auth/community extractors, CORS, error mapping, rate limiting, WS gateway and tickets (`routes/ws.rs`, `realtime.rs`), event fan-out, LiveKit webhook endpoint (Phase 6), orchestration across domain services. | 0–4, implemented |

`apps/desktop/src-tauri` is the Tauri shell and is intentionally **excluded** from the root Cargo workspace. `apps/desktop` contains no backend internals; its only contract with the server is the HTTP/WS protocol in [PROTOCOL.md](PROTOCOL.md).

## 4. Data model (Phases 1, 2, and 4 tables implemented; Phase 5+ planned)

PostgreSQL 17 with SQLx 0.8 using **runtime queries** (`query` / `query_as` with bound parameters — compile-time-checked `query!` macros and `cargo sqlx prepare` are not used yet and remain an option for later). Migrations live in the root `migrations/` directory and are embedded in the API binary via `sqlx::migrate!("../../migrations")`, applied automatically at startup (a migration failure exits nonzero). Four migrations exist: `20261221000001_create_auth_tables.sql` (`users`, `refresh_tokens`), `20261221000002_refresh_tokens_expires_at_idx.sql` (index on `refresh_tokens(expires_at)`), `20261221000003_create_communities_tables.sql` (`communities`, `community_members`, `channels`), and `20261221000004_create_messages_tables.sql` (`messages`, `channel_reads`). `sqlx-cli` is used to author migrations. All primary entities and messages use **UUIDv7**; UUIDv4 is acceptable for opaque tokens. All timestamps are UTC (`timestamptz`).

| Table | Status | Key columns | Constraints / notes |
| --- | --- | --- | --- |
| `users` | Implemented (Phase 1) | `id`, `username` (citext), `display_name`, `password_hash`, `avatar_url?`, `bio?`, `created_at`, `updated_at` | `username` unique, case-insensitive, stored lowercase (3–32 chars `[a-z0-9_.]`). `display_name` 1–64 chars; `bio` ≤ 280; `avatar_url` ≤ 512, absolute `http(s)` URL. `password_hash` is Argon2id. |
| `refresh_tokens` | Implemented (Phase 1) | `id`, `user_id`, `family_id`, `token_hash` (`bytea UNIQUE`), `expires_at`, `revoked_at?`, `replaced_by?`, `created_at`, `last_used_at?`, `user_agent?` | `user_id` FK → `users(id)` `ON DELETE CASCADE`; `replaced_by` FK → `refresh_tokens(id)` (the replacement row is inserted first). Indexes on `user_id`, `family_id`, and `expires_at` (`refresh_tokens_expires_at_idx`, migration `…0002`). Stores only SHA-256 of the opaque refresh token. Rotation copies `user_agent` from the presented row to the replacement. Reuse of a rotated/revoked token revokes the whole `family_id` and logs a `warn!` with `user_id`/`family_id` only. Expired/revoked row pruning is deferred (no background workers in Phase 1); the `expires_at` index is in place for that future job. |
| `friendships` | Planned (Phase 5) | `id` (UUID, PK — the identifier used by `POST /v1/friends/requests/{id}/accept\|decline`), `user_a`, `user_b` (canonical, `user_a < user_b`), `requested_by`, `status` (`pending` \| `accepted` \| `declined`), `created_at`, `updated_at` | `UNIQUE (user_a, user_b)` prevents duplicate and reverse-duplicate requests. `requested_by` records direction for incoming/outgoing listings; only the recipient (the side that is not `requested_by`) may accept or decline. |
| `user_blocks` | Planned (Phase 5) | blocker, blocked user, `created_at` | Evaluated when authorizing DMs and calls; a blocked user's call attempt is rejected (403). |
| `communities` | Implemented (Phase 2) | `id`, `name`, `description?`, `icon_url?`, `owner_id`, `invite_code` (text, unique), `created_at`, `updated_at` | `name` 1–64 after trim; `description` ≤ 512; `icon_url` ≤ 512 absolute `http(s)` URL. `owner_id` FK → `users(id)` `ON DELETE CASCADE`. `invite_code` is 8 chars from `ABCDEFGHJKMNPQRSTUVWXYZ23456789` (no `I`/`L`/`O`/`0`/`1`), returned only to owner/admin, rotatable (old code immediately invalid). Deleting a community is owner-only. |
| `community_members` | Implemented (Phase 2) | `community_id`, `user_id`, `role` (`owner` \| `admin` \| `member`), `joined_at` | `PRIMARY KEY (community_id, user_id)`. Partial unique index enforces at most one `owner` per community (ownership transfer swaps roles atomically). |
| `channels` | Implemented (Phase 2) | `id`, `community_id`, `name` (citext), `topic?`, `kind` (`text` \| `voice`), `position`, `created_at` | `name` trimmed + lowercased, 1–32 chars `[a-z0-9_-]`; `topic` ≤ 256; `position` 0–1000. `UNIQUE (community_id, name)` (case-insensitive via `citext`). New communities get default channels `general` (text, 0) and `lounge` (voice, 0). |
| `messages` | Implemented (Phase 4) | `id` (UUIDv7), `channel_id`, `author_id`, `content`, `created_at`, `edited_at?`, `deleted_at?` | `channel_id` FK → `channels(id)` `ON DELETE CASCADE`; `author_id` FK → `users(id)` `ON DELETE CASCADE`. `content` non-empty after trim, ≤ 4000 Unicode chars, stored raw. Soft delete = tombstone: `deleted_at` set, DB content replaced with `''` and served as `null`; clients render "message deleted". Index `(channel_id, id DESC)` for history and cursor pagination. |
| `channel_reads` | Implemented (Phase 4) | `user_id`, `channel_id`, `last_read_message_id`, `updated_at` | `PRIMARY KEY (user_id, channel_id)`; `last_read_message_id` FK → `messages(id)` `ON DELETE CASCADE`. Forward-only upsert by UUID order. |

**Deferred (not in v1 schema):** attachments, `community_invites` (multi-use/expiring invites), reactions.

**Not persisted:** voice participant state. LiveKit is the source of truth for who is in a voice room; the API keeps an in-memory map fed by LiveKit webhooks (rebuilt from LiveKit state after an API restart).

## 5. Authentication and sessions (Phase 1 — implemented)

Registration is **invite-code only**. New accounts must present the platform registration code, configured server-side via the required environment variable `VIMTO_REGISTRATION_CODE`. The server trims and uppercases both the submitted and configured values and compares them in constant time. Community invite codes (`communities.invite_code`) are a separate mechanism for joining a specific community. Wire-level detail is in [PROTOCOL.md §4](PROTOCOL.md#4-authentication-and-users-implemented-phases-1-and-3).

| Mechanism | Design (as implemented) |
| --- | --- |
| Password storage | Argon2id with default parameters (`argon2` 0.5), computed on `spawn_blocking`. Unknown usernames still run a dummy Argon2id verification to avoid timing leaks. Passwords are 8–128 chars, not trimmed. |
| Access token | HS256 JWT signed with `VIMTO_JWT_SECRET` (required, ≥ 32 bytes), `jsonwebtoken` 9.3. TTL `VIMTO_ACCESS_TOKEN_TTL_SECS` (default 900 s ≈ 15 min; config validation enforces 1–3600). Claims: `sub`, `iat`, `exp`, `iss="vimto"`, `jti`, `typ="access"`; leeway 0. Sent as `Authorization: Bearer <token>`; held in client memory. |
| Refresh token | Opaque 32 random bytes, base64url without padding. Only the SHA-256 hash is stored (`token_hash bytea UNIQUE`). TTL `VIMTO_REFRESH_TOKEN_TTL_DAYS` (default 30 days; config validation enforces 1–365). Rotated on every refresh: the replacement row is inserted first in the same `family_id` (inheriting `user_agent` from the presented row), then the old row is marked revoked with `replaced_by` + `last_used_at`. Reuse of an already-rotated or revoked token revokes the entire `family_id` and logs a `warn!` with `user_id`/`family_id` only. |
| Registration | `POST /v1/auth/register` returns `201 { "user": PublicUser }` and **no tokens**. The desktop client then signs in automatically via login; if that fails it falls back to the Sign in form with the username prefilled and a banner. |
| Login / refresh responses | Both return `{ access_token, refresh_token, token_type: "Bearer", expires_in, user }`. Login failure is always `401 UNAUTHORIZED` "Invalid username or password". Over-long login inputs (username > 32 bytes, password > 128 chars) get the same generic 401 before any DB/Argon2 work. |
| Client storage | Desktop keeps the refresh token in the OS keychain through Tauri `keyring` commands (service `com.vimto.desktop`, account `vimto-refresh-token`); the browser-dev fallback keeps it in memory only. **Never** `localStorage`. |
| Logout | `POST /v1/auth/logout` (Bearer) with `{refresh_token}` → `204` empty body, idempotent. Revokes the presented token only if it belongs to the caller; the user's other login sessions (different families) stay active, and logging out with an already-rotated token is a no-op that leaves the current token active. Already-issued access tokens remain valid until expiry (≤ access-token TTL). `401` only for a missing/invalid access token. |
| Rate limiting | In-process sliding-window log limiter behind the `RateLimiter` trait (`check` / `consume` / `record`), keyed by TCP peer IP (via `ConnectInfo<SocketAddr>`; `X-Forwarded-For` is not trusted), the normalized username for login, and the user id for per-user buckets. Register (5/hour/IP), refresh (60/5 min/IP), community join (`join:ip` 10/5 min/IP), WS ticket (`ws_ticket:user` 30/5 min/user), and message send (`message_send:user` 60/min/user) consume a slot on every request; **login checks 10/5 min/IP + 5/5 min/username before authentication and records a slot only on invalid credentials** — successful logins don't consume slots, but an exhausted bucket still blocks even correct credentials. `Retry-After` is the time until the window frees up (for login, until the oldest recorded failure leaves it), exposed via CORS. LiveKit token issuance (Phase 6) follows the same trait. |

Implemented in Phase 3: `POST /v1/auth/ws-ticket` (see §6). Not implemented in v1: password reset, email, account lockout.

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

## 6. Real-time layer (Phase 3 gateway + Phase 4 events — backend implemented; desktop WS/chat UI pending)

### 6.1 Gateway and protocol

- `GET /v1/ws?ticket=...` upgrades to a WebSocket after validating a single-use ticket from `POST /v1/auth/ws-ticket` (32 random bytes, only its SHA-256 hash held in memory; TTL `VIMTO_WS_TICKET_TTL_SECS` default 60 s, bounds 5–300; max 20 live per user, oldest evicted). If an `Origin` header is present it must match `VIMTO_CORS_ORIGINS` (ASCII case-insensitive) or the request fails with `401` without consuming the ticket; an absent `Origin` is allowed (native clients, tests).
- Every frame uses the versioned envelope `{ "v": 1, "type": "...", "payload": { ... } }`. Wire types are authoritative in `crates/common/src/protocol.rs`. Malformed JSON, unknown client commands, and unsupported `v` values are silently ignored.
- **Immediately after upgrade** the gateway sends `ready`: `{ user: PublicUser, communities: [{ community: Community, channels: [Channel] }], online_user_ids: [Uuid], read_state: [ChannelRead] }`. Communities are ordered by `joined_at` ASC, channels in REST order, `online_user_ids` is the sorted set of online users sharing at least one community with the caller plus the caller, and `read_state` is the caller's `channel_reads` rows ordered by `channel_id` ASC (may be empty).
- **Server → client events (implemented):** `ready`, `presence.updated`, `channel.created|updated|deleted`, `community.member.joined|updated|removed`, `community.updated`, `community.deleted`, `message.created|updated|deleted`, `typing.started`. `community.updated { community_id }` deliberately carries no per-recipient fields (no `invite_code`), so clients refetch via REST; `community.deleted { community_id }` tells clients the community is gone. Friend events (`friend.request.created`, `friendship.*`) have wire types reserved in `crates/common` but are not emitted until Phase 5; voice/call events arrive in Phases 6–7.
- **Client → server commands (implemented):** `typing.start { channel_id }` — validated (member of a text channel) and coalesced per `(user, channel)` to at most one broadcast per 3 s (internal `Config.typing_coalesce_window`, no env var).
- **Connection health:** server Ping every 25 s; a socket with no inbound frame (data or pong) for 75 s is closed. Bus capacity per subscriber is 1024 events; a slow consumer whose subscription lags (`Lagged`) has its socket closed so the client reconnects with a fresh ticket and a fresh `ready` snapshot.
- **Delivery semantics:** WebSocket events are best-effort notifications emitted after commit. REST is the source of truth; after any reconnect (or suspected gap) the client re-fetches the `ready` snapshot and REST resources. See [PROTOCOL.md §6](PROTOCOL.md#6-websocket-protocol-implemented--phase-3-gateway-phase-4-events) for the full catalogue.
- **Fan-out:** community-scoped Phase 2 mutations and message events go to members of the community after the database commit: community create → `community.member.joined` to the creator; join → `community.member.joined` to all current members; leave/kick → `community.member.removed` to remaining members and the removed user; role change → `community.member.updated` to the target (ownership transfer emits two: old owner → admin, target → owner); community PATCH → `community.updated`; community DELETE → `community.deleted`; channel create/update/delete → `channel.*`; invite rotation emits no event; same-role no-op emits nothing. `message.created`/`updated` go to all community members including the sender's own connections; `message.deleted` on the first tombstone only; `typing.started` goes to community members excluding the sender's connections.

**Status:** the backend real-time layer is complete (Phase 3) and tested in `server/api/tests/ws.rs` (11 integration tests) plus `crates/presence` unit tests (11). The desktop WebSocket client, presence UI, and chat UI are **pending**; until they land the app shows a Phase 4 placeholder in text channels.

### 6.2 In-process event bus and state

To avoid operating Redis for a 5–10 user deployment, shared coordination is kept in-process behind traits (see [ADR-0006](adr/0006-single-instance-presence-event-bus.md)). All four traits now have in-process implementations: `RateLimiter` (Phase 1), and `TicketStore`, `PresenceStore`, `EventBus` in `crates/presence` (Phase 3).

| Abstraction | In-process implementation | Future adapter |
| --- | --- | --- |
| `EventBus` | `tokio::broadcast` channel (capacity 1024 per subscriber); subscribers receive protocol events and the WS gateway forwards them to authorized connections; `Lagged` subscribers are disconnected — **implemented Phase 3** | Redis pub/sub |
| `PresenceStore` | In-memory connection registry per user; first connection publishes `online`, last close starts a grace window (`VIMTO_PRESENCE_GRACE_SECS`, default 30 s, bounds 1–300) before publishing `offline`; reconnect inside the window cancels the transition — **implemented Phase 3** | Redis presence with TTLs |
| `TicketStore` | In-memory single-use WS tickets (SHA-256 hash only, TTL default 60 s, max 20 per user, oldest evicted, atomic consume) — **implemented Phase 3** | Redis with atomic consume |
| `RateLimiter` | In-process sliding-window log (`check` / `consume` / `record`) keyed by TCP peer IP, login username, or user id — **implemented Phase 1**, extended in Phases 2–4; limits live on server config for tests | Redis-backed limiter |

Presence is keyed by user id and derived from active WS connections. Multiple connections for the same user (e.g., PC and phone) collapse into one online presence. The first connection's `online` event goes to all co-members and includes the user's own id (so the user's other connections learn about it) — the newly connected socket itself does not receive its own `online` event. When the last connection closes, the user stays online during the grace window; reconnecting inside it cancels the offline transition with no extra events, and once the window elapses `offline` is published to co-members (including the user's own id). Presence is not persisted; a restart drops it until clients reconnect. Fan-out is filtered per connection at delivery time using current membership.

### 6.3 Single-instance constraint and scale path

The in-process design supports **exactly one API instance**. Running a second replica today would split presence, drop cross-instance events, and make tickets non-portable.

When growth requires it (in order):

1. Vertical scale and query/index tuning on the single instance (profile first).
2. Swap the trait adapters for Redis-backed `EventBus`, `PresenceStore`, `TicketStore`, and rate limiter — no domain or protocol rewrite.
3. Only then run multiple API replicas behind the proxy (WS connections are naturally distributed; Redis pub/sub fans out events; presence and tickets become shared).

## 7. Media: voice, video, and calls (planned, Phase 6–7)

LiveKit is the self-hosted SFU for all real-time audio/video. The Rust backend never touches media; it authorizes users, mints short-lived LiveKit tokens, and tracks room state from LiveKit webhooks. See [ADR-0005](adr/0005-livekit-and-builtin-turn.md).

### 7.1 Rooms and tokens

| Item | Design |
| --- | --- |
| Room names | `ch:{channel_id}` for a community voice channel; `call:{call_id}` for a 1:1 call. |
| Token minting | `POST /v1/channels/{id}/voice/join` or call acceptance invokes `livekit-api` to sign a JWT. |
| Token TTL | ~10 minutes. |
| Claims | `iss` = LiveKit API key, `sub` = user UUID, `name`, `metadata`, and `video` grants: `roomJoin`, `canPublish`, `canSubscribe`, `canPublishData`. |
| Publish sources | Voice channels: `microphone`. Video calls: `microphone` + `camera` (chosen by the call's video flag). |
| Empty timeout | ~60 seconds; an empty room closes on its own. |
| Authorization | Voice channel join requires community membership; a 1:1 call requires accepted friendship, no block between the users, and the callee must not be busy. |
| Client UX | The microphone is acquired only after an explicit user "Join" (or call accept) — never on app open. Mute and deafen are client-side state only; they do not change LiveKit grants. |

### 7.2 Webhooks and participant state

- LiveKit sends webhooks to `POST /internal/livekit/webhook` (internal route, not under `/v1`). Each request's JWT signature is verified before processing. This verification is covered by an automated test in Phase 6.
- Participant joins/leaves update the in-memory voice map (LiveKit is the source of truth; nothing is persisted to Postgres) and broadcast `voice.state.updated` over the event bus to users who can see the channel.
- Deleting a voice channel ends its room (participants are disconnected) and removes it from listings.
- `GET /v1/channels/{id}/voice/participants` reads the in-memory map.

### 7.3 TURN and network ports

| Port | Protocol | Purpose | Exposure |
| --- | --- | --- | --- |
| `7880` | TCP | LiveKit HTTP/WebSocket signaling | Through Caddy at `livekit.[domain]`; not exposed directly |
| `7881` | TCP | LiveKit ICE/TCP media fallback | Directly on the VPS firewall — never proxied through Caddy |
| `50000–50100` | UDP | LiveKit WebRTC media | Directly on the VPS firewall — never proxied through Caddy |
| TURN | — | LiveKit's **built-in TURN** for restrictive networks | Part of LiveKit; no separate coturn |

No separate coturn deployment is planned. Revisit TURN only if a real user's network fails with the built-in implementation.

### 7.4 1:1 calls (Phase 7)

Call signaling runs over the existing WebSocket channel; media runs through LiveKit in room `call:{call_id}`.

1. Caller calls `POST /v1/calls` (with a video flag). Server validates accepted friendship, no block, and callee not busy, creates call state, and emits `call.ring` to the callee; ring timeout is ~30 seconds.
2. Callee accepts via `POST /v1/calls/{id}/accept` — only now does the callee receive a LiveKit token. If the video flag is set, both tokens include the camera source; otherwise microphone only.
3. Decline, cancel, or timeout emits `call.ended` (decline via `call.declined` followed by/alongside ended state as finalized in Phase 7) and clears call state. Both parties join `call:{call_id}`.

## 8. Client strategy (Windows PC + Android)

See [ADR-0008](adr/0008-client-strategy-pc-and-android.md).

| Aspect | Design |
| --- | --- |
| Codebase | One React + TypeScript app (Vite, pnpm) in `apps/desktop`, hosted in a Tauri 2 shell (`apps/desktop/src-tauri`). |
| Windows PC | Primary target; `pnpm --dir apps/desktop tauri dev` for development. |
| Android | Same React app via the Tauri 2 mobile target (Android System WebView is Chromium-based). Android project init is deferred to the Phase 6 spike. |
| Linux desktop | Not supported; no Linux desktop client is planned. |
| Backend coupling | Frontend depends only on the HTTP/WS protocol, never on backend crate internals, so additional clients (or a different shell) can be added later. |
| Workspace | `apps/desktop/src-tauri` is excluded from the root Cargo workspace. |
| Media permissions | Microphone/camera are requested only after an explicit Join/accept action. |
| Token storage | Refresh token in OS secure storage, never `localStorage`. |

**Open risk — Tauri Android + WebRTC:** microphone/camera capture over WebRTC inside the Tauri Android shell (runtime permissions, WebView audio routing, background behavior) must be proven in a **Phase 6 spike before any call UI is built**. If Tauri mobile is inadequate, the fallback is a Capacitor Android shell wrapping the same web app.

## 9. Deployment topology (planned, Phase 8)

- **Single Linux VPS** running Docker Compose with: `api`, `postgres` (PostgreSQL 17 with a persistent volume), `livekit`, and `caddy` (HTTPS/WSS reverse proxy). TURN is built into LiveKit.
- **PostgreSQL** lives on a private Docker network, is never published publicly, and is reachable only by the API (and operator tooling through the host).
- **Caddy** terminates TLS for the API and for LiveKit signaling (`livekit.[domain]`).
- **Firewall:** `80/443` for Caddy, LiveKit media ports `7881/tcp` and `50000–50100/udp` published directly; LiveKit `7880/tcp` stays internal behind Caddy.
- **Backups:** daily automated `pg_dump` shipped offsite, with a tested restore procedure (Phase 8 acceptance includes restoring into a fresh volume and a restore drill).
- **Observability:** structured `tracing` logs from the API; health endpoints `/healthz` (liveness) and `/readyz` (readiness, pings Postgres) are used by container health checks.
- **Deliberately absent:** Redis, microservices, background worker processes, Kubernetes, multi-region. Add only when measurements justify it.

Development uses only `infrastructure/docker-compose.yml` to run `postgres:17-alpine` on `127.0.0.1:5432`. This database now holds the Phase 1–4 schema (`users`, `refresh_tokens`, `communities`, `community_members`, `channels`, `messages`, `channel_reads`); the API applies its embedded migrations automatically at startup. Production compose, Caddyfile, LiveKit config, and backup scripts are Phase 8 deliverables.

## 10. Performance and security decisions

| Area | Decision | Why / trade-off |
| --- | --- | --- |
| Architecture | Modular monolith with domain crates | One deploy and one process; microservices would add operational cost with no benefit at this scale. Boundaries keep a future extraction possible. |
| Storage | PostgreSQL 17 + SQLx 0.8 (runtime `query`/`query_as`), no ORM, no cache layer | Strong consistency and relational integrity in one datastore. Runtime queries with bound parameters keep SQL explicit and buildable without a live database; compile-time `query!` macros + `cargo sqlx prepare` offline cache remain a later option. |
| IDs | UUIDv7 for primary entities and messages | Time-ordered for index locality and stable `(channel_id, id DESC)` pagination; safe to expose; avoids enumerable ids. |
| Passwords | Argon2id (default params, on `spawn_blocking`) | Memory-hard, resistant to offline cracking; dummy verification for unknown usernames avoids timing-based enumeration. |
| Access tokens | HS256 JWT signed with `VIMTO_JWT_SECRET`, ~15 min (default 900 s, configurable 1–3600) | Stateless verification on every request; short lifetime limits exposure. |
| Refresh tokens | Opaque 32-byte random (base64url), SHA-256 stored, rotated per use (replacement inherits `user_agent`), family revocation on reuse; TTL default 30 days, configurable 1–365; reuse logs `warn!` with `user_id`/`family_id` only | A database leak does not yield usable tokens; token theft via replay is detected and kills the family. |
| Token storage (client) | Refresh token in OS secure storage (desktop: OS keychain via Tauri `keyring` commands; browser-dev: memory only); access token in memory; never `localStorage` | Protects refresh tokens from XSS and casual disk inspection. |
| Logout | Revokes only the presented refresh-token family (idempotent, caller-scoped); other sessions stay active; an already-rotated token is a no-op; already-issued access tokens live until expiry (≤ access TTL) | Signing out on one device doesn't sign out the others; the post-logout residual window is bounded by the short access-token TTL. |
| Response caching | `Cache-Control: no-store` on every `/v1/*` response, success and errors | Keeps authenticated data out of browser and proxy caches; `/healthz` and `/readyz` are unchanged. |
| WebSocket auth | Single-use ticket from `POST /v1/auth/ws-ticket` (32 random bytes, only SHA-256 hash kept in memory, TTL default 60 s / bounds 5–300, max 20 live per user, oldest evicted, atomic consume) plus an `Origin` allowlist check on upgrade when `Origin` is present (absent `Origin` allowed for native clients/tests) | Keeps access tokens out of URLs, browser history, and proxy logs. Costs one extra request per connect. |
| Registration | Invite-code only (`VIMTO_REGISTRATION_CODE`; trimmed + uppercased, constant-time compare) | Private platform, blocks drive-by sign-ups. Code distribution is manual and must be rotated if leaked. Register returns only the user; the client signs in separately. |
| Authorization | Community roles `owner`/`admin`/`member`, no per-channel overrides. Non-members get `404` on community-scoped routes (existence hidden); members lacking a role get `403`. `invite_code` is visible only to owner/admin. | Simple to reason about and test. Ownership transfers swap roles atomically (`role: "owner"` on the target → previous owner becomes admin); the owner cannot leave. Finer-grained permissions are a later feature. |
| Community invites | 8-character codes from `ABCDEFGHJKMNPQRSTUVWXYZ23456789` (no ambiguous `I`/`L`/`O`/`0`/`1`), unique, rotatable by owner/admin with immediate effect, join rate-limited `join:ip` | Easy to read aloud; rotation is the revocation mechanism. |
| Deletion | Message tombstones (`deleted_at`); DB content replaced with `''`, API/WS return `content: null` | Preserves pagination and read-state coherence; rendered as "message deleted". Deleting is idempotent and emits an event only once. |
| Messaging | Keyset pagination by UUIDv7 `id` DESC (`limit` 1–100, default 50, `limit + 1` lookahead), forward-only read markers, `typing.start` coalesced per `(user, channel)` to one broadcast per 3 s, message send limited to 60/min/user | Stable pagination without gaps or duplicates, cheap unread tracking, and typing spam control without extra storage. |
| Real-time delivery | Best-effort WS fan-out over the in-process broadcast (1024-event subscriber buffer; ping every 25 s; socket closed after 75 s with no inbound frame; lagging subscribers are disconnected rather than silently dropping events); REST is the source of truth after reconnect | Simplicity, with bounded memory and an explicit reconnect-and-resync path (`ready` snapshot + REST). No per-event acknowledgment or replay log. |
| Rate limiting | In-process sliding-window log behind the `RateLimiter` trait (`check`/`consume`/`record`): register (5/h/IP), refresh (60/5 min/IP), community join (10/5 min/IP), WS ticket (30/5 min/user), and message send (60/min/user) consume on every request; login checks IP (10/5 min) + normalized username (5/5 min) before auth and records only failed logins. LiveKit token issuance follows | Stops brute force and abuse without Redis; single-instance only. Successful logins don't consume slots, but an exhausted bucket still blocks correct credentials. `Retry-After` = time until the window frees up (login: oldest recorded failure leaves). Keyed by TCP peer IP / username / user id (`X-Forwarded-For` not trusted); `Retry-After` exposed via CORS. |
| CORS | Allowlist from `VIMTO_CORS_ORIGINS` | Development default: `http://localhost:1420`, `tauri://localhost`, `https://tauri.localhost`, `http://tauri.localhost`. With `VIMTO_ENV=production` the allowlist must be set explicitly — unset/blank fails startup. |
| Media | LiveKit SFU + built-in TURN | Offloads SFU/TURN complexity to a maintained component; introduces a second service, a public UDP port range, and a second set of credentials. |
| Media tokens | LiveKit JWT, ~10 min TTL, narrow grants per room | Short-lived, least-privilege publishing; clients re-join for a new token. |
| Network exposure | Postgres private; LiveKit media ports direct; Caddy front for HTTP/WSS | Minimizes attack surface without adding a proxy layer for UDP. |
| Data protection | Daily offsite `pg_dump` + tested restore | Single VPS is a single point of failure; backups are the recovery path. |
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
| **Tauri Android WebRTC + permissions** — mic/camera capture inside the Tauri Android shell may hit runtime-permission, WebView, or audio-routing gaps. | Android client blocked; calls unusable on phones. | Time-boxed Phase 6 spike with real devices on real networks before building call UI. Fallback: Capacitor shell around the same React app. |
| **LiveKit ports / firewall** — `7881/tcp` and `50000–50100/udp` must be reachable directly; NAT, cloud firewall, or accidental Caddy proxying breaks media. | Calls connect (signaling works) but no audio/video. | Document required ports in the deployment runbook; verify with two clients on different networks during Phase 6 and Phase 8 smoke tests; built-in TURN covers restrictive networks; revisit coturn only with evidence. |
| **Single-instance presence/event bus/tickets** — in-memory state (presence, tickets, event bus subscriptions, rate-limit counters) is lost on restart and cannot be shared across replicas. | Brief presence loss on restart; outstanding WS tickets and sockets die and clients must reconnect with fresh tickets; no zero-downtime deploys or horizontal scaling without changes. | Explicitly run one API replica; WS clients reconnect with a fresh ticket and take a new `ready` snapshot; all state sits behind traits (`TicketStore`, `PresenceStore`, `EventBus`, `RateLimiter`) in `crates/presence` / `server/api` so Redis adapters are drop-in later. Monitor CPU/memory before scaling. |
| **Single VPS failure / data loss** | Full outage; potential message loss. | Daily offsite `pg_dump`, restore drills as a Phase 8 acceptance gate, infrastructure documented for rebuild. |
| **Invite/registration code leakage** | Unwanted users can register or join a community. | Keep codes out of Git and logs; rotate community invite codes via the API; rotate `VIMTO_REGISTRATION_CODE` and redeploy if leaked. |
| **Rate limiting behind the reverse proxy (Phase 8)** — the limiter keys by TCP peer address and does not trust `X-Forwarded-For`; behind Caddy, requests may all appear to come from the proxy's address. | Per-IP limits could collapse into one shared bucket (spurious 429s or weaker brute-force protection) once deployed. | Deferred hardening in Phase 8: trusted-proxy client-IP handling (`X-Forwarded-For` accepted only from configured trusted proxies) plus IPv6 `/64` rate-limit keying behind Caddy. The per-username login limit applies independently in the meantime. |
| **Post-logout access-token residual window** — logout revokes the refresh-token family, not already-issued JWTs. | A stolen access token stays usable until it expires (at most the access-token TTL, default 15 min). | Bounded by the short access TTL (configurable 1–3600 s); a token denylist is not planned for v1. |
| **Tauri version/toolchain drift** | Build failures on dev machines and CI. | CI runs fmt/clippy/tests/build and frontend typecheck/build with frozen lockfile; pin toolchains in project config. |

### Deferred hardening (Phase 8 / later)

Tracked deliberately, not forgotten:

- **Trusted-proxy client-IP handling:** accept `X-Forwarded-For` only from configured trusted proxies, and key IPv6 clients by `/64` behind Caddy. Today the limiter keys by TCP peer address only.
- **Refresh-token pruning job:** expired and revoked `refresh_tokens` rows are not pruned in Phase 1 (no background workers); migration `…0002` adds `refresh_tokens_expires_at_idx` for that future job.
- **Post-logout access-token residual window:** logout revokes the refresh-token family only; already-issued access tokens remain valid until expiry (≤ access-token TTL, default 15 min).
- **Oversized request bodies** return `400 BAD_REQUEST` (not `413 Payload Too Large`); this behavior is pinned by a test. The body limit is 1 MiB.
- **Reuse-detection telemetry:** refresh-token reuse logs a `warn!` with `user_id` and `family_id` only; richer alerting/metrics are deferred.

## 13. Related documents

- [PROTOCOL.md](PROTOCOL.md) — REST and WebSocket contracts (Phases 0–4 implemented; Phase 5+ planned), error codes, rate limits, versioning.
- [DEVELOPMENT.md](DEVELOPMENT.md) — environment, commands, migrations, testing, conventions.
- [ROADMAP.md](ROADMAP.md) — phases, acceptance criteria, backlog.
- [`context.md`](../context.md) — single-file agent/contributor quick context.
- ADRs: [0001 Modular monolith](adr/0001-modular-monolith.md) · [0002 PostgreSQL and SQLx](adr/0002-postgresql-and-sqlx.md) · [0003 UUIDv7](adr/0003-uuidv7-identifiers.md) · [0004 Auth tokens and WS tickets](adr/0004-auth-tokens-and-ws-tickets.md) · [0005 LiveKit and built-in TURN](adr/0005-livekit-and-builtin-turn.md) · [0006 Single-instance presence and event bus](adr/0006-single-instance-presence-event-bus.md) · [0007 Roles, invite registration, tombstone deletes](adr/0007-roles-invite-registration-tombstone-deletes.md) · [0008 Client strategy](adr/0008-client-strategy-pc-and-android.md)
