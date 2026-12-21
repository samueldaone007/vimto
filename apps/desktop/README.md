# Vimto Desktop

Vimto's desktop client: a single **React 19 + TypeScript + Vite** frontend wrapped in a **Tauri 2** shell, styled with the **Cordial Press** identity ("a private cellar, set in ink — one drop, pressed by hand"; see `docs/design/BRAND.md` and `docs/design/DESIGN_TOKENS.md`).

- **Windows PC** (Tauri 2 desktop) is the current PC target.
- **Android** (Tauri 2 mobile, reusing the same frontend) is deferred to a later phase, pending a
  WebRTC / microphone-permission spike. The layout is responsive down to ~360 px and the Vite build
  targets `es2021` so it stays WebView-friendly.
- The frontend only talks to the backend through HTTP/WS APIs (`VITE_API_URL`); it never depends on
  backend internals.
- **Hosted web mode:** build with `VITE_WEB_COOKIE_SESSIONS=true` to keep browser sessions in the
  server's HttpOnly refresh cookie across reloads (see **Hosted web mode** below). Tauri ignores
  the flag and keeps the OS keyring + body-token flow.

> **Phase 5 (Friends, requests, blocks & search) status:** the shell now includes a Friends
> destination (utility plate on the desktop spine + top entry on the compact Communities root)
> with a Cordial Press Friends view: debounced username search with relationship-aware Add friend
> actions, accepted friends ledger with live presence and remove/block menus, incoming/outgoing
> requests with Accept/Decline/Block (outgoing shows Pending, no cancel endpoint), and a Blocked
> tab with Unblock. Pending incoming requests appear as a stamped badge on the rail/compact entry
> and Requests tab; realtime friend events and every `ready` resync keep lists current. Calling
> and direct-message buttons are intentionally absent until later phases. 1:1 Call and Video call
> buttons now live on accepted friend rows (Phase 7 below).
>
> **Phase 6 (Voice channels) status:** voice channels now open a Cordial Press ON AIR pane with
> explicit **Join voice** consent, **Switch here** when connected elsewhere, Mute / Deafen / Leave,
> and a persistent sidebar ON AIR strip (desktop) or fixed mini-bar + expandable sheet (compact),
> backed by the official `livekit-client` (2.26.3) SDK. Voice survives browsing channels and
> Friends and disconnects on Leave, logout/unmount, deleted channel/community, or removal from the
> community. Server voice-state participants render from `ready.voice_states` /
> `voice.state.updated`. Real microphone/audio verification still needs a human; headless Edge
> with fake media exercised the real LiveKit connection.
>
> **Phase 7 (1:1 calls) status:** accepted friend rows expose **Call** and **Video call** stamps.
> A global app-modal `CallOverlay` handles outgoing ringing (**Cancel**), incoming
> `alertdialog` ring (**Accept** / **Decline**, Escape declines, no media requested before Accept),
> connecting, active voice card, active full-bleed video call (remote video, remote camera-off
> placeholder, mirrored self-view PiP, **Mute microphone** / **Camera** / **End call**), reconnecting,
> error and ended dispositions. Calls and voice channels are mutually exclusive (starting or
> accepting a call leaves voice first; voice Join/Switch is disabled with a "Finish your call
> first." hint while ringing/busy). Signalling uses the frozen `/v1/calls` REST routes plus
> best-effort WS events (`call.ring`, `call.accepted`, `call.declined`, `call.ended`); media uses
> real LiveKit rooms with the existing `livekit-client` 2.26.3. Microphone denial keeps an error
> overlay with Try again/End call; camera denial continues audio-only with an inline notice and a
> disabled camera toggle. Real microphone/camera/audio quality remains for a human to verify.

## Auth flows

State-based views (no router, no state library). `src/features/auth/AuthProvider.tsx` exposes a
discriminated auth state through `useAuth()`:

```text
restoring ──(no stored token / rejected token / signed out)──▶ unauthenticated ──▶ Login | Register
    │                                                               ▲                  │
    ├──(stored token, refresh rejected 400/401/403)─────────────────┘                  │
    ├──(stored token, offline / timeout / 5xx / 429)──▶ restore-failed ──Try again─────┘
    └──(stored token, refresh OK)──▶ authenticated ──(Sign out / refresh rejected)─────┘
```

- **Startup restore:** `loadRefreshToken()` from OS secure storage → if present,
  `POST /v1/auth/refresh` → save the rotated refresh token and enter the app. A transient failure
  (offline, timeout, 5xx, 429) keeps the stored token and shows a **Try again** screen
  (`RestoreFailedScreen`); it never wipes the token. Only a rejected refresh clears storage and
  returns to Login with "Your session has expired. Sign in again." The mount effect is
  StrictMode-safe: one in-flight restore promise is shared so the rotating refresh token is never
  presented twice.
- **Login:** `POST /v1/auth/login` → access token held in memory, refresh token in secure storage.
  401 shows the generic "Incorrect username or password." and returns focus to Password; 429 uses
  `Retry-After` for a countdown that disables submit until it ends; 400 shows the server message;
  network/timeout shows an offline or "Can't reach Vimto right now." alert and focuses it.
- **Register:** `POST /v1/auth/register` with `{ username, display_name, password, registration_code }`.
  403 → field error on Registration code; 409 → field error on Username plus a "Log in instead"
  link; 400 → server message; 429 → `Retry-After` countdown. On 201 the client immediately calls
  `POST /v1/auth/login` with the same credentials and enters the app. If that automatic sign-in
  fails, the account still exists: the user lands on Login with the username prefilled and the
  notice "Account created. Sign in to continue." (the password is only kept in memory for that
  immediate call and never stored or logged).
- **Authenticated requests:** `authedFetch` / `updateProfile` use one request wrapper that, on 401,
  calls a **single-flight** refresh (`refreshAccessToken()`) shared by all concurrent callers and
  retries once. If the refresh is rejected, memory + secure storage are cleared and the app returns
  to Login with the expiry notice; transient refresh failures keep the session and surface the
  transport error. Hosted web cookie mode swaps the refresh transport (`{}` + HttpOnly cookie)
  without changing these single-flight/expiry rules; see **Hosted web mode**.
- **Logout:** clears memory and secure storage immediately, returns to Login with the notice
  "Signed out.", then revokes the server session in the background (`POST /v1/auth/logout` with
  bearer access token and refresh token, best-effort). If the short-lived access token has already
  expired (401), it rotates once with the snapshot refresh token and revokes the replacement.
  Network failure never blocks signing out.
- **Profile:** the Profile slip sends `PATCH /v1/users/me` with only changed fields; clearing Bio
  or Avatar URL sends explicit `null`. Client validation mirrors the server (display name 1–64,
  bio ≤ 280 with a tabular counter, avatar URL ≤ 512 `http(s)` URL). Success is announced with
  `role="status"` ("Profile updated."); failures appear inline and move focus to the alert.

### API contract used by the frontend

Base URL: `API_BASE_URL` from `VITE_API_URL` (default `http://127.0.0.1:8080`). JSON, snake_case.
Errors use `{ "error": { "code": "UPPER_SNAKE_CASE", "message": "..." } }`.

| Method | Path | Auth | Body → Response |
| --- | --- | --- | --- |
| POST | `/v1/auth/register` | public | `{ username, display_name, password, registration_code }` → `201 { user }` |
| POST | `/v1/auth/login` | public | `{ username, password }` → `200 { access_token, refresh_token, token_type, expires_in, user }` |
| POST | `/v1/auth/refresh` | public | `{ refresh_token }` → `200` same shape as login (rotates the refresh token) |
| POST | `/v1/auth/logout` | Bearer | `{ refresh_token }` → `204` (idempotent) |
| GET | `/v1/users/me` | Bearer | → `200 { user }` |
| PATCH | `/v1/users/me` | Bearer | optional `display_name?`, `avatar_url?`, `bio?` (omit = unchanged; `null` clears) → `200 { user }` |
| GET | `/v1/users/{id}` | Bearer | → `200 { user }` or `404` |

`PublicUser = { id, username, display_name, avatar_url: string | null, bio: string | null, created_at }`.
Client validation mirrors the server: username 3–32 chars `[a-z0-9_.]` (lowercased, sent lowercase),
display name 1–64, password 8–128, bio ≤ 280, avatar URL ≤ 512 `http(s)` URL. The typed functions
for every endpoint live in `src/lib/auth-api.ts` (`register`, `login`, `refresh`, `logout`,
`getMe`, `updateMe`, `getUser`), and responses are validated with runtime type guards rather than
raw casts.

> **Browser-dev CORS note:** for the 429 countdown to know the wait time, the backend must send
> `Retry-After` **and** expose it via `Access-Control-Expose-Headers: Retry-After`. Without the
> header the UI still shows "Too many attempts. Try again in a moment." with submit enabled.

## Session and token storage

- **Access token:** in memory only — module state in `src/features/auth/session.ts` plus React
  state in the provider. Never written to disk or web storage.
- **Refresh token (Tauri runtime):** persisted through three Tauri commands in
  `src-tauri/src/secure_store.rs`:
  - `store_refresh_token(token)` — save or rotate the token
  - `load_refresh_token()` — returns the token or `null` when none is stored
  - `clear_refresh_token()` — removes it (succeeds when nothing is stored)

  The commands use the **`keyring` crate v3 (resolved 3.6.3)** with features
  `apple-native`, `windows-native`, `sync-secret-service` (keyring has no default features):
  Windows Credential Manager on Windows, Keychain on macOS/iOS, Secret Service over DBus on
  Linux/BSD. Entry identity: service `com.vimto.desktop`, user `vimto-refresh-token`. They are
  registered with `tauri::generate_handler![...]` in `src-tauri/src/lib.rs`; the frontend calls
  them with `invoke` from `@tauri-apps/api/core` (`src/lib/secure-store.ts`) after detecting the
  Tauri runtime with `isTauri()` / `window.__TAURI_INTERNALS__`. Calls are serialized through one
  promise queue so a rotated write can never land after a logout clear and concurrent keyring
  access is avoided. App-defined commands need no extra capability entry;
  `capabilities/default.json` keeps `core:default`.
- **Refresh token (plain-browser dev, no Tauri, flag off):** there is no OS keychain in a browser
  tab, so `src/lib/secure-store.ts` keeps the token in a module-level variable only. It is lost on
  reload (dev-only fallback; browser web storage is never used for tokens). The UI states this
  honestly: the auth screen shows a small margin note below the paste-up, and the signed-in shell
  shows the quiet notice band "This session is kept in memory only and ends when you reload the
  app." whenever the session is not persisted.
- **Refresh token (hosted web cookie mode):** with `VITE_WEB_COOKIE_SESSIONS=true` outside Tauri,
  no refresh token is kept in JS at all — the server sets an HttpOnly `vimto_refresh` cookie and
  every API fetch sends `credentials: 'include'`. See **Hosted web mode** below.
- No `localStorage`, `sessionStorage`, JS-readable cookies, files or logs contain tokens. Only
  token hashes exist server-side; in hosted web cookie mode the refresh token lives only in the
  server-set HttpOnly cookie.

## Hosted web mode

For the hosted HTTPS web app (`https://vimto.duckdns.org`), sessions survive reloads without any
JavaScript-accessible refresh token. Mode selection is centralized in `src/lib/session-mode.ts`
(`usesWebCookieSessions()` = build flag `'true'` **and** not Tauri). The flag is read at build time
by Vite (`VITE_WEB_COOKIE_SESSIONS`), and Tauri runtime state overrides it at runtime.

**Build the hosted web bundle** (from the repo root, or run the equivalent in `apps/desktop/`):

```powershell
$env:VITE_API_URL='https://api.vimto.duckdns.org'
$env:VITE_WEB_COOKIE_SESSIONS='true'
pnpm --dir apps/desktop build
```

```bash
VITE_API_URL=https://api.vimto.duckdns.org VITE_WEB_COOKIE_SESSIONS=true pnpm --dir apps/desktop build
```

Serve the resulting `apps/desktop/dist/` behind the web origin. The backend must be started with
`VIMTO_WEB_SESSION_COOKIES=true` (production) and its CORS allowlist must include the web origin
with `Access-Control-Allow-Credentials: true`. The backend then:

- `POST /v1/auth/login` returns the normal JSON bundle **and** sets
  `Set-Cookie: vimto_refresh=…; HttpOnly; Secure; SameSite=Lax; Path=/v1/auth; Max-Age=<refresh TTL>`.
- `POST /v1/auth/refresh` accepts `{}` (no `refresh_token` field) with the cookie + `Origin`, returns
  the normal rotated bundle and a rotated `Set-Cookie`; a bad/reused cookie gets `401` plus a
  clearing cookie.
- `POST /v1/auth/logout` accepts `{}` with the cookie + `Origin`, returns `204` and clears the cookie.

**What the hosted web client does in cookie mode:**

- Every API fetch sends `credentials: 'include'` (`src/lib/api.ts`), including login, refresh,
  logout, ws-ticket and authed API calls.
- It ignores `refresh_token` in login/refresh JSON responses (`parseAuthSession` returns `null`)
  and never stores it in a JS variable, web storage or OS storage; no keyring/secure-store call is
  made. Only the short-lived access token stays in memory.
- Startup restore calls `POST /v1/auth/refresh` with `{}` and credentials include. `200` →
  authenticated; `401` on a first visit is a quiet unauthenticated start (no "expired" notice).
  Transient network/5xx/429 failures show the existing Retry screen (`Restore failed`) without
  clearing the cookie; **Sign in with another account** clears local state and best-effort logs out
  with the cookie (`{}` refresh/logout).
- Any authed `401` triggers one single-flight cookie refresh (`{}` + credentials include) shared by
  concurrent callers, then retries once with the new Bearer access token; a rejected refresh clears
  local state and returns to Login with the expiry notice (no loop).
- Logout clears local state immediately, then best-effort `POST /v1/auth/logout` with `{}` and
  credentials include (server clears the cookie). If the access token is expired during revoke, it
  refreshes once through the cookie and retries the logout; a network failure never leaves the UI
  signed in.
- Register keeps its auto-login flow; the login call sets the cookie and the response token is
  ignored as above.
- UI copy: the AuthScreen browser-preview note is absent in cookie mode, and the shell/profile
  notice reads "This session is kept by a secure HttpOnly cookie in this browser." (never
  "memory only"). The Restore-failed copy says the saved session is still "in this browser".

**Tauri is unaffected:** `isTauriRuntime()` always disables cookie mode even when the flag was baked
into the bundle. Windows Credential Manager (`store/load/clear_refresh_token`), body-token
refresh/logout and the memory-only dev fallback behave exactly as before. With the flag unset/false,
plain browser dev also keeps the existing memory-only preview behavior and browser-preview note.

**Verification status:** both `pnpm build` variants pass (flag off and flag on with the hosted API
URL). A mocked-backend CDP run against the flag-on build verified startup `{}` restore (quiet 401),
login `credentials: 'include'` with no JS refresh token, reload restore, three concurrent 401s
sharing one cookie refresh + retries, expired-access logout → refresh → retry `{}` logout, transient
restore Retry keeping the cookie, another-account best-effort cookie logout, the HttpOnly note, and
Tauri-mode regression (keyring invokes + body-token refresh/logout) inside the same flag-on bundle
(22/22). The flag-off build was verified separately for legacy memory-only behavior (4/4). **Live
end-to-end cookie verification against a rebuilt cookie-enabled API is pending** until the backend
cookie changes are deployed/running; the local `:8080` dev binary does not yet carry them.

## Communities workspace (Phase 2)

- **API layer (`src/lib/communities-api.ts`):** typed DTOs (`Community`, `Channel`,
  `CommunityMember`, `Role`, `ChannelKind`) with runtime guards for every Phase 2 endpoint
  (communities CRUD, join by invite code, invite rotation, members/roles, channels CRUD). All
  requests go through the existing `authedRequest` wrapper (single-flight refresh on 401, one
  retry, expiry sign-out). Error copy lives in `src/features/auth/error-copy.ts` (invalid invite
  404, already a member 409, 404/403 load states, role/ownership messages, owner-cannot-leave,
  and the shared `Retry-After` countdown copy).
- **State (`src/features/communities/useWorkspace.ts`):** communities list, selected community
  and channel, and channels of the selected community live in memory only; the last-selected
  community is remembered per signed-in user in module memory and cleared when the workspace
  unmounts. Every list/channel fetch uses a generation counter + `AbortController`, so switching
  communities quickly cannot let a stale response win. A 404 while loading channels drops the
  stale community and shows a fallback notice; role/channel/community mutations refresh from the
  server.
- **Navigation model:** state-based, no router. Desktop (≥1024 px) is the Cordial Press
  three-pane shell: 72 px spine of numbered community plates (`01`, `02`…) with roving tabindex,
  a 240 px channel index (community masthead, `Text channels` / `Voice channels` ledger rows
  `01 # general`, `02 ~ lounge`, Add channel for owner/admin), and a content pane with the channel
  masthead (`CHANNEL 01 · TEXT`, `# general`, topic). Compact (<1024 px / Android) is a
  single-pane stack — Communities list → Channel list → Channel content — behind a slim top bar
  with Back and an account menu; creating/joining a community opens its first text channel.
- **Flows and permissions:** create/join community dialogs, community settings (General profile
  PATCH-only-changed with explicit `null` clears, Invites code stamp box with Copy/Rotate, Members
  search + role actions, Channels create/edit/delete), typed Destructive confirms, and
  accessible dialogs/sheets/dropdowns (focus trap, Escape, `aria-modal`, focus return, scroll lock,
  inert background, live-region toasts). Owner/admin-only management entry points are hidden from
  members; server 403/404/409 messages are surfaced calmly and inline.
- **Channel surfaces:** text channels render the Phase 4 message ledger; voice channels render the
  Phase 6 ON AIR voice pane (roster, Join voice / Switch here, connected controls — see below).
  Empty states use the Cordial Seal + Fraunces heading + Create/Join actions; loading uses flat
  skeletons; offline / server errors offer Retry.
- **Kept from Phase 1:** the Profile editor (now in a dialog, same PATCH-only-changed and
  `null`-clear semantics), direct Sign out (no confirmation), the session persistence note
  (memory-only band in dev, or the HttpOnly-cookie note in hosted web mode) and the server health
  colophon (desktop sidebar/empty state, compact footer, profile dialog).

### API contract — Phase 2

| Method | Path | Auth | Body → Response |
| --- | --- | --- | --- |
| POST | `/v1/communities` | Bearer | `{ name, description?, icon_url? }` → `201 { community }` (server also creates `general` text + `lounge` voice) |
| GET | `/v1/communities` | Bearer | → `200 { communities }` (invite code only for owner/admin) |
| GET | `/v1/communities/{id}` | Bearer | → `200 { community }` / `404` |
| PATCH | `/v1/communities/{id}` | Bearer (owner/admin) | `{ name?, description?: string\|null, icon_url?: string\|null }` → `200 { community }` |
| DELETE | `/v1/communities/{id}` | Bearer (owner) | → `204` |
| POST | `/v1/communities/join` | Bearer | `{ invite_code }` → `200 { community }` (404 invalid, 409 already a member, 429 rate limit 10/5 min/IP) |
| POST | `/v1/communities/{id}/invite/rotate` | Bearer (owner/admin) | → `200 { community }` |
| GET | `/v1/communities/{id}/members` | Bearer (member) | → `200 { members }` |
| PATCH | `/v1/communities/{id}/members/{user_id}` | Bearer (owner/admin) | `{ role }` → `200 { member }` (`owner` assignment = transfer) |
| DELETE | `/v1/communities/{id}/members/{user_id}` | Bearer | → `204` (self = leave; owner/admin kick per rules) |
| GET | `/v1/communities/{id}/channels` | Bearer (member) | → `200 { channels }` |
| POST | `/v1/communities/{id}/channels` | Bearer (owner/admin) | `{ name, kind, topic?, position? }` → `201 { channel }` |
| PATCH | `/v1/channels/{id}` | Bearer (owner/admin) | `{ name?, topic?: string\|null, position? }` → `200 { channel }` |
| DELETE | `/v1/channels/{id}` | Bearer (owner/admin) | → `204` |

Limits mirrored client-side: community name 1–64, description ≤512, icon URL ≤512 `http(s)`;
channel name 1–32 `[a-z0-9_-]` (normalized lowercase; duplicate 409), topic ≤256, position 0–1000.

## Realtime client & messaging (Phase 3+4)

- **Realtime client (`src/lib/realtime.ts`, `src/features/realtime/RealtimeProvider.tsx`):**
  `RealtimeProvider` wraps the app inside `AuthProvider`. While authenticated it requests a
  single-use ticket with `POST /v1/auth/ws-ticket` through `authedRequest` (so a 401 goes through
  the existing single-flight refresh; a rejected refresh stops the client and lets the auth layer
  sign out), then connects to `${ws(s)://API_BASE}/v1/ws?ticket=…`. Tickets are never logged.
  Connection state is `idle | connecting | connected | reconnecting`; on close/error/ready-timeout
  the client reconnects with a fresh ticket and exponential backoff + jitter (≈0.5s → 1 → 2 → 4 →
  8 → 15s cap), resetting backoff on `ready`. Browser `online` and tab-visible events trigger an
  immediate attempt while waiting on backoff. Sign-out/unmount closes the socket and ignores late
  events. A monotonically increasing connection generation guards every async step and socket
  handler so stale sockets cannot overwrite newer state. Envelopes `{v:1,type,payload}` are parsed
  tolerantly — unknown types/fields and malformed payloads are ignored.
- **Workspace reconciliation (`useWorkspace.ts`):** every `ready` snapshot replaces
  communities/read state, keeps selections that are still valid (desktop falls back to the first
  community/first text channel; compact only keeps an existing valid selection and otherwise
  shows the communities list), updates channels for the selected community, refreshes open
  member lists and re-seeds unread state. `presence.updated` updates the online-user set shown on
  Community settings → Members rows (dot + visible "Online"/"Offline" + aria-label/title; "Unknown"
  while disconnected). `channel.created/updated/deleted`, `community.updated/deleted`,
  `community.member.joined/updated/removed` and `message.created` keep lists, roles, invite
  visibility, selected channels and unread markers in sync (REST remains the source of truth;
  events are idempotent and own REST mutations are not double-applied). Colophon/footer shows a
  `ConnectionStatus` line: **Live** / **Reconnecting…** / **Offline**.
- **Messages (`src/lib/messages-api.ts`, `src/features/chat/`):** opening a text channel loads the
  newest 50 messages (`GET /v1/channels/{id}/messages?limit=50`); "Load older messages" (and
  scrolling to the top) pages older messages with `next_before` while preserving scroll position.
  Rows follow the Cordial Press ledger: 56 px Azeret Mono timestamp margin, 40 px stamped avatar on
  the first message of a group, author + OWNER/ADMIN stamp, `(edited)`, plain-text pre-wrap bodies
  that wrap anywhere, date dividers, struck tombstones with no content/actions, and a floating
  "New messages" jump stamp when a live message arrives while scrolled up (>80 px from bottom).
  Live `message.created/updated/deleted` events are deduped/upserted by id; unknown edits trigger
  a latest-page refresh; every reconnect `ready` refreshes the open channel's latest page.
- **Composer (`MessageComposer`):** index-card slip with `TO: #channel`, focus Drop, auto-growing
  textarea (6 lines desktop / 4 mobile), 4,000 Unicode-code-point limit with 90% counter and paste
  trimming, Enter sends on fine pointers (Shift+Enter newline, IME-safe) and the Send stamp works
  everywhere; drafts persist per channel in memory while switching and clear after a successful
  send. Failures keep the draft with an inline alert; 429 uses `Retry-After` for a disabled-send
  countdown; 404 refreshes channels. Offline/reconnecting makes the composer read-only with the
  helper copy and shows the flat `ConnectionBanner` (offline copy + Retry, or "Reconnecting…").
  Drafts are memory-only and discarded on sign-out.
- **Edit/delete & permissions:** the restrained row menu (hover/focus or visible on touch, always
  keyboard reachable) offers Edit message and Delete message for the author or community
  owner/admin (tombstones have no actions). Editing is inline (Enter save on fine pointers, Escape
  cancel, 409 tombstoned/404 converts to tombstone and refetches). Delete uses the existing
  tonal-vermilion confirm dialog. The server remains authoritative.
- **Typing and read/unread:** typing.start is sent at most once per ~2.8s while the draft is
  non-empty (leading + trailing throttle); `typing.started` displays three small Drops + "Alex is
  typing…" / "Alex and Sam are typing…" / "Several people are typing…" for other users only and
  expires ~5s after the last signal. Read markers come from `ready.read_state` and
  `POST /v1/channels/{id}/read`, debounced ~450ms while viewing at the bottom/visible and flushed
  on channel switch; unread is derived from the latest known message id (seeded cheaply with
  `limit=1` per text channel and updated live) > `last_read_message_id`. Unread channel rows show
  the Cordial Drop plus `, unread` in the accessible name.
- **Compact/Android chat:** single-pane channel view pins the ledger scroll area and the composer
  above the footer/safe-area, keeps 44px targets, row actions visible on coarse pointers, no
  horizontal overflow at 360–390px, and no keyboard auto-open on entry.

## Friends, requests, blocks & search (Phase 5)

- **API client (`src/lib/friends-api.ts`):** typed functions + light guards for `GET /v1/friends`,
  `GET /v1/friends/requests`, `POST /v1/friends/requests`, accept/decline requests,
  `DELETE /v1/friends/{user_id}`, `PUT/DELETE /v1/blocks/{user_id}`, `GET /v1/blocks` and
  `GET /v1/users?query=` (URL-encoded). Existing `authedRequest` handles Bearer auth, single-flight
  refresh and retries. Error copy for add-friend/search/accept/decline/remove/block conditions and
  Retry-After countdowns lives in `src/features/auth/error-copy.ts`.
- **Navigation (`view: "community" | "friends"` in `Workspace.tsx`):** desktop adds a distinct
  **Friends** utility plate (Users icon, active stamp + marker, stamped pending badge, tooltip) to
  the community spine; the channel sidebar of the last community stays visible and clicking one of
  its channels returns to the community view. With no communities the Friends content spans the
  area right of the rail. Compact adds a top **Friends** row on the Communities root (icon, pending
  badge, 64 px stamp row) that pushes a single-pane Friends screen with a Back to communities bar.
  Creating/joining a community from Friends returns to the channel view. Phase 1–4 flows remain
  unchanged.
- **Friends view (`src/features/friends/FriendsView.tsx`, `AddFriendSearch.tsx`):** Fraunces
  masthead + measure rule + underline Tabs (`Friends`, `Requests (n)`, `Blocked`; active tab
  remembered in memory). **Friends tab:** Add-friend search block (labelled Username input,
  `username` placeholder, helper, ~300 ms debounce, Enter/Search button, clear button, prompt /
  skeleton / no-results / error+Retry states) with result rows showing avatar, name, `@username`,
  presence (Online/Offline/Unknown dot + text from the shared realtime online set, greyed/dashed
  Unknown while disconnected) and relationship-aware actions (`Add friend` → sending → `Request
  sent`/`Friends` disabled; reverse-pending hint linking to Requests; inline mapped errors; shared
  429 Retry-After countdown). Below is the accepted friends ledger: 48 px avatar stamp, name,
  `@username`, live presence, and a keyboard-reachable more menu (hover/focus on fine pointers,
  visible 44 px on touch) with **Remove friend** and **Block** confirm dialogs; empty state uses
  the Cordial Seal and points to search / sharing `@username`. **Requests tab:** incoming rows
  (avatar, name, `@username`, mono created date, "Wants to be friends", presence, Accept/Decline
  stamps, Block menu) with per-row busy states and stale/blocked error mapping; outgoing rows (to
  user, mono date, "Waiting for @username to accept.", Pending clock stamp) with no fake cancel
  action; separate empty notes. **Blocked tab:** blocked ledger with An `Unblock` stamp (no
  confirm; toast `Unblocked @username`), empty copy "You haven't blocked anyone.", and a graceful
  Retry error state when `GET /v1/blocks` is unavailable (e.g. 404 on an older server) or fails.
- **Realtime & state (`useFriends.ts`):** lists are loaded at the workspace level so the pending
  incoming badge updates even outside the Friends view. `friend.request.created` refetches requests
  idempotently and toasts once per request (`X sent you a friend request.`);
  `friendship.created`/`friendship.removed` silently refetch friends/requests/blocks (local
  actions already give feedback → no duplicate toasts); every realtime `ready` (reconnect)
  refetches all three lists because they are not in the ready snapshot. Local actions update
  optimistically and then silently reconcile: Accept (`You and @x are now friends.`), Decline
  (`Request declined.`), Remove (`Removed @x.`), Block (`Blocked @x.`, removes friendship/requests
  and hides both from search; unblocking does not restore friendship), Unblock (`Unblocked @x.`).
- **Limitations by design:** direct-message buttons remain absent; Call/Video call on accepted
  friend rows arrive with Phase 7 (see below); no cancel/withdraw outgoing friend request (no
  endpoint); no friendship restore on unblock; and no Friends presence cache across reconnect —
  Unknown shows while the realtime connection is down.

### API contract — Phase 5

| Method | Path | Body → Response |
| --- | --- | --- |
| GET | `/v1/friends` | → `200 { friends: PublicUser[] }` (username ASC) |
| GET | `/v1/friends/requests` | → `200 { incoming: FriendRequest[], outgoing: FriendRequest[] }` |
| POST | `/v1/friends/requests` | `{ user_id }` → `201 { request }` (400 self, 404 unknown, 403 blocked either direction, 409 pending/outgoing/reverse/accepted, 429 20/hour) |
| POST | `/v1/friends/requests/{id}/accept` | → `200 { friend: PublicUser }` (404, 403 requester/blocked, 409 not pending) |
| POST | `/v1/friends/requests/{id}/decline` | → `204` (recipient only) |
| DELETE | `/v1/friends/{user_id}` | → `204` (404 not friends) |
| PUT | `/v1/blocks/{user_id}` | → `204` (idempotent; removes any friendship/request row) |
| DELETE | `/v1/blocks/{user_id}` | → `204` (idempotent; does not restore friendship) |
| GET | `/v1/blocks` | → `200 { blocks: PublicUser[] }` (username ASC) |
| GET | `/v1/users?query=term` | → `200 { users: PublicUser[] }` (≤20, excludes self/blocks, prefix then username; 429 60/min) |

WS events consumed: `friend.request.created { id, from_user_id, to_user_id, created_at }`
(recipient connections), `friendship.created { friendship }`, `friendship.removed { user_a, user_b }`.

## Voice channels (Phase 6)

- **Dependency:** `livekit-client` **2.26.3** (official LiveKit JS SDK, added with `pnpm add`).
  It connects to the backend-minted LiveKit `url`/`token`; no token, room link or mic stream is
  logged or persisted. The bundle grows by the SDK (~1 MB minified); `vite build` emits a
  chunk-size warning but succeeds.
- **Signalling client (`src/lib/voice.ts`):** typed `POST /v1/channels/{id}/voice/join` and
  `GET /v1/channels/{id}/voice/participants` wrappers through `authedRequest` (single-flight
  refresh, one retry), strict-ish response guards, `VoiceParticipant` / `VoiceStateEntry` types,
  UUID helper and stable participant sorting (`joined_at` ASC, then `identity` ASC).
- **Connection manager (`src/features/voice/useVoice.ts`, `VoiceProvider.tsx`):** a single
  workspace-level state machine mounted inside `Workspace` (so it survives channel/community/Friends
  navigation, and unmounts on sign-out/session expiry):
  `idle → joining (token request → Room.connect → enable mic) → connected ⇄ reconnecting → idle`,
  with `error` for failed attempts. LiveKit handles reconnects; `RoomEvent.Reconnecting` /
  `Reconnected` and `ConnectionStateChanged` drive the `reconnecting` badge. Unexpected
  `RoomEvent.Disconnected` leaves the room torn down and shows "Voice disconnected" with Retry.
  Forced disconnect/toast rules: `channel.deleted` (joined channel) and a reconnect `ready` snapshot
  missing the channel → toast "This voice channel is no longer available."; `community.deleted`
  and `community.member.removed` for self → disconnect silently (workspace already notices);
  Leave → toast "Left {channel}.". Logout/session expiry releases everything on unmount.
- **Explicit microphone consent:** the mic is **never** requested by opening a community, selecting
  a voice channel, or rendering the pane. Only activating **Join voice**, **Switch here**, or
  **Try again** runs the sequence: `POST .../voice/join` → `new Room()` → attach listeners →
  `room.connect(url, token)` → `room.startAudio()` (autoplay unlock) →
  `room.localParticipant.setMicrophoneEnabled(true)`. If token fetch, connect, or mic permission
  fails, the room is disconnected, listeners/audio elements are removed, and a clear error state is
  shown (permission copy "Microphone access is blocked." with Try again/Dismiss; connect copy
  "Couldn't connect to voice."; API 400/403/404/429 mapping with Retry-After countdown). No
  half-connected room is left behind. Switching channels tears down the current room first, then
  joins the new one; if switching fails the error state clearly says you are no longer connected.
- **Controls & audio policy:**
  - **Mute** (`aria-pressed` = muted; "Mute microphone"/"Unmute microphone") calls
    `setMicrophoneEnabled(false/true)`. It is disabled while joining/reconnecting and while
    deafened (title "Undeafen to change your microphone.").
  - **Deafen** (`aria-pressed` = deafened; "Deafen"/"Undeafen") is **local only**: it mutes all
    remote audio elements (`muted = true`, `volume = 0`) and mutes the local mic. The previous mute
    state is remembered, so undeafening restores remote audio and either re-enables the mic (if it
    was live before) or leaves it muted (if it was already muted). If the mic cannot be muted the
    deafen is rolled back instead of claiming a false state.
  - **Leave** (visible "Leave", accessible name "Leave voice"; per the frozen Phase 6 contract —
    the older design copy called this "Disconnect") disconnects the room with `disconnect(true)`,
    releases local tracks, detaches/removes all remote audio elements, resets mute/deafen, returns
    to idle, and toasts "Left {channel}.". LiveKit notifies the server via webhook when the room
    empties.
  - **Remote media:** only `Track.Kind.Audio` tracks are attached (`TrackSubscribed` creates a
    hidden `<audio data-vimto-voice-audio={identity}>` appended to `document.body`;
    `TrackUnsubscribed`/participant disconnect/leave detach and remove them). Remote video is never
    attached in v1 (`TrackSubscribed` ignores non-audio tracks).
  - **Speaking:** `RoomEvent.ActiveSpeakersChanged` feeds the honey `CordialMeasure` ticks and
    "Speaking" labels on tiles/ON AIR strips/sheet rows (static ticks under reduced motion; no
    animation when nobody speaks). Muted/deafened flags use neutral secondary ink, never vermilion
    or Cordial red.
- **Roster & user mapping (`src/features/voice/roster.ts`):** while connected/joining a channel,
  LiveKit `room.localParticipant` + `room.remoteParticipants` are authoritative for live state
  (speaking, muted); server `ready.voice_states` / `voice.state.updated` participants are merged by
  identity to supply names/joined_at and to render channels the user is not joined to. Identity →
  `PublicUser` uses the signed-in user, the friends list, and best-effort `GET /v1/users/{id}`
  lookups cached in memory; otherwise falls back to the LiveKit/server name or a short id
  monogram. Ordering is stable (`joined_at` ASC, then identity ASC).
- **Voice UI (`src/features/voice/VoiceChannelView.tsx`, `VoiceControls.tsx`, `VoiceBar.tsx`):**
  - **Voice channel pane** (replaces the Phase 2 placeholder in `ChannelContent`): ON AIR strip
    with honey tally, `~channel` Fraunces title, mono count, Measure meter and participant tiles
    (avatar, display name, `@username`, "You" badge, Measure speaking indicator, Muted/Deafened
    flags); empty state "No one's here yet" with mic-stays-off copy; action panel with **Join
    voice** + explicit "Joining turns on your microphone" line when disconnected, **Switch here**
    (with "You're connected to ~X.") when connected elsewhere, **Joining voice…** while connecting,
    connected panel with visible muted/deafened flags, or the error alert with Try again/Dismiss.
  - **Desktop persistent ON AIR bar:** docked at the bottom of the channel sidebar above the user
    panel (does not cover the composer; stays visible while browsing text channels or Friends). It
    shows the honey tally (outlined while reconnecting), **ON AIR**, channel name as a button that
    navigates back to the voice channel (even from another community via
    `openChannelInCommunity`), community context/count, `role="status"` connection text
    ("Connected to X", "Reconnecting voice…", "Joining X…", or error via `role="alert"`), Measure
    meter, Mute/Deafen toggles and danger-outline Leave; error state shows Try again/Leave.
  - **Compact mini-bar + expanded sheet:** fixed 56 px + safe-area bar above the bottom edge with
    an expand button (`aria-label="Voice controls for ~X"`, ON AIR tally, channel, community/count,
    meter) plus 44 px Mute/Deafen/Leave icon buttons; `body:has(.voice-mini)` lifts toasts above
    it. The bottom sheet (`role="dialog"`, `aria-modal`, portal, scrim/Escape close, focus trap,
    focus returns to the mini-bar, closes without disconnecting) lists participant rows with
    Measure/status and full labelled Mute/Deafen/Leave stamp controls plus **View channel**.
  - **Channel rows:** voice rows show a stamped mono participant count from voice state (merged
    with the live room while joined), a honey border when someone is speaking, and an accessible
    name such as "lounge, voice channel, 2 people connected". Compact channel list uses the same
    counts.
- **Realtime (`src/lib/realtime.ts`, `RealtimeProvider.tsx`):** parser/types extended with
  `ready.voice_states` (optional for older servers; malformed entries skipped) and
  `voice.state.updated { channel_id, participants }`; `RealtimeProvider` exposes
  `voiceStates: Record<channelId, VoiceParticipant[]>`, resets it from every `ready`, updates on
  `voice.state.updated` (empty list removes the key), clears on `channel.deleted`, and prunes
  community channels on `community.deleted` / self `community.member.removed`.
- **Verified vs unverified (honest status):**
  - Verified with headless Edge against real API `:8080`, real LiveKit `:7880`, and Vite `:1420`
    using `--use-fake-device-for-media-stream --use-fake-ui-for-media-stream`: explicit consent
    (0 `getUserMedia` calls before Join, ≥1 after), real LiveKit connect, Mute/Unmute,
    Deafen/Undeafen (including restoring tracked mute state), hidden remote audio element for a
    second user with `muted`/`volume` toggling under deafen, remote mute state propagation, channel
    switch, connection persistence while browsing `#general` and Friends, bar channel navigation,
    compact mini-bar/sheet + 44 px targets + 390 px no-overflow, Leave cleanup, two-user roster
    and disconnect updates, synthetic `voice.state.updated` roster/sidebar rendering, and
    `channel.deleted` force-disconnect + toast. Permission-denied path verified with CDP
    `Browser.setPermission` (`Microphone access is blocked.`, Try again/Dismiss, no half-connected
    controls/audio, then grant + Try again connects). Friends real-API E2E (search → add →
    recipient toast/badge → accept → friends list → remove → re-add → block/Blocked tab → search
    hidden → unblock → search again, live `GET /v1/blocks` 200) passed 18/18.
  - **Not verified:** real human microphone capture, speaker playback / audible audio quality,
    acoustic speaking levels, real LiveKit webhook delivery (the dev config now enables the
    `webhook:` block at `http://host.docker.internal:8080/internal/livekit/webhook`, but the
    webhook-fed voice participants path was not re-run after that change; Phase 6 server state was
    exercised through a synthetic `voice.state.updated` frame), and physical Android device
    touch/permissions. 1:1 calls and camera/video are covered in the Phase 7 section below.

### API contract — Phase 6

| Method | Path | Body → Response |
| --- | --- | --- |
| POST | `/v1/channels/{id}/voice/join` | → `200 { url, token, room_name: "ch:<channel_id>", expires_at, expires_in }` (Bearer member; 400 text channel "Channel is not a voice channel"; 404 non-member/unknown; 429 30/5 min/user + Retry-After) |
| GET | `/v1/channels/{id}/voice/participants` | → `200 { participants: VoiceParticipant[] }` (server in-memory webhook state; may lag/be empty) |

`VoiceParticipant = { identity, user_id: Uuid|null, name: string|null, joined_at }`.
WS: `voice.state.updated { channel_id, participants }` to all community members; `ready` snapshot
adds `voice_states: [{ channel_id, participants }]` (only non-empty channels).

## Calls — 1:1 voice & video (Phase 7)

- **Signalling (`src/lib/calls-api.ts`):** typed `startCall(calleeId, video)`,
  `acceptCall`, `declineCall`, `cancelCall`, `endCall` through `authedRequest` (single-flight
  refresh + one retry) with runtime guards for `Call` / `CallResponse` / `CallMedia` (reuses the
  Phase 6 media shape). Tokens are never logged or persisted.
- **Realtime (`src/lib/realtime.ts`):** `call.ring { call_id, caller_id, callee_id, video }`,
  `call.accepted { call_id }`, `call.declined { call_id }`, `call.ended { call_id, reason:
  "declined"|"cancelled"|"timeout"|"ended" }` parsed tolerantly; existing events unchanged. Calls
  are ephemeral and not in `ready`. Peer identity → display info is resolved from the Friends row
  (outgoing) or `GET /v1/users/{id}` (incoming) with an in-memory per-session cache and short-id
  monogram fallback.
- **State manager (`src/features/calls/CallsProvider.tsx`):** a global `CallsProvider` mounted
  inside `VoiceProvider` in `Workspace` (so it renders one portal overlay above any view including
  Friends/compact and unmounts on sign-out). One call at a time:
  `idle → outgoing | incoming → connecting → active ⇄ reconnecting → idle` plus `error` (media
  failures) and `ended` (connection-lost disposition auto-dismissed after 2 s).
  - **Caller:** friend row **Call** / **Video call** → `POST /v1/calls` → `outgoing` overlay
    (“Calling {name}…”, “Ringing…” after the request is confirmed, **Cancel** → `POST cancel`,
    Escape cancels). `call.accepted` → `connecting` → LiveKit connect with saved caller media →
    `active`.
  - **Callee:** `call.ring` addressed to self while idle → `incoming` `alertdialog` with caller
    avatar/name/`@username`, “Incoming voice/video call”, **Decline** (`POST decline`) and
    **Accept** (`POST accept` → `connecting` → LiveKit connect with callee media → `active`).
    Escape declines incoming (frozen Phase 7 contract; the older design note said Escape was
    ignored). Ringing while already busy is best-effort declined via the API. 30 s timeout,
    decline, cancel, remote end and missed-call toasts come from the WS events; closed call ids are
    remembered briefly so duplicate events (`call.declined` + `call.ended`) cannot double-handle.
  - **Exclusivity with voice channels:** starting or accepting a call calls
    `voice.leave({ silent: true })` first, tearing down any active voice room/tracks; declining an
    incoming call while in voice keeps the voice connection. While a call is
    ringing/connecting/active/reconnecting (or starting), the voice pane’s **Join voice** /
    **Switch here** buttons are disabled with the inline hint **“Finish your call first.”**; after
    the call ends the voice UI returns to normal idle state (no auto-rejoin).
  - **Media (`livekit-client` 2.26.3):** `new Room()` → attach listeners → `room.connect(url,
    token)` → `startAudio()` → `setMicrophoneEnabled(true)` → for video calls
    `setCameraEnabled(true)`. Explicit consent: no `getUserMedia` for mic/camera before Start call
    (caller only requests while connecting after accept) or Accept (callee); verified by
    instrumenting `navigator.mediaDevices.getUserMedia`. Remote audio subscribes to a hidden
    `<audio data-vimto-call-audio>` element (exactly one audio path); remote video is attached to
    a muted `<video data-vimto-call-remote-video>` filling the stage; local camera is a muted
    mirrored `<video data-vimto-call-self-video>` in the self-view PiP. All listeners, audio/video
    elements, local tracks and the room are detached/disconnected on end, remote
    `ParticipantDisconnected`, `RoomEvent.Disconnected`, reconnect timeout, error or unmount.
    Track/participant events keep remote camera on/off (placeholder “{Name}'s camera is off”) and
    self-view (“Camera off”) in sync; `ActiveSpeakersChanged` drives the honey CordialMeasure and
    the voice-card avatar speaking ring (static under reduced motion).
  - **Failures & permissions:** LiveKit connect failure cleans up, best-effort `POST end`, and
    shows a `Close` error overlay so neither side is stranded. Microphone denied/unavailable
    tears down the half-connected room and keeps an error overlay with **Try again** (reconnect
    with the stored media token) and **End call**; if the peer already hung up, the blocked-mic
    error stays visible until the user resolves it. Camera denied/unavailable on a video call
    continues **audio only**: inline notice “Camera unavailable — audio only.”, Camera toggle
    disabled/off, self-view placeholder; the peer sees the camera-off avatar. Mid-call camera
    re-enable denial shows a toast and reverts the toggle. `Reconnecting`/`ConnectionStateChanged`
    drives the reconnecting overlay with media toggles disabled (End call stays active); restored
    within 10 s resumes, otherwise the call ends with “Call ended — connection lost.” and a toast.
    Local **End call** persists `POST /end` best-effort (404 still cleans up locally); the other
    side receives `call.ended` (or sees the LiveKit participant leave) → cleanup + toast (“Call
    ended.”, “Call declined.”, “Missed call from {name}.”, “No answer.”).
- **Call overlay (`src/features/calls/CallOverlay.tsx`, `src/styles/calls.css`):** portaled to
  `document.body` at `--z-call-overlay`, fixed warm-dark stage tokens in both themes, `#root`
  marked `inert` while open, focus trapped, initial focus on the heading container, focus returns
  to the invoking call button (or fallback main content) on close, toasts shift to top-center
  while the overlay is open. Incoming/outgoing cards use 112 px avatar stamp, Fraunces headline,
  `@username`, mono overline + 8 px honey tally, **Decline** danger-outline + **Accept** primary /
  **Cancel** secondary (≥48 px). Connecting card shows “Connecting…” + **End call**. Active voice
  call is a centered 560 px card with ON AIR overline, 112 px speaking-ring avatar, CordialMeasure,
  “Connected” + `mm:ss` timer, muted flags, and circular neutral Mute/Camera toggles + solid
  vermilion **End call** (60 px). Active video call fills the viewport with remote video or
  camera-off avatar/copy, top scrim header (ON AIR, name, Connected · timer, signals) and bottom
  scrim control cluster; self-view PiP is 120×160 desktop / 96×128 compact, mirrored, `aria-hidden`;
  compact 390 px has no horizontal overflow and controls stay ≥44–60 px inside safe areas. Toggle
  semantics: Mute aria-label swaps “Mute microphone”/“Unmute microphone” with `aria-pressed` =
  muted; Camera aria-label swaps “Turn camera off”/“Turn camera on” with `aria-pressed` = camera on
  (visible “Camera”/“Camera off” label; task contract wording — the design doc originally named
  the accessible control “Camera”); End call is always labelled “End call”. Hidden polite/alert
  live region announces state transitions (not the timer each second).
- **Entry points (`FriendsView.tsx`):** each accepted friend row has visible keyboard-reachable
  **Call @username** (phone icon) and **Video call @username** (video icon) stamp icon buttons
  (44 px on coarse pointers/compact; always visible on desktop rows); they are disabled during a
  local call or 429 cooldown and `startCall` ignores re-entry. Mapped start-call failures
  (400 self, 403 not friends, 404 missing, 409 already in a call / user busy, 429 Retry-After
  countdown, connectivity) are toasted.
- **Verified (headless Edge + fake media devices against live API `:8080` + real LiveKit `:7880`):**
  - Main calls E2E **32/32**: friends via real UI → Call/Video buttons → outgoing/incoming
    overlays (alertdialog/ARIA, focus heading, zero `getUserMedia` before Accept) → Decline (both
    close, toast, focus returns to invoker) → Cancel path (“Missed call from …”) → accepted real
    LiveKit video call (mic + camera requests only after Accept, remote video + mirrored self-view
    frames on both sides, single hidden remote-audio path, muted remote video) → timer ticks →
    camera off/on reflected on both sides (camera-off placeholder/avatar) → Mute propagates remote
    Muted flag → compact 390 px overlay layout (self-view 96×128, 52 px toggles, 60 px End call,
    no overflow) → End call closes both overlays with “Call ended.” toast and removes all media
    elements → voice-call variant (incoming/active copy, audio-only `getUserMedia`, no Camera
    control, avatar + Measure card, remote audio only) → remote End call.
  - Exclusivity E2E **7/7**: start call while in voice leaves voice first; accept call while in
    voice leaves voice first and connects; decline while in voice keeps voice; voice pane Join
    disabled with “Finish your call first.” hint while ringing, re-enabled after decline.
  - Camera-denied E2E **5/5** (CDP permission camera denied, mic granted): call connects audio
    only, inline “Camera unavailable — audio only.” notice, disabled Camera toggle off, self-view
    “Camera off”, peer sees Alice’s camera-off placeholder; Alice still receives Bob’s video; end
    clean.
  - Mic-denied E2E **3/3** (CDP microphone denied, caller): error overlay “Microphone access is
    blocked.” with Try again + End call, zero media elements, no half-connected room, survives
    peer hangup, End call closes and releases `inert`.
  - API smoke: `POST /v1/calls` 201 shape `{call, media}`, busy 409, cancel 204, accept 200,
    end 204.
- **Not verified / notes:** real human microphone and camera capture, audio/video quality,
  speaker output, and physical Android/Tauri device permissions/performance remain unverified
  (headless fake devices produce a synthetic test pattern/tone); the live busy-error path was
  only checked at the API level (UI mapping exists); 30 s ring timeout and the 10 s reconnect
  timeout were not waited out in E2E; camera/mic device-revocation mid-call aside from toggles
  was not exercised. The dev LiveKit webhook block is now enabled by infra for voice-state
  participants; call rooms are ephemeral and do not use server voice state.

### API contract — Phase 7

| Method | Path | Auth / Body → Response |
| --- | --- | --- |
| POST | `/v1/calls` | Bearer `{ callee_id, video }` → `201 { call, media }` (400 “Cannot call yourself”, 403 only friends, 404 user not found, 409 already in a call / user busy, 429 Retry-After) |
| POST | `/v1/calls/{id}/accept` | Bearer (callee, ringing) → `200 { call, media }` (403 only callee, 409 not ringing, 404) |
| POST | `/v1/calls/{id}/decline` | Bearer (callee, ringing) → `204` (403/409/404) |
| POST | `/v1/calls/{id}/cancel` | Bearer (caller, ringing) → `204` (403 only caller, 409/404) |
| POST | `/v1/calls/{id}/end` | Bearer (either, accepted) → `204` (409 not accepted, 404) |

`Call = { id, caller_id, callee_id, video, state: "ringing"|"accepted", created_at,
accepted_at|null }`; `media` has the same shape as Phase 6 voice join (`url`, `token`,
`room_name: "call:<id>"`, `expires_at`, `expires_in`). WS events: `call.ring`,
`call.accepted`, `call.declined`, `call.ended { call_id, reason }`.

## Prerequisites

| Tool | Notes |
| --- | --- |
| Node.js | 20.19+ or 22.12+ (developed on v24.21) |
| pnpm | 12.15.0 is pinned via `packageManager` in `package.json` |
| LiveKit server (voice) | Dev default `ws://127.0.0.1:7880` (see `infrastructure/livekit/livekit.dev.yaml`); the backend must be configured with the matching LiveKit URL/keys. Production uses `wss://livekit.<domain>` via Caddy. |
| Rust | stable toolchain, 1.77.2+ (for the Tauri shell) |
| Windows build tools | MSVC C++ Build Tools + Windows SDK (Tauri's standard Windows prerequisites) |
| WebView2 | Preinstalled on Windows 10/11; otherwise install the Evergreen Runtime |

On Linux, the `sync-secret-service` backend builds against the system DBus/Secret Service
development libraries (e.g. `libdbus-1-dev` / `pkg-config` on Debian/Ubuntu); on Windows and macOS
only the native platform backend compiles.

## Commands

Run everything from `apps/desktop/`:

```powershell
pnpm install        # install JS dependencies (pnpm-lock.yaml is committed)
pnpm dev            # Vite dev server only, http://localhost:1420 (strict port)
pnpm typecheck      # tsc --noEmit (TypeScript 7 native compiler)
pnpm build          # tsc --noEmit && vite build -> dist/
pnpm preview        # serve the production build locally
pnpm tauri dev      # run the Tauri desktop window (starts `pnpm dev` for you)
```

`pnpm tauri dev` is the normal way to run the Windows desktop app. The Vite dev server is pinned to
port **1420** (`strictPort: true`) because `src-tauri/tauri.conf.json` points `devUrl` at
`http://localhost:1420`. No JavaScript dependencies were added in Phase 1; the only extra crate is
`keyring` in the Tauri shell, and both fonts are vendored files (not npm dependencies).
Phase 6 added the only runtime UI dependency, `livekit-client` 2.26.3 (reused by Phase 7 calls).

Rust-side sanity check without launching the app:

```powershell
cargo check --manifest-path src-tauri/Cargo.toml
```

`src-tauri/Cargo.toml` declares an empty `[workspace]` so it stays independent of the repository-root
Rust workspace.

## Environment variables

Copy `.env.example` to `.env` (gitignored) and adjust as needed:

| Variable | Default | Purpose |
| --- | --- | --- |
| `VITE_API_URL` | `http://127.0.0.1:8080` | Base URL of the Vimto backend HTTP API. Trailing slashes are stripped; read at build/dev-server start (Vite `import.meta.env`, `envPrefix: ['VITE_', 'TAURI_ENV_*']`). |
| `VITE_WEB_COOKIE_SESSIONS` | unset (off) | Hosted web builds only: string `true` enables HttpOnly cookie sessions (`credentials: 'include'`, `{}` refresh/logout, no JS refresh token). Ignored inside Tauri. Read at build/dev-server start. |

The colophon health line calls `GET {VITE_API_URL}/healthz` with a 5 s timeout; auth requests
default to a 15 s timeout (logout uses 4 s). Changing `.env` requires restarting `pnpm dev` /
`pnpm tauri dev`.

### Android (later phase)

Do not initialize Android now. When the mobile phase starts (after the WebRTC/mic-permission spike):

```powershell
pnpm tauri android init
pnpm tauri android dev
```

On an Android emulator or physical device, `127.0.0.1` refers to the device itself, not your PC, so a
backend on the dev machine needs one of:

- `VITE_API_URL=http://<your-PC-LAN-IP>:8080` (ensure the backend binds a reachable interface and
  Windows Firewall allows it), or
- `adb reverse tcp:8080 tcp:8080` and keep `VITE_API_URL=http://127.0.0.1:8080` (also cover the Vite
  dev port if testing a live dev server on a physical device).

## Project layout

```
apps/desktop/
├─ index.html                 # Vite entry, title "Vimto", Drop favicon, pre-paint light-theme hook
├─ package.json               # vimto-desktop, pnpm@12.15.0, scripts
├─ pnpm-lock.yaml             # committed lockfile
├─ vite.config.ts             # React plugin, port 1420, envPrefix VITE_/TAURI_ENV_*, target es2021
├─ tsconfig.json              # strict + noUncheckedIndexedAccess, verbatimModuleSyntax, bundler resolution
├─ .env.example               # VITE_API_URL=http://127.0.0.1:8080 (+ commented VITE_WEB_COOKIE_SESSIONS=true)
├─ src/
│  ├─ main.tsx                # createRoot + StrictMode, theme hook, CSS imports
│  ├─ App.tsx                 # AuthProvider + state-based AuthGate (restoring/restore-failed/auth/shell)
│  ├─ vite-env.d.ts           # typed ImportMetaEnv (VITE_API_URL?, VITE_WEB_COOKIE_SESSIONS?)
│  ├─ lib/
│  │  ├─ api.ts               # apiRequest<T>, ApiError (status/code/retryAfterSecs/kind), getHealth()
│  │  ├─ auth-api.ts          # typed auth/user endpoints + runtime response guards (cookie-aware refresh/logout)
│  │  ├─ session-mode.ts      # usesWebCookieSessions(): flag true && not Tauri runtime
│  │  ├─ communities-api.ts   # typed Phase 2 communities/members/channels endpoints + guards
│  │  ├─ messages-api.ts      # typed Phase 4 messages/read-state endpoints + guards
│  │  ├─ friends-api.ts       # typed Phase 5 friends/requests/blocks/search endpoints + guards
│  │  ├─ voice.ts             # typed Phase 6 voice join/participants endpoints + voice wire types/guards
│  │  ├─ calls-api.ts         # typed Phase 7 call start/accept/decline/cancel/end endpoints + guards
│  │  ├─ realtime.ts          # ticket WS client, backoff/reconnect, tolerant event parser (voice + call events)
│  │  ├─ useMediaQuery.ts     # tiny matchMedia hook (desktop vs compact workspace switch)
│  │  └─ secure-store.ts      # serialized Tauri invoke wrapper + in-memory browser-dev fallback
│  ├─ components/             # CordialMotifs, Wordmark, Brand, Icon, Button, IconButton, TextField,
│  │                          # Alert, Avatar, Dialog/ConfirmDialog, Menu, Tabs, Toast, EmptyState,
│  │                          # ErrorState, Skeleton, CommunityPlate, ChannelRow, CopyField, RoleBadge,
│  │                          # MemberRow, MessageRow, ConnectionStatus, ConnectionBanner, UnreadDropMarker,
│  │                          # PresenceIndicator
│  ├─ features/auth/          # AuthProvider, session (single-flight refresh; cookie/native modes), LoginForm,
│  │                          # RegisterForm, AuthScreen (poster + slip), SplashScreen, RestoreFailedScreen,
│  │                          # SessionPersistenceNote, validation, error-copy
│  ├─ features/realtime/      # RealtimeProvider/useRealtime (session-bound client, presence, voiceStates)
│  ├─ features/communities/   # useWorkspace store, Workspace orchestrator, CommunityRail, ChannelSidebar,
│  │                          # ChannelContent, CompactWorkspace, Create/Join dialogs, ChannelDialogs,
│  │                          # CommunitySettingsDialog (General/Invites/Members/Channels), validation
│  ├─ features/chat/          # useMessages, TextChannelView, MessageLedger, MessageComposer, TypingIndicator, DateDivider
│  ├─ features/friends/       # useFriends, FriendsView, AddFriendSearch
│  ├─ features/voice/         # VoiceProvider/useVoice (LiveKit state machine), roster, VoiceChannelView,
│  │                          # VoiceControls, VoiceBar (desktop sidebar strip, compact mini-bar + sheet)
│  ├─ features/calls/         # CallsProvider (1:1 call state machine + LiveKit media), CallOverlay (ringing,
│  │                          # connecting, active voice/video, reconnecting, error, ended)
│  ├─ features/shell/         # AuthenticatedShell (hosts CommunitiesWorkspace), ProfileDialog, ProfileEditor, HealthIndicator
│  ├─ styles/
│  │  ├─ tokens.css           # Cordial Press tokens generated from docs/design/DESIGN_TOKENS.md (both @font-face)
│  │  ├─ global.css           # reset, type-role utilities, focus ring, visually-hidden, motion/high-contrast
│  │  ├─ components.css       # motifs, wordmark, stamp buttons, fields, alerts, avatars, stamp badges
│  │  ├─ auth.css             # poster + invitation slip, splash, restore-failed slip
│  │  ├─ shell.css            # Phase 1 leaf/masthead/colophon styles kept for shared leaf/profile editor
│  │  ├─ workspace.css        # Phase 2 workspace, compact stack, dialogs/sheets, menus, settings, toasts
│  │  ├─ chat.css             # Phase 3/4 ledger rows, composer slip, typing, unread, presence, banners
│  │  ├─ friends.css          # Phase 5 Friends surface, rail Friends plate, compact entry, presence/rows
│  │  ├─ voice.css            # Phase 6 voice pane, ON AIR strip/tiles, sidebar bar, compact mini-bar/sheet
│  │  └─ calls.css            # Phase 7 call overlay stage/cards/controls, video stage + PiP, friend call buttons
│  └─ assets/fonts/
│     ├─ fraunces-latin-full-normal.woff2   # Fraunces variable (Latin, 121,016 bytes)
│     ├─ OFL.txt                            # SIL OFL 1.1 for Fraunces
│     ├─ azeret-mono-latin-wght-normal.woff2 # Azeret Mono variable (Latin, 26,164 bytes)
│     └─ azeret-mono-OFL.txt                # SIL OFL 1.1 for Azeret Mono (upstream LICENSE)
└─ src-tauri/
   ├─ Cargo.toml              # vimto-desktop, lib vimto_desktop_lib, keyring 3 (native stores)
   ├─ build.rs                # tauri_build::build()
   ├─ tauri.conf.json         # window 1280x800 (min 360x600), bundle icons
   ├─ capabilities/default.json  # core:default for the "main" window
   ├─ icons/                  # app-icon.svg (Cordial Press Drop) + generated PNG/ICO/ICNS/Android/iOS sets
   └─ src/
      ├─ main.rs              # entry point calling vimto_desktop_lib::run()
      ├─ lib.rs               # Tauri builder + invoke_handler for the secure-store commands
      └─ secure_store.rs      # keyring-backed refresh token commands (store/load/clear)
```

## Styling — Cordial Press

No CSS framework. `src/styles/tokens.css` is a faithful translation of
`docs/design/DESIGN_TOKENS.md` (**Cordial Press**): primitives on `:root`; dark semantic tokens on
`:root, [data-theme="dark"]`; light overrides on `[data-theme="light"]`; component-tier tokens
across all theme scopes; type roles (`poster`, `display-lg/sm`, `headline`, `overline`,
`mono-md`, `mono-sm`), spacing, the shrunk radii scale (2/4/6/8/10 px — `--radius-2xl` retired),
borders (`--border-width-ink` 1.5 px), **hard print shadows** (`--shadow-print-0…6`, zero blur —
the blurred `--shadow-0…4` tokens are retired), press transforms (`--press-lift` / `--press-down`),
signature ink/Drop/pattern tokens and motif tokens for the Drop, Measure and Seal. Component CSS
consumes semantic/component tokens only and contains **no raw hex values**.

- **Five signature moves:** (1) the **CordialDrop** is the tittle of the `Vımto` wordmark and the
  registration-code prefix, seal centre, folio lead and watermark; (2) every action is a **stamp**
  (4 px radius, 1.5 px ink outline, hard offset print shadow, hover lift −1 px only on fine
  pointers, +2 px press / shadow-0 in 90 ms, separate 2 px focus ring); (3) real sequences are
  **numbered** in Azeret Mono (`01`–`04` auth fields, `01`–`03` membership rows, `PROFILE · 01`),
  with decorative indices `aria-hidden`; (4) auth is **printed matter**: a ruled poster leaf
  (stacked Fraunces tagline, measure grid + vertical Cordial margin rule, oversized Drop watermark,
  folio) overlapped by an invitation slip (432 px, 5 px hard shadow, flat 4 px Cordial spine,
  `RETURNING MEMBER` / `NEW MEMBER` stamp, ruled fields, Drop-stamped code box); (5) the signed-in
  shell is a **two-leaf spread** — numbered "You're in" membership leaf + ruled Profile slip —
  followed by a colophon footer with the server status line and Retry.
- **Compact / Android (<1024 px auth, <900 px shell):** the poster collapses into a compact masthead
  above the slip (16 px side margins, 3 px print shadow, 48 px fields on touch), and the shell
  leaves stack in a single column. Safe-area insets, 44 px touch targets, 16 px touch input text,
  and responsive layouts down to ~320–360 px are preserved.
- **Surfaces & depth:** warm ink canvas `#171411` (dark default) with flat leaves and hairline/ink
  borders; light mode uses oat-paper surfaces when `data-theme="light"` is set. No gradients
  (except the deterministic measure-grid hairlines on poster/splash backdrops, suppressed under
  forced colors / increased contrast), no blur, glow or glass.
- **Icons:** a single inline Lucide-style outline set (`src/components/Icon.tsx`, 1.75 px stroke,
  round caps/joins, `aria-hidden`, `focusable="false"`). The Drop, Measure and Seal are bespoke
  inline SVG motifs (`src/components/CordialMotifs.tsx`) using the exact geometry from `BRAND.md`.
- **Theme hook:** `index.html` sets `data-theme="light"` before first paint when the OS reports
  `prefers-color-scheme: light`, and `src/main.tsx` keeps it in sync if the preference changes.
  Dark is the default. There is no in-app theme toggle yet.
- **Accessibility built in:** visible `<label>` for every field, errors linked via `aria-invalid` +
  `aria-describedby` with icon + text, focus moved to the first invalid field on submit and to
  form-level alerts (or back to Password on wrong credentials), `role="alert"` / `role="status"`
  for dynamic messages, heading focus on view changes for touch viewports, 44 px touch targets and
  16 px input text under `(pointer: coarse)`, `prefers-reduced-motion` removing press transforms
  and settling/animation (static Measure ticks), and `forced-colors` / `prefers-contrast: more`
  fallbacks that drop print shadows and the measure grid. Decorative poster, watermark, grid,
  folio, seal, index and motif elements are `aria-hidden`.

### Fonts & licensing

Both fonts are bundled locally (no CDN, no runtime network request, not npm runtime dependencies):

- **Fraunces** (Undercase Type / The Fraunces Project Authors, SIL OFL 1.1) — wordmark, auth
  poster tagline, `You're in` and page-level state headings. `src/assets/fonts/fraunces-latin-full-normal.woff2`
  (121,016 bytes, variable weight 100–900, `font-display: swap`); license at
  `src/assets/fonts/OFL.txt`.
- **Azeret Mono** (Displaay / Martin Vácha, SIL OFL 1.1) — overlines, indices, counts, codes,
  technical hints only (never paragraphs, messages, labels or buttons). Copied from
  `@fontsource-variable/azeret-mono@5.3.1` to
  `src/assets/fonts/azeret-mono-latin-wght-normal.woff2` (26,164 bytes, Latin subset, variable
  weight 100–900, `font-display: swap`); license at `src/assets/fonts/azeret-mono-OFL.txt`
  (the package's `LICENSE`/OFL text). The package itself was installed temporarily outside the
  repo and is not referenced by `package.json`.
- All UI reading text, labels, buttons and messages stay on the system stack (`--font-ui`: Segoe UI
  Variable on Windows, Roboto on Android). Include both OFL texts in third-party notices when
  packaging releases.

## Security notes (Phase 1)

- Access tokens live only in webview memory; refresh tokens only in OS secure storage (or the
  explicit in-memory browser-dev fallback). Passwords are never stored, logged, or placed in URLs;
  the register form keeps the password only long enough to call login once.
- `app.security.csp` is still `null` in `tauri.conf.json`; tighten it (explicit `connect-src` for
  the backend origin, `img-src` for avatar URLs, etc.) before shipping real features.
- The only custom Tauri commands are the three secure-store commands; they accept/return the
  opaque refresh token string and never log it.
- Sign-out revokes server-side best-effort; local tokens are always cleared even if the network is
  down.
- Android signing keys, CSP hardening and release bundling are out of scope for Phase 1.

## Regenerating icons

The app icon source is `src-tauri/icons/app-icon.svg` — the Cordial Press artwork: a full-bleed
warm oat-paper field (`#F4EEE3`) with one centred Cordial Drop (`#941634`, ~56% of canvas height),
a 1.5% ink outline, a hard 3.5% down-right ink print shadow and a tiny paper-colour 5-tick
Measure cut in the belly. No text, gradients, glow or rounded frame. To regenerate every raster
icon from it:

```powershell
pnpm exec tauri icon src-tauri/icons/app-icon.svg
```

`tauri.conf.json` references `icons/32x32.png`, `icons/128x128.png`, `icons/128x128@2x.png`,
`icons/icon.icns` and `icons/icon.ico`; the CLI also refreshes the Windows Store logos and the
Android/iOS sets used by the deferred mobile phase. The CLI rasterizes the single 1024 px master
for every size, so the 16–24 px `.ico` frames carry the same outline/shadow artwork (slightly
softer than a dedicated simplified small-size drawing).

## Troubleshooting

- **Auth requests fail with network/CORS errors**: confirm the backend is running
  (`curl http://127.0.0.1:8080/healthz`), check `.env` / `VITE_API_URL`, and remember Vite only
  reads `VITE_*` variables at dev-server start (restart `pnpm dev` / `pnpm tauri dev` after changing
  `.env`). The server must allow the webview/dev origin in `VIMTO_CORS_ORIGINS`.
- **429 never shows a countdown**: the `Retry-After` header is not readable cross-origin; add
  `Retry-After` to the backend's `Access-Control-Expose-Headers`.
- **Session does not survive a reload in `pnpm dev`**: expected for memory-only browser dev — a
  plain browser tab has no OS keychain, so the refresh token is memory-only (the auth screen shows
  the browser-preview note and the shell shows the memory-only band). Use `pnpm tauri dev` (Windows
  Credential Manager) to exercise native persistence, or build with `VITE_WEB_COOKIE_SESSIONS=true`
  and a cookie-enabled backend for the hosted web cookie mode (see **Hosted web mode**).
- **Hosted cookie mode still logs out on reload**: confirm the build had
  `VITE_WEB_COOKIE_SESSIONS=true` at build time, the page and API are same-site/HTTPS so the
  `Secure; SameSite=Lax` `vimto_refresh` cookie is stored for `Path=/v1/auth`, the API returns
  `Access-Control-Allow-Credentials: true` with the exact web origin, and `VIMTO_WEB_SESSION_COOKIES=true`
  is set on the server. A 401 startup refresh is intentionally silent on first visit.
- **Sign out works but cookie remains on a network failure**: expected best-effort revoke — local
  state is cleared immediately; the HttpOnly cookie is cleared by the server on the next successful
  logout/refresh rejection (or when you press Sign in with another account while online).
- **"This session is kept in memory only" appears in Tauri**: the keyring write failed (check
  Windows Credential Manager access); the user stays signed in for the current run.
- **Colophon says "Server: unreachable"**: the auth screens still work; sign-in reports the
  connection error. Check `VITE_API_URL` and use **Retry** in the colophon.
- **Port 1420 already in use**: another Vite instance is running; stop it (the strict port is
  intentional so Tauri always finds the right server).
- **Voice join fails with "Couldn't connect to voice."**: check that the LiveKit server is
  reachable at the `url` returned by `POST /v1/channels/{id}/voice/join` (dev
  `ws://127.0.0.1:7880`) and that the backend's LiveKit URL/API key/secret match the server.
- **"Microphone access is blocked."**: the browser/webview denied the microphone. Allow microphone
  access for the app origin (or OS privacy settings) and press **Try again**; the microphone is
  only requested after **Join voice** / **Switch here** / **Join call** / **Video call** /
  **Accept** / **Try again**.
- **"Camera unavailable — audio only." on a video call**: camera permission was denied or no
  camera is available; the call continues over audio, the Camera toggle is disabled, and the peer
  sees your camera-off avatar. Allow camera access and start a new call to send video.
- **"Couldn't connect the call."**: check LiveKit reachability for `POST /v1/calls` media URLs
  (`ws://127.0.0.1:7880` in dev) and that the backend LiveKit URL/key/secret match the server. The
  client best-effort ends the call so the peer is not stranded.
- **Voice rows show no participants for channels you are not in**: the server roster comes from
  LiveKit webhooks (`POST /internal/livekit/webhook`), which require the LiveKit `webhook:` block
  (enabled in the dev config) and a reachable API URL from the LiveKit container. While you are
  connected, your own room roster still updates live via the LiveKit SDK.
