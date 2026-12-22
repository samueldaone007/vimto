# Vimto — API and Real-Time Protocol

> **Status.** This document separates **implemented** surfaces from **planned** ones.
> - **Implemented — Phase 0:** `GET /healthz`, `GET /readyz`; error envelope and baseline error codes.
> - **Implemented — Phase 1 (Auth & users, backend + UI):** register/login/refresh/logout, `/v1/users/me`, `/v1/users/{id}`; Argon2id passwords, HS256 access JWTs, rotating refresh tokens, invite-code registration, in-process rate limiting.
> - **Implemented — Phase 2 (Communities & channels, backend + UI):** community CRUD, join by invite code, invite rotation, members/roles/ownership transfer, text and voice channels; desktop workspace with a single 256 px sidebar + centered stream (Modern Cordial) and settings tabs.
> - **Implemented — Phase 3 (Real-time core, backend + UI):** `POST /v1/auth/ws-ticket`, `GET /v1/ws?ticket=…`, `ready` snapshot, presence with a grace window, event fan-out; desktop WebSocket client, reconnect logic, presence indicators, and connection status.
> - **Implemented — Phase 4 (Messaging, backend + UI):** send/list/edit/tombstone-delete messages, cursor pagination, read state, typing events, community-wide message fan-out; desktop chat stream, composer, unread/read markers.
> - **Implemented — Phase 5 (Friends & profiles, backend + UI):** friend requests, friends list, blocks (`PUT/DELETE /v1/blocks/{user_id}`, `GET /v1/blocks`), user search, friendship WS events; desktop Friends view (People / Online / Requests / Blocked filters, search, presence).
> - **Implemented — Phase 6 (Voice channels, complete):** LiveKit token minting (`POST /v1/channels/{id}/voice/join`), participant list, verified LiveKit webhook (enabled by default in dev), `voice.state.updated` event, `ready.voice_states`, dev LiveKit service, production templates, and the **desktop voice UI** (`apps/desktop/src/features/voice/*`, `livekit-client` 2.26.3): explicit Join voice / Switch here with the microphone enabled only after the click, Mute, Deafen, Leave voice, roster-first ON AIR view + sidebar On Air card, circular avatars/speaking rings, compact mini-bar, and a roster merging LiveKit participants with server `voice.state.updated` / `ready.voice_states`. Real audio over the hosted deployment was exercised by the owner + friend live test (real devices/networks), which completed end-to-end; no separate quality metrics were recorded, and physical Android/Tauri checks remain pending.
> - **Implemented — Phase 7 (1:1 calls, backend + desktop UI):** `POST /v1/calls` and `accept` / `decline` / `cancel` / `end`; in-memory call registry with busy checks and a configurable ring timeout; LiveKit rooms `call:<call_id>` with microphone/camera tokens plus the `screen_share` source (in-room screen sharing); WS signaling `call.ring`, `call.accepted`, `call.declined`, `call.ended`. **Desktop call UI** (`apps/desktop/src/features/calls/*`, `livekit-client` 2.26.3 reused): Call / Video call on accepted friends, incoming Accept/Decline ring, outgoing "Calling…" with Cancel, active voice/video overlay (remote video, camera-off placeholder, muted mirrored self-view PiP, timer, Mute/Camera toggles, End call), reconnecting/ended/error states, toasts for declined/cancelled/timeout/ended, mic/camera consent only after explicit start/accept, and voice-channel exclusivity. Verified with headless Edge + fake media against the real API and real dev LiveKit (calls E2E 32/32, exclusivity 7/7, camera-denied 5/5, mic-denied 3/3), and **real-device media was exercised by the owner + friend live test on the hosted deployment**, which completed end-to-end (no separate quality metrics were recorded).
> - **Hosted deployment (live):** web app `https://vimto.duckdns.org`, API `https://api.vimto.duckdns.org`, LiveKit `wss://livekit.vimto.duckdns.org` (server `38.86.78.92`, host nginx + Let's Encrypt; repo `https://github.com/samueldaone007/vimto`). Browser sessions persist through an `HttpOnly` refresh cookie when the API runs with `VIMTO_WEB_SESSION_COOKIES=true` (Section 4.7) — **verified end-to-end in a headless-Edge clean-profile run against the hosted HTTPS site** (reload stays signed in via a silent refresh, second tab signed in, logout clears, WebSocket `ready`; see Section 4.7). The **owner + friend live test on the hosted deployment (real devices/networks)** completed end-to-end, exercising real media over the hosted LiveKit. The repo's Phase 8 Caddy-based production template remains for clean-VPS installs; the current host uses host nginx instead.
> - **Not yet verified / follow-up:** Android build and the Tauri Android WebRTC/permissions spike, macOS client (not part of v1), physical Android touch, live 30 s ring-timeout / 10 s reconnect-timeout UI waits, live 409 busy UI, real-device DM push delivery/click and live backend DM UI/WS E2E (mocked SW 17/17 + headless UI/CDP 111/111 only; audible DM tone and live voice/call-overlay switching to DMs also unverified), real-device screen capture/viewing (browser `getDisplayMedia` picker, real SFU publish/subscribe across two clients, multi-client race timing, WebView2/Tauri `getDisplayMedia`, iOS Safari remote screen playback; mocked 131/131 only; single-sharer lock is client-side), TURN/TLS on 443, trusted-proxy client-IP handling (per-IP rate-limit buckets are shared behind nginx/Caddy), a 20-virtual-user load test, a backup restore drill, host-nginx deployment files as a repo template, and the clean-VPS Caddy template deploy. No further API/WS contract changes are planned for v1.
> - **Design system:** the client uses **Vimto — Modern Cordial** (Instrument Sans + JetBrains Mono, **Meet V** mark; single 256 px sidebar + centered stream; auth segmented tabs **Sign In | Create Account** with **Registration code** on Create Account). See [design/BRAND.md](design/BRAND.md), [design/UX_SPEC.md](design/UX_SPEC.md), and [reports/modern-cordial-redesign.md](reports/modern-cordial-redesign.md). The redesign changed UI/copy only — no REST/WS protocol changes.
> - **PWA (hosted web):** `https://vimto.duckdns.org` is an installable PWA (manifest, app-shell service worker, Meet V icons; shell-only cache — cross-origin API, LiveKit `wss://`, `/v1/*`, `/internal/*`, `/sw.js` and cookies are never intercepted/cached; disabled in Tauri/dev). No API/protocol changes; see [reports/pwa.md](reports/pwa.md).
> - **Implemented — 1:1 Direct Messages + DM Web Push (friends-only, deployed):** `GET /v1/dms`, `POST /v1/dms`, `GET/POST /v1/dms/{id}/messages`, `PATCH/DELETE /v1/dms/messages/{id}`, `POST /v1/dms/{id}/read`; WS `dm.message.created|updated|deleted` + `dm.typing.started`, client `dm.typing.start` (3 s coalesce); DM Web Push payload `{"type":"dm.message","conversation_id","message_id","sender_id","sender_name","url":"/?dm=<conv>"}` (no content; TTL 3600 / Urgency normal; peer subscriptions only; SW suppresses if a window is visible; tap opens `/?dm=`); `ready` snapshot unchanged (DMs fetched via REST and refetched on reconnect). Real-device DM push delivery/tap and live backend DM UI E2E remain unverified. Hosted web build `index-DRYavxuf.js` / `index-DiEwLHDH.css` / `sw.js` 8,673 B `BUILD_ID = 73bf3068276b`.
> - **Implemented — Web Push call-ring notifications (hosted web/PWA, deployed):** optional `VAPID_*` env triple; `GET /v1/push/config`, `POST`/`DELETE /v1/push/subscriptions`; on `POST /v1/calls` the API sends a `call.ring` Web Push payload to the callee's subscriptions; `sw.js` `push`/`notificationclick` shows a notification only when no app window is visible and opens `/?call=<id>&from=<caller_id>&video=0|1` (client seeds the normal incoming ring overlay). Call-ring + DM (`dm.message`) pushes exist; real-device call-ring/DM push delivery remains unverified. See [reports/web-push.md](reports/web-push.md).
> - **Client behavior - single-sharer screen sharing (1:1 calls + voice channels, deployed):** in-room LiveKit media via `Track.Source.ScreenShare` (`"screen_share"`, **video-only**; no system/tab audio); **no new REST endpoints, DTOs, WS events, DB migrations, env vars, or dependencies** (`ready` unchanged). Backend commit `00e38aa` only adds `"screen_share"` to LiveKit token `canPublishSources` (voice channel join `["microphone","screen_share"]`; audio call `["microphone","screen_share"]`; video call `["microphone","camera","screen_share"]`; all other grants unchanged; backend tests remain **240**). Frontend commit `d130677`: Share/Stop controls where `getDisplayMedia` exists (desktop browsers; iOS/Android view-only), remote/local screen stages with pending state, roster/On Air indicators, camera/PiP restoration, cleanup on end/leave/switch/disconnect/unmount; one sharer at a time enforced **client-side** (soft lock; any remote publication disables local start; multiple remote sharers -> lexicographically smallest LiveKit identity; race -> lexicographically smaller raw `identity` wins, loser unpublishes once + calm "Someone else is already sharing." toast). Capture only on explicit click (~1280x720@24 ideal, `audio:false`); picker cancel silent, other failures toast "Couldn't share your screen. Try again." and keep call/room alive. Verified by backend token tests + headless mocked LiveKit/CDP **131/131** across 9 flows (temp harness removed); real-device capture/SFU/Tauri WebView2/iOS playback pending. Hosted web build `index-DRYavxuf.js` / `index-DiEwLHDH.css` / `sw.js` `BUILD_ID = 73bf3068276b`; desktop installers 3.06 / 2.17 MiB (11:28 local).
> - **Client behavior — audio device selection (frontend-only, deployed):** microphone/speaker choices are local to the browser/Tauri client (`src/lib/audioDevices.ts`; in-memory, reset on reload, zero web storage), passed to LiveKit via `Room` audio options and live `room.switchActiveDevice('audioinput'|'audiooutput', …)`; speaker selection is hidden where `supportsAudioOutputSelection()` is false (Safari/WebKit/iOS). There are **no new endpoints or wire/API/DB changes**; backend tests stayed 227 at that deploy (240 after DMs). Hosted web build `index-DRYavxuf.js` / `index-DiEwLHDH.css` / `sw.js` `BUILD_ID = 73bf3068276b`.
> - **Client behavior — Cordial Tones (frontend-only Web Audio sounds, deployed):** in-app cues are synthesized client-side in `src/lib/sounds.ts` (no audio files/assets, no storage, no new dependencies; `SoundSettings` in-memory, reset on reload, first-gesture `AudioContext` unlock, call-tone loops, call-active suppression). Message **mention** detection is purely client-side (`@<own username>` text token, case-insensitive) — **no server mention field/event, no new endpoints/events/DB changes, backend tests stayed 227 at that deploy (240 after DMs)**. Closed-app push notifications use the OS notification sound. Hosted web build `index-DRYavxuf.js` / `index-DiEwLHDH.css` / `sw.js` `BUILD_ID = 73bf3068276b`.
>
> **Wire types are authoritative in `crates/common`** (`protocol.rs` for WebSocket frames, plus the auth/user/community/message/friends/voice/call DTO modules). The Phase 0–7 contracts below are final, match the implementation, and were verified with fake media in headless browsers plus the owner + friend live test on the hosted deployment (real devices/networks; no separate quality metrics were recorded). Wire DTOs also include Web Push subscription/payload types in `crates/common/src/push.rs` and Direct Messages DTOs in `crates/common/src/direct.rs`. Physical Android/Tauri device checks, real-device call/DM Web Push delivery, live backend DM UI/WS E2E, and real-device screen capture/viewing (including Tauri WebView2 and iOS playback) remain pending (Tauri installer runtime also unverified). Breaking deviations must be reflected by updating this file alongside the code.

## 1. Conventions

| Topic | Rule |
| --- | --- |
| Base URL | One origin per environment (dev: `http://127.0.0.1:8080`). All public routes are prefixed `/v1`. |
| Internal routes | `/internal/*` is not public API and is not covered by the `/v1` compatibility promise. `POST /internal/livekit/webhook` authenticates with a LiveKit-signed JWT (API secret), never a user access token. |
| Format | JSON request and response bodies (`Content-Type: application/json`). Field names are `snake_case`. |
| IDs | UUID strings. Primary entities and messages use UUIDv7 (time-ordered); opaque tokens may use UUIDv4. |
| Timestamps | ISO 8601 / RFC 3339 in UTC (e.g., `2026-12-20T14:03:11.482Z`). |
| Auth | `Authorization: Bearer <access_token>` on every authenticated route. WebSocket authentication uses a single-use ticket from `POST /v1/auth/ws-ticket` instead (Sections 4.5 and 6). |
| Web sessions (cookie mode) | Hosted web builds may keep the **refresh** token in a server-set `HttpOnly; Secure; SameSite=Lax` cookie (`vimto_refresh`, `Path=/v1/auth`) instead of JavaScript-accessible storage (server flag `VIMTO_WEB_SESSION_COOKIES=true`; web build flag `VITE_WEB_COOKIE_SESSIONS=true`). Access tokens stay in memory as Bearer tokens. Tauri/native clients always use the OS keyring + body-token flow (Section 4.7). |
| CORS | Explicit origin allowlist from `VIMTO_CORS_ORIGINS` (never wildcard). Allowed origins are echoed, `Authorization`/`Content-Type`/`Accept` are allowed, `Retry-After` and `Access-Control-Allow-Credentials: true` are exposed so the allowlisted web origin can send the refresh cookie. |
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
| `BAD_REQUEST` | 400 | Implemented (Phases 0–7) | Malformed JSON or failed validation: invalid username/password/display name/bio/avatar URL, invalid community or channel fields, empty or > 4000-character message, invalid message reference, malformed UUID in a path ("Invalid user ID"), voice channel used on a message/read route ("Channel is not a text channel"), text channel used on a voice join ("Channel is not a voice channel"), owner leaving ("Owner cannot leave; transfer ownership or delete the community"), owner changing their own role via the member PATCH, friend request to self, calling yourself ("Cannot call yourself"), blank or > 64-character user search query, opening a DM with yourself ("Cannot message yourself"), DM read marker from another conversation ("Message does not belong to this conversation"), unparseable LiveKit webhook payload; `POST /v1/auth/refresh` or `/logout` with no refresh token while cookie mode is disabled ("refresh_token is required"). |
| `UNAUTHORIZED` | 401 | Implemented (Phases 0–7) | Missing, expired, or invalid access token; failed login (always "Invalid username or password" — unknown username and wrong password are not distinguished); invalid, expired, or reused refresh token; `POST /v1/auth/refresh` with no refresh token while cookie mode is enabled ("Authentication is required"); a cookie-token refresh/logout whose `Origin` header is missing or not on the CORS allowlist ("Origin is not allowed", no state change); missing/blank/invalid/expired/reused WS ticket or a disallowed `Origin` on the WebSocket upgrade (HTTP 401 before upgrade); missing, invalid, wrong-issuer, or expired LiveKit webhook JWT (`/internal/livekit/webhook`). |
| `FORBIDDEN` | 403 | Implemented (Phases 1–7) | Missing, blank, or wrong platform registration code ("Invalid registration code"); a member lacking the required role — e.g., admin touching the owner or their own role, admin kicking an admin/owner, plain member editing or deleting another user's message; friendship/block policy denials ("Cannot send a friend request to this user" when blocked either way; "Cannot accept this request" when blocked; requester trying to accept/decline their own request); call policy denials ("You can only call friends" when not accepted friends or blocked either way; wrong-participant actions "Only the callee can accept this call", "Only the callee can decline this call", "Only the caller can cancel this call"); DM policy denials ("You can only message friends" when not accepted friends or blocked either way; "Only the author can edit this message", "Only the author can delete this message"). |
| `NOT_FOUND` | 404 | Implemented (Phases 0–7) | Unknown route/`/v1` path, unknown user id, or a resource that does not exist or is not visible to the caller. Non-members on community-scoped routes (including voice routes) always get 404 to hide existence; unknown community invite code → "Invalid invite code"; unknown user on a friend request; unknown or non-participant friend request; removing a friendship that is not accepted; unknown/finished call or non-participant → "Call not found"; unknown call target → "User not found" (also unknown DM recipient); unknown or non-participant DM conversation -> "Conversation not found"; unknown or non-participant DM message -> "Message not found". |
| `CONFLICT` | 409 | Implemented (Phases 1–7) | Username already taken ("Username is already taken", case-insensitive); already a member ("Already a member"); duplicate channel name in a community (case-insensitive); editing a tombstoned message ("Message has been deleted"); friendship conflicts ("Friend request already sent", "This user already sent you a friend request", "Already friends", "Friend request is no longer pending"); call conflicts ("You are already in a call", "User is busy", "Call is no longer ringing", "Call has not been accepted"); DM edit tombstone ("Message has been deleted"). |
| `TOO_MANY_REQUESTS` | 429 | Implemented (Phases 1–7) | Rate limit exceeded. Always includes `Retry-After: <seconds>`; see Section 4.6. |
| `INTERNAL_SERVER_ERROR` | 500 | Implemented (Phase 0) | Unexpected server failure. Details are logged server-side and never returned; the client message is always generic. |
| `SERVICE_UNAVAILABLE` | 503 | Implemented (`/readyz`, Web Push disabled) | Dependency unavailable / Web Push not configured: `POST`/`DELETE /v1/push/subscriptions` return the standard error envelope "Web push is not enabled" when the VAPID triple is unset (`GET /v1/push/config` still returns `200 { enabled: false, public_key: null }`); `/readyz` uses its own `{ "status", "database" }` body rather than the error envelope, since it is a probe, not an API request. |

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

Tauri/native clients store the refresh token in OS secure storage (OS keychain via the Tauri shell; a plain browser dev fallback keeps it in memory only) — never `localStorage`. For the hosted web build, the server can instead keep the refresh token in an `HttpOnly; Secure; SameSite=Lax` cookie so it is never accessible to JavaScript (Section 4.7). Not implemented in v1: password reset, email, account lockout.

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

**Client behavior:** after a successful registration the desktop app signs the new user in automatically by calling `POST /v1/auth/login` with the same credentials. If that automatic sign-in fails (e.g., the login rate-limit bucket is already exhausted), the UI falls back to the Sign In form with the username prefilled and an explanatory banner; the account itself was still created.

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
- **Cookie mode (`VIMTO_WEB_SESSION_COOKIES=true`):** a successful login additionally sets `Set-Cookie: vimto_refresh=<43-char opaque token>; HttpOnly; Secure; SameSite=Lax; Path=/v1/auth; Max-Age=<refresh TTL seconds>`. The JSON body is unchanged — it still contains `refresh_token` so native clients keep working. No other route (register, ws-ticket, etc.) ever sets a cookie.

### 4.3 `POST /v1/auth/refresh` (implemented)

Public, rate-limited (60 per 5 minutes per IP). Request body: `{ "refresh_token": "<opaque>" }`, or `{}` when the refresh token travels in the cookie (the DTO field is optional; an empty string or `null` counts as absent). See Section 4.7 for the cookie mode.

- **Token resolution:** a non-empty body `refresh_token` always wins (native/body-token path; no `Origin` header required). Otherwise, when the server runs with `VIMTO_WEB_SESSION_COOKIES=true`, the `vimto_refresh` cookie is used. With neither: `401 UNAUTHORIZED` when cookie mode is enabled, `400 BAD_REQUEST` "refresh_token is required" when it is disabled.
- **Cookie-path check:** a refresh authenticated by the cookie requires an `Origin` header that is present and matches the CORS allowlist (`VIMTO_CORS_ORIGINS`, ASCII case-insensitive); otherwise the request is rejected with `401 UNAUTHORIZED` "Origin is not allowed" and **no state changes**.
- On success: `200` with the **same token bundle shape as login** — new `access_token`, new `refresh_token`, `token_type: "Bearer"`, `expires_in`, and the current `user`. The presented token row is marked revoked (`revoked_at`, `last_used_at`) and linked to its replacement via `replaced_by`; the replacement row is created first in the same `family_id` so the foreign key is satisfied. When cookie mode is enabled, the response also sets a fresh `vimto_refresh` cookie with the new token (on both the body and cookie paths).
- The replacement row inherits the `user_agent` recorded on the presented row.
- On reuse of a revoked/rotated token: the **entire rotation family** (`family_id`) is revoked and the request is rejected with `401 UNAUTHORIZED`, forcing re-login on all sessions in that family. Reuse detection logs a `warn!` with `user_id` and `family_id` only (no token material).
- Unknown, malformed, or expired tokens: `401 UNAUTHORIZED`. When cookie mode is enabled, **any `401` from the refresh itself** (invalid, expired, or reused token) also carries the clearing cookie `vimto_refresh=; HttpOnly; Secure; SameSite=Lax; Path=/v1/auth; Max-Age=0`. Rate-limited attempts: `429` with `Retry-After`.

### 4.4 `POST /v1/auth/logout` (implemented)

Authenticated with the access token (`Authorization: Bearer ...`). Request body: `{ "refresh_token": "<opaque>" }`, or `{}` in cookie mode (the field is optional; empty/`null` counts as absent). Response: `204 No Content` with an **empty body**.

- **Token resolution:** same as refresh — a non-empty body token wins; otherwise the `vimto_refresh` cookie is used when cookie mode is enabled; otherwise the request is missing a token. Missing token: `400 BAD_REQUEST` "refresh_token is required" when cookie mode is disabled; when cookie mode is enabled it is treated as a no-op revoke and still returns `204` + clearing cookie.
- **Cookie-path check:** a cookie-authenticated logout requires an `Origin` header that is present and on the CORS allowlist, else `401 UNAUTHORIZED` "Origin is not allowed" (no state change).
- **Cookie clearing:** with cookie mode enabled, every successful `204` clears the cookie (`Max-Age=0`, same attributes).
- **Idempotent:** it revokes the presented refresh token only if that token belongs to the authenticated caller; an unknown, already-revoked, or another user's token still yields `204`. Subsequent refresh attempts with a revoked token fail with `401` (and trigger family revocation if it was rotated).
- **Scope:** only the presented token (one refresh-token family) is revoked. The user's other login sessions (different `family_id`s) stay active. Logging out with an already-rotated token is a no-op that leaves the current (replacement) token active.
- Already-issued access tokens remain valid until they expire (at most the access-token TTL); see the residual-window note in [ARCHITECTURE.md](ARCHITECTURE.md#12-risks-and-mitigations).
- A missing/invalid/expired **access token** still returns `401 UNAUTHORIZED` (logout always requires Bearer). Malformed JSON → `400 BAD_REQUEST`.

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
| `POST /v1/friends/requests` | `friend_request:user` | User id | 20 | 1 hour | Every request consumes a slot |
| `GET /v1/users?query=` | `user_search:user` | User id | 60 | 1 minute | Every request consumes a slot |
| `POST /v1/channels/{id}/voice/join` | `voice_join:user` | User id | 30 | 5 minutes | Every request consumes a slot |
| `POST /v1/calls` | `call_create:user` | User id | 30 | 5 minutes | Every request consumes a slot |
| `POST /v1/push/subscriptions` | `push_subscribe:user` | User id | 20 | 1 hour | Every request consumes a slot |
| `POST /v1/dms` | `dm_open:user` | User id | 60 | 1 hour | Every request consumes a slot |
| `POST /v1/dms/{id}/messages` | `dm_send:user` | User id | 60 | 1 minute | Every request consumes a slot |

- **Login counts failures only:** successful logins do not consume a slot, so normal sign-ins never lock a user out. However, once either login bucket is exhausted, further attempts are rejected with `429` even when the credentials are correct, until enough recorded failures age out of the window.
- `Retry-After` is the whole seconds until the relevant window frees up (for login, until the **oldest recorded failure** leaves the window), minimum 1, exposed via CORS. Every rejected request returns `429 TOO_MANY_REQUESTS`.
- The client IP is the TCP peer address from `ConnectInfo<SocketAddr>`; `X-Forwarded-For` is deliberately **not** trusted. Behind Caddy this needs trusted-proxy handling and IPv6 `/64` keying — a known Phase 8 limitation (see [ARCHITECTURE.md §12](ARCHITECTURE.md#12-risks-and-mitigations)); until then, IP-keyed limits behind the proxy are effectively shared.
- Keys are scoped per bucket; the username key is hashed, and casing variants share one bucket because the username is normalized first.
- No further rate limits are planned in v1.

### 4.7 Web session cookies (hosted web builds — implemented)

Hosted browser deployments (e.g. `https://vimto.duckdns.org` → `https://api.vimto.duckdns.org`) can keep the refresh token in a server-managed cookie so it never exists in JavaScript, while Tauri/native clients keep the OS keyring + body-token flow unchanged.

**Server flag:** `VIMTO_WEB_SESSION_COOKIES` — optional boolean, default `false` (`true`/`1` enable; `false`/`0`/blank disable; any other value is a startup config error).

| Aspect | Behavior when enabled |
| --- | --- |
| Login | `POST /v1/auth/login` sets `vimto_refresh=<43-char token>; HttpOnly; Secure; SameSite=Lax; Path=/v1/auth; Max-Age=<refresh TTL seconds>`; the JSON body is unchanged (still returns `refresh_token`). |
| Refresh | `POST /v1/auth/refresh` accepts `{}` (or a body token, which wins). Cookie-token refresh requires an `Origin` header present and on the CORS allowlist (else `401 UNAUTHORIZED` "Origin is not allowed", no state change). Success rotates the token and sets a fresh cookie; any `401` from the refresh itself (invalid, expired, or reused token) also returns the clearing cookie (`Max-Age=0`). No token → `401` when enabled (`400` as before when disabled). |
| Logout | `POST /v1/auth/logout` accepts `{}`; cookie-only logout requires the `Origin` allowlist check (else `401`); every successful `204` clears the cookie; with no token it is an idempotent no-op returning `204` + clearing cookie. The Bearer access token is still required. |
| Other routes | Register, ws-ticket, and every non-auth route never set cookies. |
| CORS | `allow_credentials(true)` with the explicit origin allowlist (never wildcard); allowed preflights echo the origin and `Access-Control-Allow-Credentials: true`; `Retry-After` stays exposed. |
| CSRF posture | The refresh cookie only targets `/v1/auth` and is `SameSite=Lax`; cookie-authenticated refresh/logout additionally require an `Origin` header that matches the allowlist (absent or foreign `Origin` → `401`). Access tokens stay in memory and are sent as `Authorization: Bearer`, never via cookies. |

**Web client** (build flag `VITE_WEB_COOKIE_SESSIONS=true`, string; ignored inside Tauri, which always uses keyring + body tokens):

- Every API request uses `credentials: 'include'`.
- The refresh token is never stored or read in JavaScript; startup restore calls `POST /v1/auth/refresh` with `{}`; a `401` triggers a single-flight cookie refresh and retries the failed request.
- Logout sends `{}` (refreshing once and retrying if the access token had already expired) and clears local state.
- The UI note reads "This session is kept by a secure HttpOnly cookie in this browser."; the browser-preview memory-only notes are hidden in this mode.
- Flag off (plain browser dev) is unchanged: memory-only refresh token for the preview; native/Tauri keeps the OS keyring + body-token flow.

**Hosted example:** `VITE_API_URL=https://api.vimto.duckdns.org VITE_WEB_COOKIE_SESSIONS=true pnpm --dir apps/desktop build` with the API running `VIMTO_WEB_SESSION_COOKIES=true` and `https://vimto.duckdns.org` in `VIMTO_CORS_ORIGINS`.

**Verified on the hosted site:** API tests (`web_sessions`, 6 integration tests) + hosted curl-over-HTTPS checks (preflight `Access-Control-Allow-Credentials: true`; login `Set-Cookie` exact attributes; cookie refresh `{}` + `Origin` rotates; missing `Origin` → 401; stale-cookie reuse → 401 + clearing cookie + family revoked; cookie logout 204 + clear; native body-token refresh without `Origin` still 200), plus a **headless-Edge clean-profile reload E2E** against `https://vimto.duckdns.org`: first visit shows a quiet Login; startup `POST /v1/auth/refresh {}` with credentials → 401; register with invite code → auto login setting `vimto_refresh=…; HttpOnly; Secure; SameSite=Lax; Path=/v1/auth; Max-Age=2592000`; **reload stays signed in** (silent 200 refresh, no Login flash); a second tab is signed in; creating a community and sending a message work after reload; a synthetic 401 triggers one cookie refresh and the retry succeeds; logout → 204 + clearing cookie and reload stays signed out; `/v1/auth/ws-ticket` + `wss` connect + `ready` (status Live); `document.cookie` is empty; 0 console errors.

### 4.8 Web Push subscriptions and push payloads (implemented)

Optional Web Push is enabled only when all three VAPID env vars are set: `VAPID_PUBLIC_KEY` (base64url 65-byte uncompressed P-256 point, 87 chars, on-curve validated/normalized), `VAPID_PRIVATE_KEY` (base64url raw 32-byte scalar, 43 chars, must match the public key; never commit), and `VAPID_SUBJECT` (`mailto:…` or `https://…`). Blank = unset; partial/invalid = startup config error. All `/v1/push/*` routes require Bearer auth (tokenless → `401 UNAUTHORIZED`) and send `Cache-Control: no-store`.

| Method | Path | Rate limit | Contract |
| --- | --- | --- | --- |
| GET | `/v1/push/config` | — | `200 { "enabled": boolean, "public_key": string \| null }` — always `200`; `public_key` is the normalized 87-char key when enabled. |
| POST | `/v1/push/subscriptions` | `push_subscribe:user` 20/hour/user (`429` + `Retry-After`) | Body `{ "endpoint": "https://…", "keys": { "p256dh": "…", "auth": "…" } }` (standard `PushSubscription.toJSON()`; extra fields ignored). Validation: `https://` URL ≤2048 chars; `p256dh` decodes to 65 bytes starting `0x04`; `auth` decodes to 16 bytes (base64url, lenient padding); invalid → `400 BAD_REQUEST`. Upsert by `endpoint_hash` = SHA-256(endpoint): reassigns the row to the current user on conflict and keeps `id`/`created_at`; trims to **max 10 per user** (oldest `updated_at` evicted in the same transaction). `201 { "subscription": { "id": "<uuid>", "created_at": "<rfc3339>" } }`; disabled → `503 SERVICE_UNAVAILABLE` ("Web push is not enabled"). |
| DELETE | `/v1/push/subscriptions` | — | Body `{ "endpoint": "https://…" }` → `204` empty body, idempotent, deletes only the caller's row; invalid → `400 BAD_REQUEST`; disabled → `503 SERVICE_UNAVAILABLE`. |

**Call-ring dispatch payload:** on successful `POST /v1/calls`, a background task pushes to all of the callee's stored subscriptions (never the caller's) with TTL 60 / Urgency high, encrypted per RFC 8291 `aes128gcm` and authorized with RFC 8292 VAPID ES256 (`Authorization: vapid t=<jwt>, k=<public_key>`, `aud` endpoint origin, `exp` +12 h, `sub` VAPID_SUBJECT):

```json
{
  "type": "call.ring",
  "call_id": "<call_id>",
  "caller_id": "<caller_uuid>",
  "caller_name": "<display name>",
  "video": false,
  "url": "/?call=<call_id>&from=<caller_id>&video=0"
}
```

`404`/`410` from the push service deletes that subscription row; other failures are logged with ids only and never fail the REST call.

**DM dispatch payload (`dm.message`, implemented):** on successful `POST /v1/dms/{id}/messages` only, a background task pushes to **the peer's subscriptions only** (no pushes for edits/deletes/typing/reads; skipped when disabled or no subscriptions) with TTL **3600** and Urgency **normal**, encrypted/authorized the same way. Payload plaintext JSON (no message content):

```json
{
  "type": "dm.message",
  "conversation_id": "<conversation_id>",
  "message_id": "<message_id>",
  "sender_id": "<sender_uuid>",
  "sender_name": "<display name>",
  "url": "/?dm=<conversation_id>"
}
```

`404`/`410` deletes that subscription row; other failures are logged with ids only and never fail REST. Only `call.ring` and `dm.message` pushes exist (no friend-request pushes or notification action buttons yet).

**Service worker & client seeds (hosted web/PWA):** `sw.js` handles both push types and suppresses OS notifications when any app window client is visible. `call.ring` shows the call notification (`Incoming voice/video call — tap to answer`, tag `call-<id>`, `requireInteraction`, data URL); `dm.message` shows title `sender_name || 'Vimto'`, body `New message — tap to open`, tag `dm-<conversation_id>`, `renotify: true`, no `requireInteraction`, data URL `/?dm=<conversation_id>` (no message content is in the payload; closed-app sound is the OS default). `notificationclick` closes the notification and focuses an existing client or opens the target URL. After login, the app consumes `/?call=<uuid>&from=<uuid>&video=0|1` once (clears query with `history.replaceState`, fetches caller, seeds the normal incoming ring overlay; Accept/Decline use existing endpoints, duplicate WS `call.ring` ignored, 404/409 shows “This call has ended.”, seeded-only fallback “Missed call.” after ~35 s, no mic/camera before Accept). `/?dm=<uuid>` is consumed after auth + DM list ready (clears query with `replaceState(pathname)` and opens the chat, or toast “Conversation not found.”; call seed has priority). Real-device call-ring and DM push delivery/tap remain unverified; see [reports/web-push.md](reports/web-push.md) and [ARCHITECTURE.md §7.8](ARCHITECTURE.md#78-direct-messages-11-friends-only--implemented).

### 4.9 Direct messages (1:1, friends-only — implemented)

Bearer auth on all routes (`/v1`, `Cache-Control: no-store`); tokenless → `401 UNAUTHORIZED`; malformed bodies/UUIDs/cursors/limits → `400 BAD_REQUEST`; unknown or non-participant conversation → `404 NOT_FOUND` ("Conversation not found"); message not found/non-participant → `404 NOT_FOUND` ("Message not found").

**DTOs:**

- `DirectConversation { id, peer: PublicUser, created_at, last_message_at, last_message: DirectMessage | null, last_read_message_id, unread_count }`
- `DirectMessage { id, conversation_id, author_id, author: PublicUser, content: string | null, created_at, edited_at, deleted_at }`
- `DirectRead { conversation_id, last_read_message_id, updated_at }`
- Wrappers: `{conversation}`, `{conversations}`, `{message}`, `{messages, next_before}`, `{read}`.

**Endpoints:**

| Method | Path | Rate limit | Contract |
| --- | --- | --- | --- |
| GET | `/v1/dms` | — | `200 { conversations }` sorted `COALESCE(last_message_at, created_at) DESC, id DESC`. Includes empty conversations and history after unfriend/block; peer is public; `last_message` preview includes tombstones; `unread_count` = peer non-deleted messages with id > caller's `last_read_message_id`. |
| POST | `/v1/dms` | `dm_open:user` 60/hour/user (`429` + `Retry-After`) | Body `{ "user_id": "<uuid>" }` → `201` new / `200` existing `{ conversation }`. Self → `400 "Cannot message yourself"`; unknown user → `404 "User not found"`; not accepted friends or a block either direction → `403 "You can only message friends"`. Canonical pair `(user_a < user_b)` serialized with `pg_advisory_xact_lock`; new conversation has null last fields/unread 0. |
| GET | `/v1/dms/{id}/messages` | — | `?before=<uuid>&limit=` (1–100, default 50) → `200 { messages, next_before }` newest-first `id DESC`, exclusive cursor, tombstones included. |
| POST | `/v1/dms/{id}/messages` | `dm_send:user` 60/min/user (`429` + `Retry-After`) | Body `{ "content": "..." }` → `201 { message }`. Same validation as channel messages (trimmed non-empty ≤4000); participant only and must still be accepted friends + no block else `403 "You can only message friends"`; updates `last_message_at`; emits `dm.message.created` to both; asynchronous push to peer only. |
| PATCH | `/v1/dms/messages/{id}` | — | Body `{ "content": "..." }` → `200 { message }` (sets content/edited_at). Author only (`403 "Only the author can edit this message"`); unknown/non-participant `404 "Message not found"`; tombstoned `409 "Message has been deleted"`; author may edit after unfriend/block. Emits `dm.message.updated`. |
| DELETE | `/v1/dms/messages/{id}` | — | `200 { message }` tombstone (`content: null`, `deleted_at`); author only (`403 "Only the author can delete this message"`), 404 like above; idempotent (already tombstoned → 200, no event). Emits `dm.message.deleted { id, conversation_id, deleted_at }` on first delete. |
| POST | `/v1/dms/{id}/read` | — | Body `{ "last_read_message_id": "<uuid>" }` → `200 { read }`, forward-only (reuses `should_advance_read`; older marker returns stored value). Message absent/other conversation → `400 "Message does not belong to this conversation"`; participant only `404`. |

**Access rules:** opening and sending require an accepted friendship and no block in either direction; existing conversations/history remain listed/readable read-only after unfriend/block (own edit/delete still allowed); 1:1 only (no group DMs or attachments); no backend mention system; `ready` snapshot is unchanged (client fetches `GET /v1/dms` via REST and refetches on reconnect).

**WebSocket events:** `dm.message.created { message }`, `dm.message.updated { message }`, `dm.message.deleted { id, conversation_id, deleted_at }` to both participants' connections; `dm.typing.started { conversation_id, user_id }` to the peer only. **Client command:** `dm.typing.start { conversation_id }` — participant + accepted friends + no block, malformed ignored, coalesced per `(user, conversation)` at 3 s, broadcast to the other participant only; existing channel `typing.start` unchanged.

**DM Web Push (implemented; reuses VAPID config, no new env):** on DM create, async best-effort push to peer subscriptions only; payload `{"type":"dm.message","conversation_id","message_id","sender_id","sender_name","url":"/?dm=<conversation_id>"}` (no message content); TTL **3600**, Urgency **normal** (call.ring stays TTL 60/high). `404`/`410` prunes the subscription; failures logged ids-only and never fail REST. SW suppresses the OS notification if any app window is visible; otherwise shows title `sender_name || 'Vimto'`, body `New message — tap to open`, tag `dm-<conversation_id>`, `renotify: true`, no `requireInteraction`, data URL `/?dm=<id>`; notification click focuses/opens `/?dm=`. The client clears `/?dm=` via `history.replaceState(pathname)` after auth/list ready and opens the chat (or shows “Conversation not found.”); call seed has priority. Real-device DM push delivery/tap remains unverified.

## 5. REST endpoint catalogue (Phases 1–7 + Web Push + DMs implemented)

All routes below are under `/v1` and require `Authorization: Bearer <access_token>` unless marked *public*. "Phase" is the phase that introduced the route. **Rows marked Implemented (Phases 1–7) are final; every route in this catalogue is live.** Phase 3 adds `POST /v1/auth/ws-ticket` (§5.1) and the WebSocket endpoint `GET /v1/ws` (§6); Phase 6 adds the voice routes (§5.5) and the internal LiveKit webhook (§5.7); Phase 7 adds the call routes (§5.6).

### 5.1 Auth and users

| Method | Path | Phase | Notes |
| --- | --- | --- | --- |
| POST | `/v1/auth/register` | 1 | **Implemented.** Public; requires platform registration code; `201 { "user": PublicUser }` (no tokens); 5/hour/IP. See §4.1. |
| POST | `/v1/auth/login` | 1 | **Implemented.** Public; `200` token bundle (`access_token`, `refresh_token`, `token_type`, `expires_in`, `user`); failed logins rate-limited 10/5 min/IP + 5/5 min/username. With `VIMTO_WEB_SESSION_COOKIES=true` the response also sets the `vimto_refresh` HttpOnly cookie (§4.7). See §4.2. |
| POST | `/v1/auth/refresh` | 1 | **Implemented.** Public; body `{ "refresh_token": "..." }` or `{}` in cookie mode (body token wins); `200` same token bundle including `user`; rotates refresh token, revokes family on reuse; 60/5 min/IP; cookie-token path requires an allowlisted `Origin`; with cookie mode enabled, success sets a fresh cookie and a refresh `401` clears it. See §4.3 and §4.7. |
| POST | `/v1/auth/logout` | 1 | **Implemented.** Bearer; body `{ "refresh_token": "..." }` or `{}` in cookie mode → `204` empty body; idempotent; revokes only the presented token if it belongs to the caller — other login sessions (other families) stay active. Cookie-token path requires an allowlisted `Origin`; with cookie mode enabled every `204` clears the cookie. See §4.4 and §4.7. |
| POST | `/v1/auth/ws-ticket` | 3 | **Implemented.** Bearer; no body; `200 { "ticket", "expires_in" }` — single-use 60 s WS ticket (default TTL, max 20 live per user); `ws_ticket:user` 30/5 min/user. See §4.5 and §6.1. |
| GET | `/v1/users/me` | 1 | **Implemented.** Bearer; `200 { "user": PublicUser }` for the authenticated caller. |
| PATCH | `/v1/users/me` | 1 | **Implemented.** Bearer; optional `display_name`, `avatar_url`, `bio`. Omitted fields are unchanged; explicit `null` clears **only** `avatar_url` and `bio` — `"display_name": null` behaves as omitted (unchanged). Unknown fields are ignored (no mass assignment). `200 { "user": PublicUser }`; `400 BAD_REQUEST` on validation errors. |
| GET | `/v1/users/{id}` | 1 | **Implemented.** Bearer; `200 { "user": PublicUser }`. Unknown user id → `404 NOT_FOUND`; malformed UUID → `400 BAD_REQUEST` ("Invalid user ID"). |
| GET | `/v1/users?query=` | 5 | **Implemented.** Bearer. `{ "users": [PublicUser] }` — case-insensitive substring search (`ILIKE`) over username and display name, with `%`, `_`, and `\` matched literally; excludes the caller and anyone blocked in either direction; at most 20 results, prefix matches first, then `username` ASC. Blank or > 64-character query → `400 BAD_REQUEST`. Rate-limited `user_search:user` 60/min/user. Clients URL-encode the query. |

Phase 1 user-response examples:

```json
{ "user": { "id": "<uuidv7>", "username": "ada", "display_name": "Ada", "avatar_url": null, "bio": null, "created_at": "2026-12-21T10:15:00.000Z" } }
```

```json
{ "display_name": "Ada Lovelace", "avatar_url": "https://example.com/ada.png", "bio": "hello" }
```

### 5.2 Friends and blocks (implemented, Phase 5)

| Method | Path | Phase | Notes |
| --- | --- | --- | --- |
| GET | `/v1/friends` | 5 | **Implemented.** `{ "friends": [PublicUser] }` — accepted friends, ordered `username` ASC. |
| GET | `/v1/friends/requests` | 5 | **Implemented.** `{ "incoming": [FriendRequest], "outgoing": [FriendRequest] }` — pending requests only, `created_at` DESC. |
| POST | `/v1/friends/requests` | 5 | **Implemented.** Body `{ "user_id": "<uuid>" }` → `201 { "request": FriendRequest }`. See send rules below. Rate-limited `friend_request:user` 20/hour/user. |
| POST | `/v1/friends/requests/{id}/accept` | 5 | **Implemented.** Recipient only → `200 { "friend": PublicUser }` (the other user, now a friend). See accept/decline rules below. |
| POST | `/v1/friends/requests/{id}/decline` | 5 | **Implemented.** Recipient only → `204` empty body. Same rules as accept; the row becomes `declined`. |
| DELETE | `/v1/friends/{user_id}` | 5 | **Implemented.** Remove an accepted friendship → `204` empty body. Anything that is not an accepted friendship → `404 NOT_FOUND`. |
| PUT | `/v1/blocks/{user_id}` | 5 | **Implemented.** Block a user → `204` empty body, idempotent. |
| DELETE | `/v1/blocks/{user_id}` | 5 | **Implemented.** Unblock a user → `204` empty body, idempotent; restores nothing. |
| GET | `/v1/blocks` | 5 | **Implemented.** `{ "blocks": [PublicUser] }` — the caller's own blocks only, ordered `username` ASC; no pagination. |

**Shapes**

```json
{
  "request": {
    "id": "<friendships.id>",
    "from": { "id": "<uuid>", "username": "ada", "display_name": "Ada", "avatar_url": null, "bio": null, "created_at": "..." },
    "to": { "id": "<uuid>", "username": "grace", "display_name": "Grace", "avatar_url": null, "bio": null, "created_at": "..." },
    "created_at": "2026-12-21T10:15:00.000Z"
  }
}
```

`FriendRequest.from` is always the requester (`requested_by`) and `to` is the recipient; both are embedded `PublicUser` objects. `{id}` in the accept/decline routes is `friendships.id`. The `Friendship` object carried by `friendship.created` (Section 6.6) is `{ id, user_a, user_b, requested_by, status: "accepted", created_at, updated_at }` with `user_a < user_b` (canonical pair).

**Model.** One `friendships` row per unordered pair, stored canonically with `user_a < user_b` and `UNIQUE (user_a, user_b)`. `requested_by` records direction; `status` is `pending | accepted | declined`. A previously declined row is re-opened in place by a new request (same `id` and `created_at`). Pair mutations are serialized with a Postgres advisory transaction lock on the canonical pair, so concurrent A→B and B→A requests yield one `201` and one `409`.

**Sending (`POST /v1/friends/requests`)**

| Status | Code / message | When |
| --- | --- | --- |
| `201` | `{ "request": FriendRequest }` | Request created (or a declined row re-opened). |
| `400` | `BAD_REQUEST` | Targeting yourself (or malformed `user_id`). |
| `404` | `NOT_FOUND` | Unknown target user. |
| `403` | `FORBIDDEN` — "Cannot send a friend request to this user" | Either user has blocked the other. |
| `409` | `CONFLICT` — "Friend request already sent" | A pending request from the caller already exists. |
| `409` | `CONFLICT` — "This user already sent you a friend request" | A reverse pending request exists. |
| `409` | `CONFLICT` — "Already friends" | The pair is already accepted. |

**Accept / decline (`POST /v1/friends/requests/{id}/accept|decline`)**

- Only the recipient (the side that is not `requested_by`) may accept or decline; the requester gets `403 FORBIDDEN`.
- Unknown request id or a caller who is not a participant → `404 NOT_FOUND`.
- The row is not `pending` → `409 CONFLICT` "Friend request is no longer pending".
- Either user has blocked the other → `403 FORBIDDEN` "Cannot accept this request".
- Accept sets `status = accepted` and emits `friendship.created` to both users; decline sets `status = declined` and returns `204`.

**Blocking and unblocking**

- `PUT /v1/blocks/{user_id}`: blocking yourself → `400 BAD_REQUEST` "Cannot block yourself"; unknown user → `404 NOT_FOUND`. Otherwise it inserts the block (idempotent) and atomically deletes any `friendships` row between the pair (pending, accepted, or declined). If a row was deleted, `friendship.removed` is emitted to both users; blocking someone with no row emits nothing.
- `DELETE /v1/blocks/{user_id}`: unblocking yourself → `400 BAD_REQUEST` "Cannot unblock yourself"; unknown user → `404 NOT_FOUND`. Removes the block if present (idempotent) and **restores nothing**.
- `GET /v1/blocks` lists only the caller's own blocks (not who has blocked the caller).

**Not provided in v1:** withdrawing/cancelling an outgoing friend request (the desktop UI shows "Pending" only). 1:1 calls (§5.6) and direct messages (§4.9) require an accepted friendship with no block in either direction; DM history stays readable read-only after unfriend/block.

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
| DELETE | `/v1/channels/{id}` | 2 | **Implemented.** Owner/admin → `204` empty body. Deleting a voice channel clears its in-memory voice state and best-effort calls LiveKit's admin API to end room `ch:<channel_id>`; admin-API failures are logged and never fail the request. |

**Shapes**

```json
{
  "community": {
    "id": "<uuidv7>",
    "name": "Weekend Club",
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

### 5.5 Voice channels (implemented, Phase 6)

| Method | Path | Phase | Notes |
| --- | --- | --- | --- |
| POST | `/v1/channels/{id}/voice/join` | 6 | **Implemented.** Bearer; member of the channel's community; `voice` channels only; no request body. `200 VoiceJoinResponse` (below). Rate-limited `voice_join:user` 30/5 min/user. Text channel → `400 BAD_REQUEST` "Channel is not a voice channel"; non-member or unknown channel → `404 NOT_FOUND`. |
| GET | `/v1/channels/{id}/voice/participants` | 6 | **Implemented.** Bearer; member. `200 { "participants": [VoiceParticipant] }` from the in-memory voice map (ordered `joined_at` ASC, `identity` ASC). Not persisted. |

**Shapes**

```json
{
  "url": "ws://127.0.0.1:7880",
  "token": "<LiveKit JWT>",
  "room_name": "ch:<channel_id>",
  "expires_at": "2026-12-21T10:25:00.000Z",
  "expires_in": 600
}
```

```json
{
  "participants": [
    { "identity": "<user uuid>", "user_id": "<uuid or null>", "name": "Ada", "joined_at": "2026-12-21T10:16:02.000Z" }
  ]
}
```

- `url` is the public LiveKit URL from `LIVEKIT_URL` (`ws://127.0.0.1:7880` in dev, `wss://livekit.<domain>` in production). `token` is a short-lived LiveKit JWT signed with `LIVEKIT_API_SECRET` (HS256, minted directly): `iss` = `LIVEKIT_API_KEY`, `sub` = user UUID, `name` = display name, `nbf`/`exp`, `metadata` = `{"user_id":"<uuid>"}`, and `video` grants `{ "roomJoin": true, "room": "ch:<channel_id>", "canPublish": true, "canSubscribe": true, "canPublishData": true, "canPublishSources": ["microphone","screen_share"] }` — voice channels publish microphone + screen_share (video-only screen sharing; no camera). TTL is `VIMTO_VOICE_TOKEN_TTL_SECS` (default 600 s, bounds 30–3600); `expires_in`/`expires_at` reflect it. The token is never logged (debug output redacts it).
- `VoiceParticipant`: `identity` is the LiveKit participant identity (the user's UUID string for Vimto-minted tokens); `user_id` is parsed from `identity` when it is a valid UUID, otherwise `null`; `name` is the display name reported by LiveKit; `joined_at` comes from LiveKit or server time when absent.
- LiveKit is the source of truth for who is in a room; the API keeps an in-memory map (`VoiceStateStore` in `crates/voice`, not persisted) updated by verified webhooks (§5.7). The same data appears in `ready.voice_states` (Section 6.4).
- Deleting a voice channel best-effort calls LiveKit's admin API (`RoomClient::delete_room` via `livekit-api`, for room `ch:<channel_id>`) and clears its voice state; admin-API failures are logged and never fail the REST request.

### 5.6 1:1 calls (implemented — Phase 7 backend)

| Method | Path | Phase | Notes |
| --- | --- | --- | --- |
| POST | `/v1/calls` | 7 | **Implemented.** Bearer; body `{ "callee_id": "<uuid>", "video": true }` → `201 { "call": Call, "media": CallMedia }` (the caller's token; ring timer started; `call.ring` to the callee only). Rate-limited `call_create:user` 30/5 min/user. |
| POST | `/v1/calls/{id}/accept` | 7 | **Implemented.** Callee only, while `ringing` → `200 { "call": Call, "media": CallMedia }` (`state: "accepted"`, `accepted_at` set; the callee's token). The ring timer becomes a no-op; `call.accepted` to both participants. |
| POST | `/v1/calls/{id}/decline` | 7 | **Implemented.** Callee only, while `ringing` → `204` empty body. Emits `call.declined { call_id }` and then `call.ended { call_id, reason: "declined" }` to both participants. |
| POST | `/v1/calls/{id}/cancel` | 7 | **Implemented.** Caller only, while `ringing` → `204` empty body. Emits `call.ended { call_id, reason: "cancelled" }` to both participants. |
| POST | `/v1/calls/{id}/end` | 7 | **Implemented.** Either participant, while `accepted` → `204` empty body. Emits `call.ended { call_id, reason: "ended" }` to both participants. |

**Call model.** Calls are ephemeral and kept **in memory** (`CallRegistry` in `crates/voice`; single-instance) — no database table and no migration. `Call.state` is `"ringing"` or `"accepted"`. A call is removed from the registry as soon as it reaches a terminal state (declined, cancelled, timed out, ended); any later operation on that id returns `404 NOT_FOUND` "Call not found". **Busy** means the user has any ringing or accepted call; both participants stay busy until the call ends, is declined, is cancelled, or times out.

**Shapes**

```json
{
  "call": {
    "id": "<uuidv7>",
    "caller_id": "<uuid>",
    "callee_id": "<uuid>",
    "video": true,
    "state": "ringing",
    "created_at": "2026-12-21T10:15:00.000Z",
    "accepted_at": null
  },
  "media": {
    "url": "ws://127.0.0.1:7880",
    "token": "<LiveKit JWT>",
    "room_name": "call:<call_id>",
    "expires_at": "2026-12-21T10:25:00.000Z",
    "expires_in": 600
  }
}
```

- `CallMedia` goes to the caller on `POST /v1/calls` (the caller may join the room while ringing) and to the callee **only** on `POST /v1/calls/{id}/accept`. `token` is redacted from debug output and never logged.
- **Tokens:** LiveKit JWT signed with `LIVEKIT_API_SECRET` (HS256); `iss` = `LIVEKIT_API_KEY`, `sub` = user UUID, `name` = display name, `nbf`/`exp`, `metadata` = `{"call_id":"<call_id>"}`; room `call:<call_id>`; grants `roomJoin`, `canPublish`, `canSubscribe`, `canPublishData` all `true`; `canPublishSources` is `["microphone","screen_share"]` for audio calls (`video: false`) and `["microphone","camera","screen_share"]` for video calls (`video: true`); `screen_share` is the LiveKit `TrackSource::ScreenShare` source for in-room video-only screen sharing (Section 4.9/5.5; no screen audio). TTL uses `VIMTO_VOICE_TOKEN_TTL_SECS` (default 600 s, bounds 30–3600).
- **Ring timeout:** `POST /v1/calls` starts a timer (`VIMTO_CALL_RING_TIMEOUT_SECS`, default 30 s, bounds 5–120). If the call is still `ringing` when it fires, the call is removed, `call.ended { call_id, reason: "timeout" }` is sent to both participants, and LiveKit room `call:<call_id>` is deleted (best effort). Once the callee accepts, the timer is a no-op and no timeout event is emitted.

**Create (`POST /v1/calls`) errors**, evaluated in this order:

| Status | Code / message | When |
| --- | --- | --- |
| `400` | `BAD_REQUEST` — "Cannot call yourself" | `callee_id` equals the caller (malformed UUID/body → 400 as well). |
| `404` | `NOT_FOUND` — "User not found" | Unknown callee. |
| `403` | `FORBIDDEN` — "You can only call friends" | Not accepted friends, or a block exists in either direction. |
| `409` | `CONFLICT` — "You are already in a call" | The caller has a ringing or accepted call. |
| `409` | `CONFLICT` — "User is busy" | The callee has a ringing or accepted call. |
| `429` | `TOO_MANY_REQUESTS` + `Retry-After` | `call_create:user` (30/5 min/user) exceeded. |

**Accept / decline / cancel / end errors.** Precedence is participant check (`404`) → role check (`403`) → state check (`409`):

| Condition | Result |
| --- | --- |
| Unknown call id, or the caller is neither the caller nor the callee of the call | `404 NOT_FOUND` — "Call not found" |
| Caller calls `accept` | `403 FORBIDDEN` — "Only the callee can accept this call" |
| Caller calls `decline` | `403 FORBIDDEN` — "Only the callee can decline this call" |
| Callee calls `cancel` | `403 FORBIDDEN` — "Only the caller can cancel this call" |
| `accept` / `decline` / `cancel` on an `accepted` call | `409 CONFLICT` — "Call is no longer ringing" |
| `end` while the call is still `ringing` | `409 CONFLICT` — "Call has not been accepted" |
| Any operation on a call already removed (declined, cancelled, timed out, ended) | `404 NOT_FOUND` — "Call not found" |

**Signaling and cleanup.** `POST /v1/calls` emits `call.ring` to the callee's connections only. `accept` emits `call.accepted { call_id }` to both participants. `decline` emits `call.declined { call_id }` **then** `call.ended { call_id, reason: "declined" }` to both. `cancel` emits `call.ended { reason: "cancelled" }`; `end` emits `call.ended { reason: "ended" }`; a ring timeout emits `call.ended { reason: "timeout" }` — all to both participants. Non-participants receive no call events. When a call reaches a terminal state (decline, cancel, end, timeout), the API best-effort deletes LiveKit room `call:<call_id>` via `MediaAdmin::delete_room` (not called on create or accept); deletion failures are logged and never affect the REST response.

**Client behavior (desktop, implemented):** accepted Friends rows expose **Call** and **Video call** (`video: true`). Incoming calls appear as an Accept / Decline ring (Escape declines); outgoing calls show "Calling…" with Cancel (Escape cancels); Escape never ends an active call. The caller connects with the token returned by `POST /v1/calls`; the callee receives a token only after `accept`. Microphone/camera are requested only after the explicit start/accept action. Starting or accepting a call leaves an active voice channel first, and voice Join/Switch is disabled while a call is active or ringing; declining a call keeps voice connected. Declined, cancelled, timeout (missed call), and ended calls surface as toasts.

### 5.7 Internal: LiveKit webhook (implemented, Phase 6)

`POST /internal/livekit/webhook` — receives LiveKit room events. Not under `/v1`; authenticated with a LiveKit-signed JWT instead of a user access token.

- **Authentication:** LiveKit sends an HS256 JWT in the `Authorization: Bearer <jwt>` header signed with `LIVEKIT_API_SECRET`. The API verifies the signature, requires `iss` == `LIVEKIT_API_KEY`, and rejects missing, invalid, wrong-issuer, or expired tokens with `401 UNAUTHORIZED` (JSON envelope). No user Bearer token is involved.
- **Body:** LiveKit's standard webhook JSON. Unparseable JSON → `400 BAD_REQUEST` "Invalid webhook payload".
- **Handled events** (rooms named `ch:<channel_id>`):
  - `participant_joined` — upsert the participant (LiveKit `identity`, `name`, `joinedAt`) into the channel's in-memory voice state.
  - `participant_left` — remove that identity from the channel's voice state.
  - `room_finished` — clear the channel's voice state.
- Any state change publishes `voice.state.updated { channel_id, participants }` to all members of the channel's community (best effort).
- Events for other rooms (`call:…`, malformed names), unknown event types, or unknown/non-voice channels are acknowledged and ignored. Every verified, parseable webhook returns `200 { "received": true }`, including ignored ones.
- **Dev note:** in development the webhook is **enabled by default**: `infrastructure/livekit/livekit.dev.yaml` sets `webhook.api_key: devkey` and `webhook.urls: ["http://host.docker.internal:8080/internal/livekit/webhook"]`, and the dev `livekit` service declares `extra_hosts: ["host.docker.internal:host-gateway"]` so Linux Docker Engine resolves `host.docker.internal` too (Docker Desktop already maps it). Remove or comment the `webhook:` block in `livekit.dev.yaml` and recreate the `livekit` service to disable delivery. Delivery of real LiveKit room events to the dev-container webhook was not separately observed in the infra check (config enabled, container healthy, host API reachable); the owner + friend live test on the hosted deployment (real devices/networks) exercised the hosted stack end-to-end (no separate webhook diagnostics were recorded). The production template `infrastructure/livekit/livekit.yaml` has placeholders for the public webhook URL (`https://<API_DOMAIN>/internal/livekit/webhook`).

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

1:1 calls (§5.6) additionally require an **accepted friendship** and **no block** between the users. Direct messages (§4.9) are implemented, friends-only for opening/sending, and stay readable read-only after unfriend/block.

## 6. WebSocket protocol (implemented — Phase 3 gateway, Phases 4–7 events)

Wire types are authoritative in `crates/common/src/protocol.rs`. The backend is implemented and tested (`server/api/tests/ws.rs`), and the desktop client (`apps/desktop/src/lib/realtime.ts`, `features/realtime/RealtimeProvider.tsx`) connects using this protocol for presence, workspace updates, chat, friends, voice channels (consuming `voice.state.updated` and `ready.voice_states`), 1:1 calls (consuming `call.ring|accepted|declined|ended` and the `{call, media}` responses), and 1:1 DMs (consuming `dm.message.created|updated|deleted`, `dm.typing.started`, and sending `dm.typing.start`).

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
- Fan-out is filtered per recipient: community-scoped events go to members of that community; presence goes to users who share at least one community with the subject (plus the subject's own connections where noted below); call and DM events go only to the two participants' connections (DM typing to the peer only). `ready` is unchanged; DMs are fetched via REST `GET /v1/dms` and refetched on reconnect.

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
    ],
    "voice_states": [
      { "channel_id": "<uuid>", "participants": [ { "identity": "<user uuid>", "user_id": "<uuid>", "name": "Ada", "joined_at": "..." } ] }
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
| `voice_states` | In-memory voice state (`VoiceState = { channel_id, participants: [VoiceParticipant] }`) for voice channels in the caller's communities that currently have participants. Empty channels are omitted; ordered `channel_id` ASC; may be empty. |

### 6.5 Presence

- Presence is derived from live WebSocket connections per user (`PresenceStore`, in-process, single-instance). Multiple connections per user are supported.
- `presence.updated` carries `{ "user_id": "<uuid>", "status": "online" | "offline" }`.
- **First connection:** publishes `online` to all co-members. Recipients include the user's own id, so the user's other connections learn about it; the newly connected socket itself does not receive its own `online` event.
- **Last connection closes:** a grace window starts (`VIMTO_PRESENCE_GRACE_SECS`, default 30 s, bounds 1–300). During the window the user stays online. Reconnecting inside the window cancels the offline transition with **no extra events**; if the window elapses with no connection, `offline` is published to co-members (including the user's own id).
- Presence is not persisted; an API restart drops it until clients reconnect.

### 6.6 Server → client events (implemented)

`Message` is the DTO from §5.4 (embedded `author`, `content: null` for tombstones); `Community` and `Channel` are the DTOs from §5.3; `VoiceParticipant` is the DTO from §5.5.

| Type | Payload | Emitted when → recipients |
| --- | --- | --- |
| `ready` | `{ user, communities: [{ community, channels }], online_user_ids, read_state, voice_states }` | Immediately after a successful upgrade → the new socket only. |
| `presence.updated` | `{ user_id, status: "online" \| "offline" }` | Presence transitions (Section 6.5). |
| `friend.request.created` | `{ id, from_user_id, to_user_id, created_at }` | Someone sent the recipient a friend request → the recipient's connections only. |
| `friendship.created` | `{ friendship: { id, user_a, user_b, requested_by, status: "accepted", created_at, updated_at } }` | A friend request was accepted → both users' connections. |
| `friendship.removed` | `{ user_a, user_b }` (canonical pair) | A friendship row was deleted by `DELETE /v1/friends/{user_id}` or by blocking someone who had a friendship row → both users' connections. Declining does not emit it; blocking with no row emits nothing. |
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
| `voice.state.updated` | `{ channel_id, participants: [VoiceParticipant] }` | Verified LiveKit webhook changed a voice room's participants (`participant_joined`, `participant_left`, `room_finished`) → all members of the channel's community. Best effort. |
| `call.ring` | `{ call_id, caller_id, callee_id, video }` | A call was created → the callee's connections only (`POST /v1/calls`). |
| `call.accepted` | `{ call_id }` | The callee accepted → both participants' connections (`POST /v1/calls/{id}/accept`). |
| `call.declined` | `{ call_id }` | The callee declined → both participants' connections; emitted immediately before `call.ended { call_id, reason: "declined" }`. |
| `call.ended` | `{ call_id, reason }` where `reason` is `"declined"`, `"cancelled"`, `"timeout"`, or `"ended"` | The ringing call timed out (~`VIMTO_CALL_RING_TIMEOUT_SECS`, default 30 s) or the call was declined, cancelled by the caller, or ended by either participant → both participants' connections. |
| `dm.message.created` | `{ message: DirectMessage }` | New DM sent → both participants' connections (payload/URL-seed details in §4.9). |
| `dm.message.updated` | `{ message: DirectMessage }` | DM edited (`edited_at` set) → both participants' connections. |
| `dm.message.deleted` | `{ id, conversation_id, deleted_at }` | First DM tombstone delete → both participants' connections; repeated deletes emit nothing. |
| `dm.typing.started` | `{ conversation_id, user_id }` | `dm.typing.start` accepted and not coalesced → the peer's connections only. |

- Invite rotation emits no event. A same-role member PATCH no-op emits nothing. Deleting an already-tombstoned message emits nothing. Blocking a user with no friendship row emits nothing.
- Friend events go to the users involved (`friend.request.created` to the recipient only; `friendship.created` / `friendship.removed` to both users), not to community members. Call events go only to the two participants' connections; non-participants receive nothing. DM events go only to the two participants' connections; DM typing goes to the peer only.
- A decline produces two frames in order: `call.declined { call_id }` then `call.ended { call_id, reason: "declined" }`. Cancels, timeouts, and hangups emit only `call.ended` with `cancelled`, `timeout`, or `ended` respectively. An accepted call never times out.
- LiveKit webhooks for rooms named `call:<id>` are acknowledged and ignored by `POST /internal/livekit/webhook`; call rooms are managed by the call endpoints (best-effort room deletion on terminal states).
- Event ordering follows the in-process broadcast; no ordering guarantee exists across different events beyond best effort. `ready` is unchanged; DMs are loaded from REST and refetched on `ready` reconnect.

### 6.7 Client → server commands (implemented)

| Type | Payload | Handling |
| --- | --- | --- |
| `typing.start` | `{ "channel_id": "<uuid>" }` | The caller must be a member of a **text** channel. Broadcasts are coalesced per `(user, channel)` to at most one `typing.started` per 3 s (default; internal `Config.typing_coalesce_window`, no env var, test-overridable). Invalid payloads, non-members, voice channels, and unknown command types are silently ignored. |
| `dm.typing.start` | `{ "conversation_id": "<uuid>" }` | Caller must be a participant and still accepted friends with no block. Coalesced per `(user, conversation)` to at most one `dm.typing.started` per 3 s to the other participant only; malformed/non-participant/non-friend/unknown silently ignored. |

### 6.8 Event coverage

All WebSocket events planned for v1 are implemented. `ServerEvent` in `crates/common/src/protocol.rs` is the complete server → client event list: `ready`, `presence.updated`, the `channel.*` / `community.*` events, the `message.*` / `typing.started` events, the friend events, `voice.state.updated`, the four call events, and the DM events (`dm.message.created|updated|deleted`, `dm.typing.started`) above. Client → server commands are `typing.start` and `dm.typing.start`. No further events or commands are planned for v1.

> **Desktop UI status:** realtime presence, chat, Friends, voice channels, and 1:1 calls consume these events today. The full v1 desktop feature set is present. Automated voice/call E2E checks used headless Edge + fake media against the real API and dev LiveKit; the owner + friend live test on the hosted deployment (real devices) completed end-to-end with real media. Still unverified: Android build / Tauri Android WebRTC spike, macOS client, physical Android touch, live 30 s ring-timeout / 10 s reconnect-timeout UI waits, and live 409 busy UI.

## 7. Versioning rules

1. **HTTP:** public routes are versioned by the `/v1` path prefix. `/internal/*` routes are unversioned and outside the compatibility promise.
2. **WebSocket:** the envelope `v` field carries the protocol version, starting at `1` and independent of the REST path version. A new envelope version is introduced only for breaking changes to the envelope itself.
3. **Additive changes are not breaking.** Adding an optional response field, a new event type, a new command type, or a new error code does not bump the version. Clients must ignore unknown fields and unknown `type` values (and must tolerate missing optional fields).
4. **Breaking changes** (renaming/removing fields, changing semantics, changing auth headers) require a new version: a new `/v2` prefix for REST and/or `v: 2` for WebSocket. The old version stays available during a migration window, after which it is removed.
5. **Never break the envelope.** Every REST error keeps `{ "error": { "code", "message" } }`; every WebSocket frame keeps `{ "v", "type", "payload" }`.
6. **Single source of truth for wire types:** Rust types in `crates/common` (`protocol.rs` and the DTO modules) define the wire protocol; update this document in the same change whenever those types change.

## 8. Open items (Phase 8 / later)

Phases 0–7 contracts above are implemented and final. Remaining protocol-relevant items are production hardening that would change runtime behavior:

| Item | Owning phase |
| --- | --- |
| Trusted-proxy client-IP handling (`X-Forwarded-For` only from configured trusted proxies) and IPv6 `/64` rate-limit keying behind Caddy; refresh-token pruning job; TURN/TLS on 443 (layer-4 routing) | 8 / later |
| DM follow-ups: group DMs/attachments, friend-request Web Push, notification action buttons (1:1 DMs are implemented; push carries no content) | later |
| Screen-sharing follow-ups: real-device capture/SFU/Tauri/iOS validation, optional server-enforced single-sharer lock, screen audio/multi-sharer (video-only single-sharer sharing is implemented client-side) | later |

