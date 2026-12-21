# Vimto — API and Real-Time Protocol

> **Status.** This document separates **implemented** surfaces from **planned** ones.
> - **Implemented — Phase 0:** `GET /healthz`, `GET /readyz`; error envelope and baseline error codes.
> - **Implemented — Phase 1 (Auth & users):** `POST /v1/auth/register`, `POST /v1/auth/login`, `POST /v1/auth/refresh`, `POST /v1/auth/logout`, `GET /v1/users/me`, `PATCH /v1/users/me`, `GET /v1/users/{id}`; Argon2id passwords, HS256 access JWTs, rotating refresh tokens, invite-code registration, in-process rate limiting (Sections 4 and 5.1 are final).
> - **Planned:** everything else — communities/channels in Phase 2, the WebSocket gateway and `POST /v1/auth/ws-ticket` in Phase 3, messaging in Phase 4, friends in Phase 5, voice in Phase 6, calls in Phase 7.
>
> **Payload schemas are indicative for planned phases.** The Phase 0 and Phase 1 contracts below are final (implemented). Field names and response shapes for later phases describe the agreed direction and are **not final** until the Phase 3/4 implementation finalizes the protocol types in `crates/common`. Where a name is marked *TBD*, it is settled there. Breaking deviations must be reflected by updating this file alongside the code.

## 1. Conventions

| Topic | Rule |
| --- | --- |
| Base URL | One origin per environment (dev: `http://127.0.0.1:8080`). All public routes are prefixed `/v1`. |
| Internal routes | `/internal/*` is not public API (e.g., LiveKit webhooks) and is not covered by the `/v1` compatibility promise. |
| Format | JSON request and response bodies (`Content-Type: application/json`). Field names are `snake_case`. |
| IDs | UUID strings. Primary entities and messages use UUIDv7 (time-ordered); opaque tokens may use UUIDv4. |
| Timestamps | ISO 8601 / RFC 3339 in UTC (e.g., `2026-12-20T14:03:11.482Z`). |
| Auth | `Authorization: Bearer <access_token>` on every authenticated route. WebSocket authentication uses a short-lived ticket instead (Section 6, Phase 3). |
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
| `BAD_REQUEST` | 400 | Implemented (Phases 0–1) | Malformed JSON or failed validation (e.g., invalid username/password/display name/bio/avatar URL; malformed UUID in a path such as `GET /v1/users/{id}` → "Invalid user ID"). |
| `UNAUTHORIZED` | 401 | Implemented (Phases 0–1) | Missing, expired, or invalid access token; failed login (always "Invalid username or password" — unknown username and wrong password are not distinguished); invalid, expired, or reused refresh token. Phase 3 adds invalid/expired/reused WS tickets. |
| `FORBIDDEN` | 403 | Implemented (Phase 1) | Missing, blank, or wrong platform registration code ("Invalid registration code"). Later phases: insufficient community role, blocked or non-friend call attempt, other policy denial. |
| `NOT_FOUND` | 404 | Implemented (Phases 0–1) | Unknown route/`/v1` path, unknown user id, or a resource that does not exist or is not visible to the caller. |
| `CONFLICT` | 409 | Implemented (Phase 1) | Username already taken ("Username is already taken", case-insensitive). Later phases: duplicate or reverse friend request, already a member, already friends. |
| `TOO_MANY_REQUESTS` | 429 | Implemented (Phase 1) | Rate limit exceeded. Always includes `Retry-After: <seconds>`; see Section 4.6. |
| `INTERNAL_SERVER_ERROR` | 500 | Implemented (Phase 0) | Unexpected server failure. Details are logged server-side and never returned; the client message is always generic. |
| `SERVICE_UNAVAILABLE` | 503 | Implemented (`/readyz` only) | Dependency unavailable. `/readyz` uses its own `{ "status", "database" }` body rather than the error envelope, since it is a probe, not an API request. |

Non-member access to a community or channel may return either `403 FORBIDDEN` or `404 NOT_FOUND` depending on whether the route hides resource existence; the acceptance criterion is that non-members are rejected and never receive data.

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

## 4. Authentication and users (implemented, Phase 1; WS ticket planned for Phase 3)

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

### 4.5 `POST /v1/auth/ws-ticket` (planned — Phase 3, not implemented)

Not available in Phase 1. When Phase 3 lands: authenticated with the access token, rate-limited, no request body; mints a single-use WebSocket ticket (60 s TTL, in memory). Response `200`:

```json
{ "ticket": "<opaque single-use ticket>", "expires_in": 60 }
```

Tickets are consumed atomically on the WebSocket upgrade and cannot be reused (see Section 6).

### 4.6 Rate limits (implemented)

In-process sliding-window log limiter behind a `RateLimiter` trait (single-instance; Redis adapter later). The trait exposes **check / consume / record**: register and refresh consume a slot on every request; login checks both buckets before authentication and records a slot **only on invalid credentials**. Limits live on server configuration so tests can override them.

| Route | Key | Limit | Window | Counted |
| --- | --- | --- | --- | --- |
| `POST /v1/auth/register` | Client IP | 5 | 1 hour | Every request consumes a slot |
| `POST /v1/auth/login` | Client IP | 10 | 5 minutes | Failed logins only (invalid credentials) |
| `POST /v1/auth/login` | Normalized username (trimmed, lowercased) | 5 | 5 minutes | Failed logins only (invalid credentials) |
| `POST /v1/auth/refresh` | Client IP | 60 | 5 minutes | Every request consumes a slot |

- **Login counts failures only:** successful logins do not consume a slot, so normal sign-ins never lock a user out. However, once either login bucket is exhausted, further attempts are rejected with `429` even when the credentials are correct, until enough recorded failures age out of the window.
- `Retry-After` is the whole seconds until the **oldest recorded failure** leaves the window (minimum 1), and is exposed via CORS. Every rejected request returns `429 TOO_MANY_REQUESTS`.
- The client IP is the TCP peer address from `ConnectInfo<SocketAddr>`; `X-Forwarded-For` is deliberately **not** trusted. Behind Caddy (Phase 8) this needs trusted-proxy handling and IPv6 `/64` keying; see [ARCHITECTURE.md §12](ARCHITECTURE.md#12-risks-and-mitigations).
- Keys are scoped per route/class; the username key is hashed, and casing variants share one bucket because the username is normalized first.
- Planned later: rate limits for `POST /v1/auth/ws-ticket` (Phase 3), message send (Phase 4), and LiveKit token issuance (Phase 6).

## 5. REST endpoint catalogue (Phase 1 implemented; later phases planned)

All routes below are under `/v1` and require `Authorization: Bearer <access_token>` unless marked *public*. "Phase" is the phase that introduced (or will introduce) the route. **Phase 1 rows are implemented and final; rows for Phases 2+ are planned.**

### 5.1 Auth and users

| Method | Path | Phase | Notes |
| --- | --- | --- | --- |
| POST | `/v1/auth/register` | 1 | **Implemented.** Public; requires platform registration code; `201 { "user": PublicUser }` (no tokens); 5/hour/IP. See §4.1. |
| POST | `/v1/auth/login` | 1 | **Implemented.** Public; `200` token bundle (`access_token`, `refresh_token`, `token_type`, `expires_in`, `user`); failed logins rate-limited 10/5 min/IP + 5/5 min/username. See §4.2. |
| POST | `/v1/auth/refresh` | 1 | **Implemented.** Public; `200` same token bundle including `user`; rotates refresh token, revokes family on reuse; 60/5 min/IP. See §4.3. |
| POST | `/v1/auth/logout` | 1 | **Implemented.** Bearer; body `{ "refresh_token": "..." }` → `204` empty body; idempotent; revokes only the presented token if it belongs to the caller — other login sessions (other families) stay active. See §4.4. |
| POST | `/v1/auth/ws-ticket` | 3 | **Planned (not available in Phase 1).** Mints a single-use 60 s WS ticket; rate-limited. See §4.5 and §6.1. |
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

### 5.3 Communities, members, and channels

| Method | Path | Phase | Notes |
| --- | --- | --- | --- |
| POST | `/v1/communities` | 2 | Create a community; creator becomes `owner`. Generates a unique `invite_code`. |
| GET | `/v1/communities` | 2 | Communities the caller is a member of. |
| GET | `/v1/communities/{id}` | 2 | Community detail with caller's role (members only). |
| PATCH | `/v1/communities/{id}` | 2 | Update name/description/icon (owner/admin). |
| DELETE | `/v1/communities/{id}` | 2 | Delete community (owner only). |
| POST | `/v1/communities/join` | 2 | Join by community `invite_code`. |
| POST | `/v1/communities/{id}/invite/rotate` | 2 | Rotate the community invite code (owner/admin); old code stops working. |
| GET | `/v1/communities/{id}/members` | 2 | List members and roles (members only). |
| PATCH | `/v1/communities/{id}/members/{user_id}` | 2 | Change a member's role (owner/admin; ownership transfer is owner-only). |
| DELETE | `/v1/communities/{id}/members/{user_id}` | 2 | Kick a member / leave (owner/admin for others; self-leave allowed unless owner — *TBD details in Phase 2*). |
| GET | `/v1/communities/{id}/channels` | 2 | List channels (members only). |
| POST | `/v1/communities/{id}/channels` | 2 | Create text or voice channel (owner/admin). |
| PATCH | `/v1/channels/{id}` | 2 | Update name/topic/position (owner/admin). |
| DELETE | `/v1/channels/{id}` | 2 | Delete channel (owner/admin). Deleting a voice channel also ends its LiveKit room. |

### 5.4 Messages and read state

| Method | Path | Phase | Notes |
| --- | --- | --- | --- |
| GET | `/v1/channels/{id}/messages?before=<uuid>&limit=50` | 4 | Message history, cursor-paginated. Members only. |
| POST | `/v1/channels/{id}/messages` | 4 | Send a message (`content` ≤ 4000 chars). Members only; rate-limited. |
| PATCH | `/v1/messages/{id}` | 4 | Edit a message (`edited_at` set). Only the author or a community admin/owner. |
| DELETE | `/v1/messages/{id}` | 4 | Tombstone delete: sets `deleted_at`; clients render "message deleted". Author or community admin/owner. |
| POST | `/v1/channels/{id}/read` | 4 | Update the caller's `channel_reads.last_read_message_id`. |

**Message pagination.** `GET /v1/channels/{id}/messages` returns a page ordered newest-first (descending UUIDv7 `id`) using the `(channel_id, id DESC)` index. `next_before` is the `id` to pass as `before` for the next (older) page, or `null` when no older messages exist.

```json
{
  "messages": [
    {
      "id": "<uuidv7>",
      "channel_id": "<uuidv7>",
      "author_id": "<uuidv7>",
      "content": "hello",
      "created_at": "2026-12-20T14:03:11.482Z",
      "edited_at": null,
      "deleted_at": null
    }
  ],
  "next_before": "<uuidv7 or null>"
}
```

Tombstoned messages keep their row and position but their content is not served (clients display "message deleted"). Default `limit` is 50; the server enforces an upper bound (*TBD*).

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

## 6. WebSocket protocol (planned, Phase 3+)

### 6.1 Connecting

*(Phase 3 — this flow is not implemented in Phase 1.)*

1. Client calls `POST /v1/auth/ws-ticket` with its access token and receives a single-use ticket (60 s TTL).
2. Client opens `GET /v1/ws?ticket=<ticket>` with a WebSocket upgrade.
3. Server consumes the ticket atomically. If the ticket is missing, expired, invalid, or already used, the upgrade is refused with `401` `UNAUTHORIZED` (HTTP error, no WebSocket established). If valid, the server upgrades, registers the connection, and sends a `ready` event containing a snapshot.

Access tokens are **never** placed in URLs or query strings. The ticket is not an access token: it is single-use, expires in 60 s, and only authorizes the WebSocket upgrade. On reconnect, obtain a fresh ticket.

### 6.2 Envelope

Every WebSocket message, in both directions, is a JSON object:

```json
{ "v": 1, "type": "message.created", "payload": { } }
```

- `v` — protocol version (integer). Current version: `1`.
- `type` — event (server → client) or command (client → server) name.
- `payload` — type-specific object.

### 6.3 Delivery semantics and reconciliation

- WebSocket events are **best-effort notifications**. They are emitted in real time for connected clients, but there is no replay log, per-event acknowledgment, or at-least-once guarantee.
- **REST is the source of truth.** After any reconnect, the server sends a fresh `ready` snapshot, and clients fetch/refetch REST resources for anything they cannot reconstruct from the snapshot.
- Clients should treat events idempotently (e.g., upsert by `id`), because an event may arrive for state already fetched via REST.

### 6.4 Server → client events

Payload fields below are **indicative field sketches**; the authoritative definitions will live in `crates/common` once finalized in Phase 3/4.

| Type | Phase | Payload sketch (indicative) | Meaning |
| --- | --- | --- | --- |
| `ready` | 3 | `{ user, communities: [{ community, role, channels }], friends, read_state, presence, voice_states }` | Snapshot sent immediately after a successful upgrade; used to rebuild state on connect/reconnect. Exact composition *TBD in Phase 3*. |
| `message.created` | 4 | `{ message: { id, channel_id, author_id, content, created_at, edited_at, deleted_at } }` | A new message was posted in a channel visible to the client. |
| `message.updated` | 4 | `{ message: { ... } }` | A message was edited (`edited_at` set). |
| `message.deleted` | 4 | `{ id, channel_id, deleted_at }` | Tombstone: message was deleted; content is omitted. |
| `channel.created` | 2/3 | `{ channel: { id, community_id, name, topic, kind, position, created_at } }` | Channel created in a community the client belongs to. |
| `channel.updated` | 2/3 | `{ channel: { ... } }` | Channel name/topic/position changed. |
| `channel.deleted` | 2/3 | `{ id, community_id }` | Channel deleted (voice room ended if applicable). |
| `community.member.*` | 2/3 | `{ community_id, user_id, role?, joined_at? }` | Membership change (joined / removed or left / role updated). Concrete suffixes (e.g., `community.member.joined`, `community.member.removed`, `community.member.updated`) finalized in Phase 3. |
| `friend.request.created` | 5 | `{ id, from_user_id, to_user_id, created_at }` | Someone sent the recipient a friend request. |
| `friendship.created` | 5 | `{ friendship: { user_a, user_b, requested_by, status, created_at, updated_at } }` | A friend request was accepted; both users become friends. |
| `friendship.removed` | 5 | `{ user_a, user_b }` | A friendship (or pending request, as finalized in Phase 5) was removed/declined; delivered to both sides. |
| `presence.updated` | 3 | `{ user_id, status }` | A visible user's presence changed (connect/disconnect transitions after the grace window). Status enum finalized in Phase 3 (e.g., online/offline). |
| `voice.state.updated` | 6 | `{ channel_id, participants: [{ user_id, ... }] }` | Voice room participant list changed (driven by verified LiveKit webhooks). |
| `typing.started` | 4 | `{ channel_id, user_id }` | A user started typing in a channel; clients show a transient indicator. |
| `call.ring` | 7 | `{ call_id, caller_id, callee_id, video }` | Incoming 1:1 call for the callee. |
| `call.accepted` | 7 | `{ call_id }` | Callee accepted; caller proceeds using its LiveKit token. |
| `call.declined` | 7 | `{ call_id }` | Callee declined the call. |
| `call.ended` | 7 | `{ call_id, reason }` | Call finished or aborted; `reason` indicative values: `declined`, `cancelled`, `timeout`, `ended` (final enum in Phase 7). Declines/cancels/timeouts all end in `call.ended`. |

### 6.5 Client → server commands

| Type | Phase | Payload sketch (indicative) | Meaning |
| --- | --- | --- | --- |
| `typing.start` | 4 | `{ channel_id }` | The caller started typing in a text channel. Server validates membership and fans out `typing.started` to other channel members. Rate-limited/coalesced (finalized in Phase 4). |

Unknown command types from clients are ignored (forward compatibility), and frames with an unsupported `v` are rejected as finalized in Phase 3.

## 7. Versioning rules

1. **HTTP:** public routes are versioned by the `/v1` path prefix. `/internal/*` routes are unversioned and outside the compatibility promise.
2. **WebSocket:** the envelope `v` field carries the protocol version, starting at `1` and independent of the REST path version. A new envelope version is introduced only for breaking changes to the envelope itself.
3. **Additive changes are not breaking.** Adding an optional response field, a new event type, a new command type, or a new error code does not bump the version. Clients must ignore unknown fields and unknown `type` values (and must tolerate missing optional fields).
4. **Breaking changes** (renaming/removing fields, changing semantics, changing auth headers) require a new version: a new `/v2` prefix for REST and/or `v: 2` for WebSocket. The old version stays available during a migration window, after which it is removed.
5. **Never break the envelope.** Every REST error keeps `{ "error": { "code", "message" } }`; every WebSocket frame keeps `{ "v", "type", "payload" }`.
6. **Single source of truth for wire types:** once Phases 3/4 land, Rust types in `crates/common` define the WebSocket protocol and this document is updated in the same change whenever those types change. Until then, treat payload sketches here as indicative.

## 8. Items to finalize in implementation

The following are intentionally left open in this document and must be decided when the owning phase lands (and reflected back here):

| Item | Owning phase |
| --- | --- |
| Error code/status for later-phase domain failures (e.g., invalid community invite code, blocked/non-friend call) — follow the baseline codes until specified | 2+ |
| Exact leave/kick/ownership-transfer request shapes on member routes | 2 |
| `limit` upper bound and exact page response field names for message history | 4 |
| Concrete `community.member.*` event suffixes and payloads | 3 |
| `ready` snapshot composition; `presence.updated` status enum; unsupported-`v` handling; ticket error behavior | 3 |
| `call.ended` reason enum, LiveKit token delivery for caller vs. callee, `call.accepted` payload | 7 |
| Exact `voice.state.updated` participant fields and any call-room variant | 6 |

