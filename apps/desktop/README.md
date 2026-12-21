# Vimto Desktop

Vimto's desktop client: a single **React 19 + TypeScript + Vite** frontend wrapped in a **Tauri 2** shell, styled with the **Cordial Press** identity ("a private cellar, set in ink — one drop, pressed by hand"; see `docs/design/BRAND.md` and `docs/design/DESIGN_TOKENS.md`).

- **Windows PC** (Tauri 2 desktop) is the current PC target.
- **Android** (Tauri 2 mobile, reusing the same frontend) is deferred to a later phase, pending a
  WebRTC / microphone-permission spike. The layout is responsive down to ~360 px and the Vite build
  targets `es2021` so it stays WebView-friendly.
- The frontend only talks to the backend through HTTP/WS APIs (`VITE_API_URL`); it never depends on
  backend internals.

> **Phase 5 (Friends, requests, blocks & search) status:** the shell now includes a Friends
> destination (utility plate on the desktop spine + top entry on the compact Communities root)
> with a Cordial Press Friends view: debounced username search with relationship-aware Add friend
> actions, accepted friends ledger with live presence and remove/block menus, incoming/outgoing
> requests with Accept/Decline/Block (outgoing shows Pending, no cancel endpoint), and a Blocked
> tab with Unblock. Pending incoming requests appear as a stamped badge on the rail/compact entry
> and Requests tab; realtime friend events and every `ready` resync keep lists current. Calling
> and direct-message buttons are intentionally absent until later phases. Voice remains an honest
> placeholder (Phase 6).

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
  transport error.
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
- **Refresh token (plain-browser dev, no Tauri):** there is no OS keychain in a browser tab, so
  `src/lib/secure-store.ts` keeps the token in a module-level variable only. It is lost on reload
  (dev-only fallback; browser web storage is never used for tokens). The UI states this honestly:
  the auth screen shows a small margin note below the paste-up, and the signed-in shell shows the
  quiet notice band "This session is kept in memory only and ends when you reload the app."
  whenever the session is not persisted.
- No `localStorage`, `sessionStorage`, cookies, files or logs contain tokens. Only token hashes
  exist server-side.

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
- **Honest placeholders:** text channels print "Messages arrive in Phase 4"; voice channels print
  "Voice channels arrive in a later phase" with no Join/mic controls. Empty states use the
  Cordial Seal + Fraunces heading + Create/Join actions; loading uses flat skeletons; offline /
  server errors offer Retry.
- **Kept from Phase 1:** the Profile editor (now in a dialog, same PATCH-only-changed and
  `null`-clear semantics), direct Sign out (no confirmation), the browser memory-only note and
  the server health colophon (desktop sidebar/empty state, compact footer, profile dialog).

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
- **Limitations by design:** no Call/Video/DM buttons (arrive with Phase 6/7), no cancel/withdraw
  outgoing request (no endpoint), no friendship restore on unblock, and no Friends presence cache
  across reconnect — Unknown shows while the realtime connection is down.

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

## Prerequisites

| Tool | Notes |
| --- | --- |
| Node.js | 20.19+ or 22.12+ (developed on v24.21) |
| pnpm | 12.15.0 is pinned via `packageManager` in `package.json` |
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
├─ .env.example               # VITE_API_URL=http://127.0.0.1:8080
├─ src/
│  ├─ main.tsx                # createRoot + StrictMode, theme hook, CSS imports
│  ├─ App.tsx                 # AuthProvider + state-based AuthGate (restoring/restore-failed/auth/shell)
│  ├─ vite-env.d.ts           # typed ImportMetaEnv (VITE_API_URL?)
│  ├─ lib/
│  │  ├─ api.ts               # apiRequest<T>, ApiError (status/code/retryAfterSecs/kind), getHealth()
│  │  ├─ auth-api.ts          # typed auth/user endpoints + runtime response guards
│  │  ├─ communities-api.ts   # typed Phase 2 communities/members/channels endpoints + guards
│  │  ├─ messages-api.ts      # typed Phase 4 messages/read-state endpoints + guards
│  │  ├─ friends-api.ts       # typed Phase 5 friends/requests/blocks/search endpoints + guards
│  │  ├─ realtime.ts          # ticket WS client, backoff/reconnect, tolerant event parser
│  │  ├─ useMediaQuery.ts     # tiny matchMedia hook (desktop vs compact workspace switch)
│  │  └─ secure-store.ts      # serialized Tauri invoke wrapper + in-memory browser-dev fallback
│  ├─ components/             # CordialMotifs, Wordmark, Brand, Icon, Button, IconButton, TextField,
│  │                          # Alert, Avatar, Dialog/ConfirmDialog, Menu, Tabs, Toast, EmptyState,
│  │                          # ErrorState, Skeleton, CommunityPlate, ChannelRow, CopyField, RoleBadge,
│  │                          # MemberRow, MessageRow, ConnectionStatus, ConnectionBanner, UnreadDropMarker,
│  │                          # PresenceIndicator
│  ├─ features/auth/          # AuthProvider, session (single-flight refresh), LoginForm, RegisterForm,
│  │                          # AuthScreen (poster + slip), SplashScreen, RestoreFailedScreen, validation, error-copy
│  ├─ features/realtime/      # RealtimeProvider/useRealtime (session-bound client, presence, status)
│  ├─ features/communities/   # useWorkspace store, Workspace orchestrator, CommunityRail, ChannelSidebar,
│  │                          # ChannelContent, CompactWorkspace, Create/Join dialogs, ChannelDialogs,
│  │                          # CommunitySettingsDialog (General/Invites/Members/Channels), validation
│  ├─ features/chat/          # useMessages, TextChannelView, MessageLedger, MessageComposer, TypingIndicator, DateDivider
│  ├─ features/friends/       # useFriends, FriendsView, AddFriendSearch
│  ├─ features/shell/         # AuthenticatedShell (hosts CommunitiesWorkspace), ProfileDialog, ProfileEditor, HealthIndicator
│  ├─ styles/
│  │  ├─ tokens.css           # Cordial Press tokens generated from docs/design/DESIGN_TOKENS.md (both @font-face)
│  │  ├─ global.css           # reset, type-role utilities, focus ring, visually-hidden, motion/high-contrast
│  │  ├─ components.css       # motifs, wordmark, stamp buttons, fields, alerts, avatars, stamp badges
│  │  ├─ auth.css             # poster + invitation slip, splash, restore-failed slip
│  │  ├─ shell.css            # Phase 1 leaf/masthead/colophon styles kept for shared leaf/profile editor
│  │  ├─ workspace.css        # Phase 2 workspace, compact stack, dialogs/sheets, menus, settings, toasts
│  │  ├─ chat.css             # Phase 3/4 ledger rows, composer slip, typing, unread, presence, banners
│  │  └─ friends.css          # Phase 5 Friends surface, rail Friends plate, compact entry, presence/rows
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
- **Session does not survive a reload in `pnpm dev`**: expected — a plain browser tab has no OS
  keychain, so the refresh token is memory-only (the auth screen shows the browser-preview note
  and the shell shows the memory-only band). Use `pnpm tauri dev` (Windows Credential Manager) to
  exercise persistence.
- **"This session is kept in memory only" appears in Tauri**: the keyring write failed (check
  Windows Credential Manager access); the user stays signed in for the current run.
- **Colophon says "Server: unreachable"**: the auth screens still work; sign-in reports the
  connection error. Check `VITE_API_URL` and use **Retry** in the colophon.
- **Port 1420 already in use**: another Vite instance is running; stop it (the strict port is
  intentional so Tauri always finds the right server).
