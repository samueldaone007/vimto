# Vimto — API and Real-Time Protocol

> **Status.** This document separates **implemented** surfaces from **planned** ones.
> - **Implemented — Phase 0:** `GET /healthz`, `GET /readyz`; error envelope and baseline error codes.
> - **Implemented — Phase 1 (Auth & users, backend + UI):** register/login/refresh/logout, `/v1/users/me`, `/v1/users/{id}`; Argon2id passwords, HS256 access JWTs, rotating refresh tokens, invite-code registration, in-process rate limiting.
> - **Implemented — Phase 2 (Communities & channels, backend + UI):** community CRUD, join by invite code, invite rotation, members/roles/ownership transfer, text and voice channels; desktop workspace with community spine, channel index, and settings tabs.
> - **Implemented — Phase 3 (Real-time core, backend only):** `POST /v1/auth/ws-ticket` and `GET /v1/ws?ticket=…` — single-use tickets, `ready` snapshot, presence with a grace window, event fan-out. **Frontend WebSocket client / presence UI is still pending.**
> - **Implemented — Phase 4 (Messaging, backend only):** send/list/edit/tombstone-delete messages, cursor pagination, read state, typing events, community-wide message fan-out. **Chat UI is still pending** (the desktop app shows a Phase 4 placeholder in text channels and an honest "arrives in a later phase" placeholder in voice channels).
> - **Planned:** friends/blocks/user search (Phase 5, in progress — not yet available), LiveKit voice (Phase 6), 1:1 calls/video (Phase 7), production deploy (Phase 8).
>
> **Wire types are authoritative in `crates/common`** (`protocol.rs` for WebSocket frames, plus the auth/user/community/message DTO modules). The Phase 0–4 contracts below are final and match the implementation; payloads for Phase 5+ describe the agreed direction and are marked *TBD* where still open. Breaking deviations must be reflected by updating this file alongside the code.

## 1. Conventions

| Topic | Rule |
| --- | --- |
| Base URL | One origin per environment (dev: `http://127.0.0.1:8080`). All public routes are prefixed `/v1`. |
| Internal routes | `/internal/*` is not public API (e.g., LiveKit webhooks) and is not covered by the `/v1` compatibility promise. |
| Format | JSON request and response bodies (`Content-Type: application/json`). Field names are `snake_case`. |
| IDs | UUID strings. Primary entities and messages use UUIDv7 (time-ordered); opaque tokens may use UUIDv4. |
| Timestamps | ISO 8601 / RFC 3339 in UTC (e.g., `2026-12-20T14:03:11.482Z`). |
| Auth | `Authorization: Bearer <access_token>` on every authenticated route. WebSocket authentication uses a single-use ticket from `POST /v1/auth/ws-ticket` instead (Sections 4.5 and 6). |
| Errors | Non-2xx responses use the JSON error envelope in Section 2. Malformed JSON → `400 BAD_REQUEST`; unknown `/v1` paths → `404 NOT_FOUND`; every `429` includes a `Retry-After` header. |
| Rate limiting | In-process sliding-window limiter keyed by client IP (from the TCP peer address; `X-Forwarded-For` is not trusted) and, for login, normalized username. Login buckets count **failed** logins only. See Section 4.6. |
| Caching | Every `/v1/*` response (success and errors) carries `Cache-Control: no-store`. `/healthz` and `/readyz` are unchanged. |
| Limits | Request bodies ≤ 1 MiB; an oversized body is rejected with `400 BAD_REQUEST` (not `413`). |
| Pagination | Cursor-based for message history: `?before=<uuid>&limit=50`. No offset pagination. |
| Extensibility | Clients must ignore unknown response fields and unknown WebSocket event/command types. New optional fields and new event types may be added without a version bump. |

## 2. Error envelope

All REST errors share one envelope:

```json
{
  "error": {
    "code": "UPPER_SNAKE_CASE",
    "message": "Human-readable explanation"
  }
}
```

- `code` is stable and machine-readable; clients branch on it.
- `message` is for humans/logs and may change; it never contains secrets, tokens, or stack traces.

### 2.1 Error codes

The error envelope and the codes below are **implemented** (`server/api/src/error.rs`), including the catch-all `404` for unknown routes. All Phase 1 auth/user routes use them. Later phases reuse these codes for equivalent conditions; any new domain-specific code uses `UPPER_SNAKE_CASE` and is added to this table. Every `429 TOO_MANY_REQUESTS` response includes a `Retry-After` header in whole seconds (exposed via CORS).

| Code | HTTP | Status | Meaning |
| --- | --- | --- | --- |
| `BAD_REQUEST` | 400 | Implemented (Phases 0–4) | Malformed JSON or failed validation: invalid username/password/display name/bio/avatar URL, invalid community or channel fields, empty or > 4000-character message, invalid message reference, malformed UUID in a path ("Invalid user ID"), voice channel used on a message/read route ("Channel is not a text channel"), owner leaving ("Owner cannot leave; transfer ownership or delete the community"), owner changing their own role via the member PATCH. |
| `UNAUTHORIZED` | 401 | Implemented (Phases 0–3) | Missing, expired, or invalid access token; failed login (always "Invalid username or password" — unknown username and wrong password are not distinguished); invalid, expired, or reused refresh token; missing/blank/invalid/expired/reused WS ticket or a disallowed `Origin` on the WebSocket upgrade (HTTP 401 before upgrade). |
| `FORBIDDEN` | 403 | Implemented (Phases 1–4) | Missing, blank, or wrong platform registration code ("Invalid registration code"); a member lacking the required role — e.g., admin touching the owner or their own role, admin kicking an admin/owner, plain member editing or deleting another user's message. Later phases: blocked or non-friend call attempt, other policy denial. |
| `NOT_FOUND` | 404 | Implemented (Phases 0–4) | Unknown route/`/v1` path, unknown user id, or a resource that does not exist or is not visible to the caller. Non-members on community-scoped routes always get 404 to hide existence; unknown community invite code → "Invalid invite code". |
| `CONFLICT` | 409 | Implemented (Phases 1–4) | Username already taken ("Username is already taken", case-insensitive); already a member ("Already a member"); duplicate channel name in a community (case-insensitive); editing a tombstoned message ("Message has been deleted"). Later phases: duplicate or reverse friend request, already friends. |
| `TOO_MANY_REQUESTS` | 429 | Implemented (Phases 1–4) | Rate limit exceeded. Always includes `Retry-After: <seconds>`; see Section 4.6. |
| `INTERNAL_SERVER_ERROR` | 500 | Implemented (Phase 0) | Unexpected server failure. Details are logged server-side and never returned; the client message is always generic. |
| `SERVICE_UNAVAILABLE` | 503 | Implemented (`/readyz` only) | Dependency unavailable. `/readyz` uses its own `{ "status", "database" }` body rather than the error envelope, since it is a probe, not an API request. |

**Visibility rule (implemented):** non-members on community-, channel-, member-, and message-scoped routes receive `404 NOT_FOUND` (existence is hidden); an authenticated member who lacks the required role receives `403 FORBIDDEN`. A `404` also covers resources that do not exist at all.

## 3. Implemented Phase 0 endpoints

These endpoints are live today. They are unauthenticated, have no `/v1` prefix, and are used for liveness/readiness checks. Unknown routes under any path return `404` with the standard `{ "error": { "code": "NOT_FOUND", "message": "..." } }` envelope.

### `GET /healthz` — liveness

Returns `200 OK` whenever the process is running and able to serve requests. It does **not** touch the database. Response body:

```json
{ "application": "vimto", "status": "healthy", "version": "<crate version>" }
```

### `GET /readyz` — readiness

Pings Postgres (`SELECT 1`, 2-second timeout). Returns `200 OK` when the database answers:

```json
{ "status": "ready", "database": "ok" }
```

Returns `503 Service Unavailable` when the query fails or times out:

```json
{ "status": "unavailable", "database": "unavailable" }
```

Other Phase 0 runtime behavior: CORS is restricted to the configured allowlist (`VIMTO_CORS_ORIGINS`; in development it defaults to the Vite/Tauri origins, while `VIMTO_ENV=production` requires it to be set explicitly or startup fails); request bodies are limited to 1 MiB; requests are traced via `tracing`. The probes do not carry the `/v1/*` `Cache-Control: no-store` header.

## 4. Authentication and users (implemented, Phases 1 and 3)

Registration is **invite-code only**: the platform registration code is configured server-side through `VIMTO_REGISTRATION_CODE` (required, non-empty) and is separate from a community's `invite_code`. Usernames are case-insensitive (`citext`). The server trims and uppercases both the submitted and the configured registration code and compares them in constant time. Passwords are hashed with Argon2id (default parameters) on a blocking thread pool; logins for unknown usernames still run a dummy Argon2id verification so timing does not reveal whether an account exists.

**Token formats and lifetimes**

| Item | Implementation |
| --- | --- |
| Access token | HS256 JWT signed with `VIMTO_JWT_SECRET` (required, ≥ 32 bytes). Claims: `sub` (user UUID), `iat`, `exp`, `iss` = `"vimto"`, `jti`, `typ` = `"access"`. TTL `VIMTO_ACCESS_TOKEN_TTL_SECS` (default `900` = 15 min). Validation leeway is `0`. Sent as `Authorization: Bearer <access_token>`; kept in client memory. |
| Refresh token | 32 random bytes, base64url-encoded without padding. Only its SHA-256 hash is stored (`refresh_tokens.token_hash`, `bytea UNIQUE`). TTL `VIMTO_REFRESH_TOKEN_TTL_DAYS` (default `30`). Rotated on every refresh; the rotation chain lives in one `family_id`. |

Clients store the refresh token in OS secure storage (desktop: OS keychain via the Tauri shell; the browser dev fallback keeps it in memory only) — never `localStorage`. Not implemented in Phase 1: password reset, email, account lockout, WS tickets.

`PublicUser` (returned everywhere a user is embedded):

```json
{ "id": "<uuidv7>", "username": "ada", "display_name": "Ada", "avatar_url": null, "bio": null, "created_at": "2026-12-21T10:15:00.000Z" }
```

Field rules enforced server-side: `username` trimmed + lowercased, 3–32 chars from `[a-z0-9_.]`, unique case-insensitively and stored lowercase; `password` 8–128 chars (not trimmed); `display_name` trimmed, 1–64 chars; `bio` ≤ 280 chars; `avatar_url` ≤ 512 chars and an absolute `http`/`https` URL with a host. Character counts are Unicode scalar values.

### 4.1 `POST /v1/auth/register` (implemented)

Creates an account. Public, rate-limited (5/hour per IP). Request:

```json
{
  "username": "ada",
  "display_name": "Ada",
  "password": "correct horse battery staple",
  "registration_code": "DEV-INVITE-CODE"
}
```

`registration_code` is optional in the request struct so a missing field is treated as an invalid code rather than a schema error. Responses:

| Status | Body / code | When |
| --- | --- | --- |
| `201` | `{ "user": PublicUser }` | Account created. **No tokens are returned.** |
| `400` | `BAD_REQUEST` | Invalid username, display name, password, or registration field types. |
| `403` | `FORBIDDEN` — "Invalid registration code" | `registration_code` missing, blank, or wrong. |
| `409` | `CONFLICT` — "Username is already taken" | Username collides case-insensitively with an existing user. |
| `429` | `TOO_MANY_REQUESTS` + `Retry-After` | Registration rate limit exceeded. |

The comparison is case-insensitive: the server trims and uppercases both the submitted and configured code. (The desktop frontend auto-uppercases the input field as a convenience.)

**Client behavior:** after a successful registration the desktop app signs the new user in automatically by calling `POST /v1/auth/login` with the same credentials. If that automatic sign-in fails (e.g., the login rate-limit bucket is already exhausted), the UI falls back to the Sign in form with the username prefilled and an explanatory banner; the account itself was still created.

### 4.2 `POST /v1/auth/login` (implemented)

Public. Failed logins are rate-limited per IP (10 per 5 minutes) and per normalized username (5 per 5 minutes; see Section 4.6). Request: `{ "username": "...", "password": "..." }`. Response `200`:

```json
{
  "access_token": "<HS256 JWT>",
  "refresh_token": "<opaque, base64url, 32 random bytes>",
  "token_type": "Bearer",
  "expires_in": 900,
  "user": PublicUser
}
```

- `expires_in` reflects the configured access-token TTL (default 900 seconds; allowed range 1–3600).
- The server stores only the SHA-256 hash of the refresh token, along with a new `family_id` and the optional `User-Agent` header value.
- Failure is always `401 UNAUTHORIZED` with message "Invalid username or password" (no user enumeration). Each invalid-credentials response records one slot in both the per-IP and per-username login buckets; an attempt that arrives when either bucket is already exhausted returns `429 TOO_MANY_REQUESTS` with `Retry-After` even if the credentials are correct.
- **Input bounds:** a username longer than 32 bytes or a password longer than 128 characters is rejected with the same generic `401 UNAUTHORIZED` before any database lookup or Argon2 work; because it is returned as invalid credentials, it is recorded as a failed login by the rate limiter. Successful logins do not consume rate-limit slots.

### 4.3 `POST /v1/auth/refresh` (implemented)

Public, rate-limited (60 per 5 minutes per IP). Request: `{ "refresh_token": "<opaque>" }`.

- On success: `200` with the **same token bundle shape as login** — new `access_token`, new `refresh_token`, `token_type: "Bearer"`, `expires_in`, and the current `user`. The presented token row is marked revoked (`revoked_at`, `last_used_at`) and linked to its replacement via `replaced_by`; the replacement row is created first in the same `family_id` so the foreign key is satisfied.
- The replacement row inherits the `user_agent` recorded on the presented row.
- On reuse of a revoked/rotated token: the **entire rotation family** (`family_id`) is revoked and the request is rejected with `401 UNAUTHORIZED`, forcing re-login on all sessions in that family. Reuse detection logs a `warn!` with `user_id` and `family_id` only (no token material).
- Unknown, malformed, or expired tokens: `401 UNAUTHORIZED`. Rate-limited attempts: `429` with `Retry-After`.

### 4.4 `POST /v1/auth/logout` (implemented)

Authenticated with the access token (`Authorization: Bearer ...`). Request: `{ "refresh_token": "<opaque>" }`. Response: `204 No Content` with an **empty body**.

- **Idempotent:** it revokes the presented refresh token only if that token belongs to the authenticated caller; an unknown, already-revoked, or another user's token still yields `204`. Subsequent refresh attempts with a revoked token fail with `401` (and trigger family revocation if it was rotated).
- **Scope:** only the presented token (one refresh-token family) is revoked. The user's other login sessions (different `family_id`s) stay active. Logging out with an already-rotated token is a no-op that leaves the current (replacement) token active.
- Already-issued access tokens remain valid until they expire (at most the access-token TTL); see the residual-window note in [ARCHITECTURE.md](ARCHITECTURE.md#12-risks-and-mitigations).
- `401 UNAUTHORIZED` is returned only for a missing/invalid/expired access token. Malformed JSON → `400 BAD_REQUEST`.

### 4.5 `POST /v1/auth/ws-ticket` (implemented, Phase 3)

Authenticated with the access token. Rate-limited per user (`ws_ticket:user`, 30 per 5 minutes per user, consume-on-request). No request body. Response `200`:

```json
{ "ticket": "<opaque single-use ticket>", "expires_in": 60 }
```

- The ticket is 32 random bytes, base64url without padding. The server keeps only its SHA-256 hash in memory (in-process `TicketStore`; single-instance, Redis adapter later).
- TTL is `VIMTO_WS_TICKET_TTL_SECS` (default 60 s, bounds 5–300); `expires_in` reflects the configured TTL.
- Tickets are single-use and consumed atomically on the WebSocket upgrade. Missing, blank, expired, unknown, or already-used tickets are rejected with `401 UNAUTHORIZED` (no upgrade).
- A user may hold at most **20** live tickets; issuing a new one beyond the cap evicts the oldest.
- Obtain a fresh ticket for every connect/reconnect. Access tokens are never put in URLs. See Section 6 for the connect flow.

### 4.6 Rate limits (implemented)

In-process sliding-window log limiter behind a `RateLimiter` trait (single-instance; Redis adapter later). The trait exposes **check / consume / record**: register and refresh consume a slot on every request; login checks both buckets before authentication and records a slot **only on invalid credentials**. Limits live on server configuration so tests can override them.

| Route | Bucket (`class`) | Key | Limit | Window | Counted |
| --- | --- | --- | --- | --- | --- |
| `POST /v1/auth/register` | `register` | Client IP | 5 | 1 hour | Every request consumes a slot |
| `POST /v1/auth/login` | `login` | Client IP | 10 | 5 minutes | Failed logins only (invalid credentials) |
| `POST /v1/auth/login` | `login:username` | Normalized username (trimmed, lowercased) | 5 | 5 minutes | Failed logins only (invalid credentials) |
| `POST /v1/auth/refresh` | `refresh` | Client IP | 60 | 5 minutes | Every request consumes a slot |
| `POST /v1/communities/join` | `join:ip` | Client IP | 10 | 5 minutes | Every request consumes a slot |
| `POST /v1/auth/ws-ticket` | `ws_ticket:user` | User id | 30 | 5 minutes | Every request consumes a slot |
| `POST /v1/channels/{id}/messages` | `message_send:user` | User id | 60 | 1 minute | Every request consumes a slot |

- **Login counts failures only:** successful logins do not consume a slot, so normal sign-ins never lock a user out. However, once either login bucket is exhausted, further attempts are rejected with `429` even when the credentials are correct, until enough recorded failures age out of the window.
- `Retry-After` is the whole seconds until the relevant window frees up (for login, until the **oldest recorded failure** leaves the window), minimum 1, exposed via CORS. Every rejected request returns `429 TOO_MANY_REQUESTS`.
- The client IP is the TCP peer address from `ConnectInfo<SocketAddr>`; `X-Forwarded-For` is deliberately **not** trusted. Behind Caddy (Phase 8) this needs trusted-proxy handling and IPv6 `/64` keying; see [ARCHITECTURE.md §12](ARCHITECTURE.md#12-risks-and-mitigations).
- Keys are scoped per bucket; the username key is hashed, and casing variants share one bucket because the username is normalized first.
- Planned later: rate limit for LiveKit token issuance (Phase 6).

## 5. REST endpoint catalogue (Phases 1–4 implemented; later phases planned)

All routes below are under `/v1` and require `Authorization: Bearer <access_token>` unless marked *public*. "Phase" is the phase that introduced (or will introduce) the route. **Rows marked Implemented (Phases 1, 2, and 4, plus `ws-ticket` from Phase 3) are final; Phase 5+ rows are planned.** Phase 3 adds no REST routes besides `POST /v1/auth/ws-ticket` (§5.1) and the WebSocket endpoint `GET /v1/ws` (§6).

### 5.1 Auth and users

| Method | Path | Phase | Notes |
| --- | --- | --- | --- |
| POST | `/v1/auth/register` | 1 | **Implemented.** Public; requires platform registration code; `201 { "user": PublicUser }` (no tokens); 5/hour/IP. See §4.1. |
| POST | `/v1/auth/login` | 1 | **Implemented.** Public; `200` token bundle (`access_token`, `refresh_token`, `token_type`, `expires_in`, `user`); failed logins rate-limited 10/5 min/IP + 5/5 min/username. See §4.2. |
| POST | `/v1/auth/refresh` | 1 | **Implemented.** Public; `200` same token bundle including `user`; rotates refresh token, revokes family on reuse; 60/5 min/IP. See §4.3. |
| POST | `/v1/auth/logout` | 1 | **Implemented.** Bearer; body `{ "refresh_token": "..." }` → `204` empty body; idempotent; revokes only the presented token if it belongs to the caller — other login sessions (other families) stay active. See §4.4. |
| POST | `/v1/auth/ws-ticket` | 3 | **Implemented.** Bearer; no body; `200 { "ticket", "expires_in" }` — single-use 60 s WS ticket (default TTL, max 20 live per user); `ws_ticket:user` 30/5 min/user. See §4.5 and §6.1. |
| GET | `/v1/users/me` | 1 | **Implemented.** Bearer; `200 { "user": PublicUser }` for the authenticated caller. |
| PATCH | `/v1/users/me` | 1 | **Implemented.** Bearer; optional `display_name`, `avatar_url`, `bio`. Omitted fields are unchanged; explicit `null` clears **only** `avatar_url` and `bio` — `"display_name": null` behaves as omitted (unchanged). Unknown fields are ignored (no mass assignment). `200 { "user": PublicUser }`; `400 BAD_REQUEST` on validation errors. |
| GET | `/v1/users/{id}` | 1 | **Implemented.** Bearer; `200 { "user": PublicUser }`. Unknown user id → `404 NOT_FOUND`; malformed UUID → `400 BAD_REQUEST` ("Invalid user ID"). |
| GET | `/v1/users?query=` | 5 | Planned. Search users by username/display name (used for friend discovery). |

Phase 1 user-response examples:

```json
{ "user": { "id": "<uuidv7>", "username": "ada", "display_name": "Ada", "avatar_url": null, "bio": null, "created_at": "2026-12-21T10:15:00.000Z" } }
```

```json
{ "display_name": "Ada Lovelace", "avatar_url": "https://example.com/ada.png", "bio": "hello" }
```

### 5.2 Friends and blocks

| Method | Path | Phase | Notes |
| --- | --- | --- | --- |
| GET | `/v1/friends` | 5 | Accepted friends. |
| GET | `/v1/friends/requests` | 5 | Pending incoming/outgoing requests. |
| POST | `/v1/friends/requests` | 5 | Send a friend request by user id/username (*TBD*). Duplicate and reverse requests are rejected (no duplicate/reverse rows). |
| POST | `/v1/friends/requests/{id}/accept` | 5 | Recipient accepts a pending request. `{id}` is the `friendships.id` of the pending request. |
| POST | `/v1/friends/requests/{id}/decline` | 5 | Recipient declines a pending request. `{id}` is the `friendships.id` of the pending request. |
| DELETE | `/v1/friends/{user_id}` | 5 | Remove an accepted friendship. |
| PUT | `/v1/blocks/{user_id}` | 5 | Block a user. |
| DELETE | `/v1/blocks/{user_id}` | 5 | Unblock a user. |

> **Note on `{id}` in friend request routes:** the pending request is represented by a `friendships` row that carries its own `id` (UUID PK). `{id}` in these routes is that row identifier; only the recipient (the user who is not `requested_by`) may accept or decline, and only while `status = 'pending'`. A unique constraint on `(user_a, user_b)` prevents duplicate and reverse-duplicate requests.

DM and call authorization requires an accepted friendship with no block between the users.

### 5.3 Communities, members, and channels (implemented, Phase 2)

| Method | Path | Phase | Notes |
| --- | --- | --- | --- |
| POST | `/v1/communities` | 2 | **Implemented.** Body `{ name, description?, icon_url? }` → `201 { "community": Community }`. Creator becomes `owner`; atomically creates default channels `general` (text, position 0) and `lounge` (voice, position 0); generates a unique 8-char `invite_code`. |
| GET | `/v1/communities` | 2 | **Implemented.** `{ "communities": [Community] }` — communities the caller belongs to, ordered by `joined_at` ASC. |
| GET | `/v1/communities/{id}` | 2 | **Implemented.** `200 { "community": Community }` (members only). |
| PATCH | `/v1/communities/{id}` | 2 | **Implemented.** Owner/admin. Optional `name` (1–64 after trim), `description` (≤ 512; explicit `null` clears), `icon_url` (≤ 512, absolute `http(s)` URL; explicit `null` clears). Omitted fields unchanged. `200 { "community": Community }`. |
| DELETE | `/v1/communities/{id}` | 2 | **Implemented.** Owner only → `204` empty body. |
| POST | `/v1/communities/join` | 2 | **Implemented.** Body `{ "invite_code": "..." }` (trimmed + uppercased). `200 { "community": Community }` with `role: "member"` and `invite_code: null`. Unknown code → `404 NOT_FOUND` "Invalid invite code"; already a member → `409 CONFLICT` "Already a member". Rate-limited `join:ip` 10/5 min/IP. |
| POST | `/v1/communities/{id}/invite/rotate` | 2 | **Implemented.** Owner/admin; replaces `invite_code` (the old code is immediately invalid) → `200 { "community": Community }`. Emits no WS event. |
| GET | `/v1/communities/{id}/members` | 2 | **Implemented.** `{ "members": [{ "user": PublicUser, "role": "owner"\|"admin"\|"member", "joined_at": "..." }] }` (members only). |
| PATCH | `/v1/communities/{id}/members/{user_id}` | 2 | **Implemented.** Body `{ "role": "owner"\|"admin"\|"member" }` → `200 { "member": CommunityMember }`; same-role is a `200` no-op. See role rules below. |
| DELETE | `/v1/communities/{id}/members/{user_id}` | 2 | **Implemented.** Leave or kick → `204` empty body. See leave/kick rules below. |
| GET | `/v1/communities/{id}/channels` | 2 | **Implemented.** `{ "channels": [Channel] }` (members only), ordered text channels then voice channels, then `position` ASC, `created_at` ASC, `id` ASC. |
| POST | `/v1/communities/{id}/channels` | 2 | **Implemented.** Owner/admin. Body `{ name, kind, topic?, position? }` → `201 { "channel": Channel }`. `name` trimmed + lowercased, 1–32 chars `[a-z0-9_-]`; `kind` `text` or `voice`; `topic` ≤ 256; `position` 0–1000, default = max existing position in that kind + 1. Duplicate name in the community (case-insensitive) → `409 CONFLICT`. |
| PATCH | `/v1/channels/{id}` | 2 | **Implemented.** Owner/admin of the channel's community. Optional `name`, `topic` (explicit `null` clears), `position` (0–1000); omitted fields unchanged → `200 { "channel": Channel }`. |
| DELETE | `/v1/channels/{id}` | 2 | **Implemented.** Owner/admin → `204` empty body. (From Phase 6, deleting a voice channel also ends its LiveKit room.) |

**Shapes**

```json
{
  "community": {
    "id": "<uuidv7>",
    "name": "Cordial Club",
    "description": null,
    "icon_url": null,
    "owner_id": "<uuidv7>",
    "invite_code": "ABCD2345",
    "role": "owner",
    "created_at": "2026-12-21T10:15:00.000Z"
  }
}
```

```json
{
  "channel": {
    "id": "<uuidv7>",
    "community_id": "<uuidv7>",
    "name": "general",
    "topic": null,
    "kind": "text",
    "position": 0,
    "created_at": "2026-12-21T10:15:00.000Z"
  }
}
```

- `Community.role` is the caller's role. `invite_code` is returned **only** to the owner and admins and is `null` for plain members.
- Invite codes are 8 characters from the alphabet `ABCDEFGHJKMNPQRSTUVWXYZ23456789` (no `I`, `L`, `O`, `0`, `1`).
- `Channel.kind` is `"text"` or `"voice"`.

**Role rules (`PATCH /v1/communities/{id}/members/{user_id}`)**

- **Owner:** may change any other member's role, including `"owner"` — that is an **ownership transfer**: the target becomes `owner` and the previous owner becomes `admin`. The owner cannot change their own role here → `400 BAD_REQUEST` (use ownership transfer instead).
- **Admin:** may set `admin` or `member` on non-owner targets only. Cannot change the owner's role or their own role → `403 FORBIDDEN`.
- Setting a member to their current role is a no-op `200` (no event emitted).

**Leave / kick rules (`DELETE /v1/communities/{id}/members/{user_id}`)**

- Self-leave is allowed for admins and members. The owner cannot leave → `400 BAD_REQUEST` "Owner cannot leave; transfer ownership or delete the community".
- The owner may remove admins and members; an admin may remove plain members only (targeting an admin or the owner → `403 FORBIDDEN`).
- The target must currently be a member → otherwise `404 NOT_FOUND`.

### 5.4 Messages and read state (implemented, Phase 4)

| Method | Path | Phase | Notes |
| --- | --- | --- | --- |
| POST | `/v1/channels/{id}/messages` | 4 | **Implemented.** Body `{ "content": "..." }` → `201 { "message": Message }`. Text channels only; members only. `content` must be non-empty after trim and ≤ 4000 Unicode characters (stored raw, not trimmed). Rate-limited `message_send:user` 60/min/user. |
| GET | `/v1/channels/{id}/messages?before=<uuid>&limit=50` | 4 | **Implemented.** `{ "messages": [Message], "next_before": "<uuid>" \| null }`, newest first. `limit` is 1–100 (default 50); `before` is a message id and returns messages strictly older than it. Text channels; members only. |
| PATCH | `/v1/messages/{id}` | 4 | **Implemented.** Body `{ "content": "..." }` (same validation as send) → `200 { "message": Message }`; sets `edited_at`. Allowed for the author or a community owner/admin (a plain member editing someone else's message → `403`; non-member → `404`; tombstoned message → `409 CONFLICT` "Message has been deleted"). |
| DELETE | `/v1/messages/{id}` | 4 | **Implemented.** Tombstone delete → `200 { "message": Message }` with `deleted_at` set and `content: null`. Author or community owner/admin. Idempotent: deleting an already-deleted message returns `200` with no further change and emits no event. |
| POST | `/v1/channels/{id}/read` | 4 | **Implemented.** Body `{ "last_read_message_id": "<uuid>" }` → `200 { "read": { "channel_id", "last_read_message_id", "updated_at" } }`. Member + text channel; the message must exist in that channel (else `400 BAD_REQUEST` "Invalid message reference"). Forward-only by UUID order: an older or equal marker returns the existing row unchanged. |

**Shapes**

```json
{
  "message": {
    "id": "<uuidv7>",
    "channel_id": "<uuidv7>",
    "author_id": "<uuidv7>",
    "author": { "id": "<uuidv7>", "username": "ada", "display_name": "Ada", "avatar_url": null, "bio": null, "created_at": "..." },
    "content": "hello",
    "created_at": "2026-12-21T14:03:11.482Z",
    "edited_at": null,
    "deleted_at": null
  }
}
```

- `Message.author` embeds the author's `PublicUser` snapshot. For tombstoned messages `content` is `null` (clients render "message deleted"); tombstones stay in history and pagination.
- **Pagination:** `GET /v1/channels/{id}/messages` returns a page ordered newest-first by UUIDv7 `id` DESC using the `(channel_id, id DESC)` index (`limit + 1` rows are fetched to compute `next_before`). `next_before` is the `id` to pass as `before` for the next (older) page, or `null` when no older messages exist.
- **Voice channels:** calling the message or read routes on a `voice` channel returns `400 BAD_REQUEST` "Channel is not a text channel" for members (non-members get `404`).

### 5.5 Voice channels

| Method | Path | Phase | Notes |
| --- | --- | --- | --- |
| POST | `/v1/channels/{id}/voice/join` | 6 | Authorizes membership, rate-limited, mints a LiveKit token scoped to room `ch:{channel_id}` with microphone publish source. Response includes the LiveKit URL and token (TTL ~10 min). |
| GET | `/v1/channels/{id}/voice/participants` | 6 | Current participants from the in-memory voice map (fed by LiveKit webhooks). Not persisted. |

### 5.6 1:1 calls

| Method | Path | Phase | Notes |
| --- | --- | --- | --- |
| POST | `/v1/calls` | 7 | Start a 1:1 call (`callee_id`, `video` flag). Requires accepted friendship and no block; callee must not be busy. Emits `call.ring`; ~30 s ring timeout. |
| POST | `/v1/calls/{id}/accept` | 7 | Callee accepts; response contains the callee's LiveKit token for `call:{call_id}` (with camera grant if `video` was set). Caller's token is issued on creation/accept as finalized in Phase 7. |
| POST | `/v1/calls/{id}/decline` | 7 | Callee declines; emits `call.declined` / `call.ended`. |
| POST | `/v1/calls/{id}/cancel` | 7 | Caller cancels before acceptance; emits `call.ended` (cancelled). |

### 5.7 Internal

| Method | Path | Phase | Notes |
| --- | --- | --- | --- |
| POST | `/internal/livekit/webhook` | 6 | LiveKit webhooks. JWT signature verified; not authenticated with user tokens; not part of `/v1`; never exposed through the public proxy. |

### 5.8 Permission matrix

Roles are per community: `owner`, `admin`, `member`. There are no per-channel overrides in v1.

| Action | Member | Admin | Owner |
| --- | :---: | :---: | :---: |
| Send messages in text channels | Yes | Yes | Yes |
| Join voice channels | Yes | Yes | Yes |
| Manage channels (create / update / delete) | No | Yes | Yes |
| Invite members / kick members | No | Yes | Yes |
| Rotate community invite code | No | Yes | Yes |
| Delete community / transfer ownership | No | No | Yes |

Direct messages and 1:1 calls additionally require an **accepted friendship** and **no block** between the users.

## 6. WebSocket protocol (implemented — Phase 3 gateway, Phase 4 events)

Wire types are authoritative in `crates/common/src/protocol.rs`. **Backend implemented; the desktop WebSocket client, presence UI, and chat UI are still pending**, so the protocol is currently exercised by the Rust integration tests (`server/api/tests/ws.rs`).

### 6.1 Connecting

1. Client calls `POST /v1/auth/ws-ticket` with its access token (Section 4.5) → `{ "ticket", "expires_in" }`.
2. Client opens `GET /v1/ws?ticket=<ticket>` with a WebSocket upgrade. If an `Origin` header is present, it must match `VIMTO_CORS_ORIGINS` (ASCII case-insensitive), otherwise the request is rejected with `401 UNAUTHORIZED` and the ticket is **not** consumed. An absent `Origin` is allowed (native clients, tests).
3. The server consumes the ticket atomically. Missing, blank, unknown, expired, or already-used tickets are rejected with `401 UNAUTHORIZED` (JSON error envelope, no WebSocket established).
4. On success the server upgrades, registers the connection, sends the `ready` snapshot to the new socket, and publishes presence to co-members.

Ticket TTL is `VIMTO_WS_TICKET_TTL_SECS` (default 60 s, bounds 5–300). Tickets live in memory (single-instance); at most 20 live tickets per user, oldest evicted. Access tokens are **never** placed in URLs or query strings; the ticket is single-use and only authorizes the upgrade. Obtain a fresh ticket for every connect/reconnect.

**Connection health and slow consumers**

| Behavior | Value |
| --- | --- |
| Server ping | Every 25 s |
| Idle timeout | No inbound frame (data or pong) for 75 s → server closes the socket |
| Event bus capacity | 1024 events per subscriber; a slow consumer that lags (`Lagged`) has its socket closed rather than silently dropping events |

A closed socket is not a terminal state: reconnect with a fresh ticket and reconcile from the new `ready` snapshot plus REST.

### 6.2 Envelope

Every WebSocket frame, in both directions, is a JSON object:

```json
{ "v": 1, "type": "message.created", "payload": { } }
```

- `v` — protocol version (integer, currently `1`).
- `type` — event (server → client) or command (client → server) name.
- `payload` — type-specific object.

Malformed JSON, unknown client commands, and frames with an unsupported `v` are **silently ignored** by the server (the connection stays open). Clients must likewise ignore unknown fields and unknown event types.

### 6.3 Delivery semantics and reconciliation

- WebSocket events are **best-effort notifications**, emitted after the database transaction commits (where there is one). There is no replay log, per-event acknowledgment, or at-least-once guarantee.
- **REST is the source of truth.** The first frame after every successful upgrade is a fresh `ready` snapshot; clients refetch REST resources for anything they cannot reconstruct from it.
- Events may duplicate state the client already has; apply them idempotently (e.g., upsert by `id`).
- Fan-out is filtered per recipient: community-scoped events go to members of that community; presence goes to users who share at least one community with the subject (plus the subject's own connections where noted below).

### 6.4 The `ready` snapshot

```json
{
  "v": 1,
  "type": "ready",
  "payload": {
    "user": { "id": "...", "username": "ada", "display_name": "Ada", "avatar_url": null, "bio": null, "created_at": "..." },
    "communities": [
      { "community": { "...": "Community as seen by the caller" }, "channels": [ { "...": "Channel" } ] }
    ],
    "online_user_ids": ["<uuid>", "..."],
    "read_state": [
      { "channel_id": "<uuid>", "last_read_message_id": "<uuid>", "updated_at": "..." }
    ]
  }
}
```

| Field | Contents |
| --- | --- |
| `user` | The authenticated `PublicUser`. |
| `communities` | Communities the caller belongs to, in `GET /v1/communities` order (`joined_at` ASC), each with its channels in REST channel order (text then voice; `position`, `created_at`, `id`). `community.invite_code` follows the REST rule (only for owner/admin). |
| `online_user_ids` | Sorted list of users currently online who share at least one community with the caller, **plus the caller themself**. |
| `read_state` | The caller's `channel_reads` rows ordered by `channel_id` ASC; may be empty. |

### 6.5 Presence

- Presence is derived from live WebSocket connections per user (`PresenceStore`, in-process, single-instance). Multiple connections per user are supported.
- `presence.updated` carries `{ "user_id": "<uuid>", "status": "online" | "offline" }`.
- **First connection:** publishes `online` to all co-members. Recipients include the user's own id, so the user's other connections learn about it; the newly connected socket itself does not receive its own `online` event.
- **Last connection closes:** a grace window starts (`VIMTO_PRESENCE_GRACE_SECS`, default 30 s, bounds 1–300). During the window the user stays online. Reconnecting inside the window cancels the offline transition with **no extra events**; if the window elapses with no connection, `offline` is published to co-members (including the user's own id).
- Presence is not persisted; an API restart drops it until clients reconnect.

### 6.6 Server → client events (implemented)

`Message` is the DTO from §5.4 (embedded `author`, `content: null` for tombstones); `Community` and `Channel` are the DTOs from §5.3.

| Type | Payload | Emitted when → recipients |
| --- | --- | --- |
| `ready` | `{ user, communities: [{ community, channels }], online_user_ids, read_state }` | Immediately after a successful upgrade → the new socket only. |
| `presence.updated` | `{ user_id, status: "online" \| "offline" }` | Presence transitions (Section 6.5). |
| `channel.created` | `{ channel: Channel }` | Channel created → all community members. |
| `channel.updated` | `{ channel: Channel }` | Channel updated → all community members. |
| `channel.deleted` | `{ id, community_id }` | Channel deleted → all community members. |
| `community.member.joined` | `{ community_id, user_id, role, joined_at }` | Community created → the creator; user joined via invite code → all current members (including the joiner). |
| `community.member.updated` | `{ community_id, user_id, role }` | Role change → the target. Ownership transfer emits two events: previous owner → `admin`, target → `owner`. |
| `community.member.removed` | `{ community_id, user_id }` | Leave or kick → remaining members and the removed user. |
| `community.updated` | `{ community_id }` | Community details changed → all members. Deliberately carries no per-recipient fields (no `invite_code`); clients refetch the community via REST. |
| `community.deleted` | `{ community_id }` | Community deleted → its member ids. |
| `message.created` | `{ message: Message }` | New message → all community members (including the sender's own connections). |
| `message.updated` | `{ message: Message }` | Message edited (`edited_at` set) → all community members. |
| `message.deleted` | `{ id, channel_id, deleted_at }` | First tombstone delete → all community members; repeated deletes emit nothing. |
| `typing.started` | `{ channel_id, user_id }` | `typing.start` accepted and not coalesced → community members excluding the sender (all of the sender's connections are excluded). |

- Invite rotation emits no event. A same-role member PATCH no-op emits nothing. Deleting an already-tombstoned message emits nothing.
- Event ordering follows the in-process broadcast; no ordering guarantee exists across different events beyond best effort.

### 6.7 Client → server commands (implemented)

| Type | Payload | Handling |
| --- | --- | --- |
| `typing.start` | `{ "channel_id": "<uuid>" }` | The caller must be a member of a **text** channel. Broadcasts are coalesced per `(user, channel)` to at most one `typing.started` per 3 s (default; internal `Config.typing_coalesce_window`, no env var, test-overridable). Invalid payloads, non-members, voice channels, and unknown command types are silently ignored. |

### 6.8 Planned events (Phase 5+ — not emitted yet)

The wire types for the friend events already exist in `crates/common/src/protocol.rs`, but nothing emits them until Phase 5 lands. Voice and call events are planned for Phases 6–7.

| Type | Phase | Payload sketch (indicative) | Meaning |
| --- | --- | --- | --- |
| `friend.request.created` | 5 | `{ id, from_user_id, to_user_id, created_at }` | Friend request → the recipient only. |
| `friendship.created` | 5 | `{ friendship: { user_a, user_b, requested_by, status, created_at, updated_at } }` | Request accepted → both users. |
| `friendship.removed` | 5 | `{ user_a, user_b }` | Declined, unfriended, or removed by a block → both users. |
| `voice.state.updated` | 6 | `{ channel_id, participants: [{ user_id, ... }] }` | Voice room participant list changed (verified LiveKit webhooks). |
| `call.ring` | 7 | `{ call_id, caller_id, callee_id, video }` | Incoming 1:1 call for the callee. |
| `call.accepted` | 7 | `{ call_id }` | Callee accepted; caller proceeds using its LiveKit token. |
| `call.declined` | 7 | `{ call_id }` | Callee declined the call. |
| `call.ended` | 7 | `{ call_id, reason }` | Call finished or aborted; `reason` indicative values: `declined`, `cancelled`, `timeout`, `ended` (final enum in Phase 7). Declines, cancels, and timeouts all end in `call.ended`. |

## 7. Versioning rules

1. **HTTP:** public routes are versioned by the `/v1` path prefix. `/internal/*` routes are unversioned and outside the compatibility promise.
2. **WebSocket:** the envelope `v` field carries the protocol version, starting at `1` and independent of the REST path version. A new envelope version is introduced only for breaking changes to the envelope itself.
3. **Additive changes are not breaking.** Adding an optional response field, a new event type, a new command type, or a new error code does not bump the version. Clients must ignore unknown fields and unknown `type` values (and must tolerate missing optional fields).
4. **Breaking changes** (renaming/removing fields, changing semantics, changing auth headers) require a new version: a new `/v2` prefix for REST and/or `v: 2` for WebSocket. The old version stays available during a migration window, after which it is removed.
5. **Never break the envelope.** Every REST error keeps `{ "error": { "code", "message" } }`; every WebSocket frame keeps `{ "v", "type", "payload" }`.
6. **Single source of truth for wire types:** Rust types in `crates/common` (`protocol.rs` and the DTO modules) define the wire protocol; update this document in the same change whenever those types change. Phase 5+ payload sketches here are indicative until their phase lands.

## 8. Open items (planned phases)

Phases 0–4 are implemented and their contracts above are final. Remaining open items:

| Item | Owning phase |
| --- | --- |
| Friend/block contracts: friend-request body fields, search response shape and its rate limit, whether a `search` bucket joins §4.6, block semantics on existing friendships | 5 |
| Exact `voice.state.updated` participant fields, `voice/join` response fields, and any call-room variant; rate limit for LiveKit token issuance | 6 |
| `call.ended` reason enum, LiveKit token delivery for caller vs. callee, `call.accepted` payload | 7 |

