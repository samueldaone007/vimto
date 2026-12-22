# Vimto Desktop

Vimto's desktop client: a single **React 19 + TypeScript + Vite** frontend wrapped in a **Tauri 2** shell, styled with the **Modern Cordial** direction (deep warm charcoal, carmine primary, quiet surfaces, Instrument Sans + JetBrains Mono, and the **Meet V** brand mark; see `docs/design/BRAND.md` and `docs/design/DESIGN_TOKENS.md`).

- **Windows PC** (Tauri 2 desktop) is the current PC target.
- **Android** (Tauri 2 mobile, reusing the same frontend) is deferred to a later phase, pending a
  WebRTC / microphone-permission spike. The layout is responsive down to ~360 px and the Vite build
  targets `es2021` so it stays WebView-friendly.
- The frontend only talks to the backend through HTTP/WS APIs (`VITE_API_URL`); it never depends on
  backend internals.
- **Hosted web mode:** build with `VITE_WEB_COOKIE_SESSIONS=true` to keep browser sessions in the
  server's HttpOnly refresh cookie across reloads (see **Hosted web mode** below). Tauri ignores
  the flag and keeps the OS keyring + body-token flow.

> **Phase 5 (Friends, requests, blocks & search) status:** the single desktop sidebar carries the
> **Friends** destination with People / Online / Requests / Blocked filters (and the compact
> Communities root has a top Friends entry). The Modern Cordial Friends view is
> centered (`max-w-4xl`, 896 px): debounced username lookup on the People tab with
> relationship-aware **Add Friend** actions, accepted friends with live presence and remove/block
> menus, incoming/outgoing requests with **Accept** / **Decline** / **Block** (outgoing shows
> Pending, no cancel endpoint), and a Blocked list with **Unblock**. Realtime friend events and
> every `ready` resync keep lists current. 1:1 **Voice** and **Video** actions live on accepted
> friend rows (Phase 7 below).
>
> **Phase 6 (Voice channels) status:** voice channels open a Modern Cordial voice pane with
> explicit **Join** consent, **Switch here** when connected elsewhere, **Mute** / **Deafen** /
> **Leave**, and a sidebar **On Air** card (desktop) showing the active room, participants and
> Join/Leave controls, or a compact voice strip above the composer, backed by the official
> `livekit-client` (2.26.3) SDK. Voice survives browsing channels and Friends and disconnects on
> Leave, logout/unmount, deleted channel/community, or removal from the community. Server
> voice-state participants render from `ready.voice_states` / `voice.state.updated`. Real
> microphone/audio verification still needs a human; headless Edge with fake media exercised the
> real LiveKit connection.
>
> **Phase 7 (1:1 calls) status:** accepted friend rows expose **Voice** and **Video** actions.
> A global app-modal `CallOverlay` handles outgoing ringing (**Cancel**), incoming
> `alertdialog` ring (**Accept** / **Decline**, Escape declines, no media requested before Accept),
> connecting, active voice stage, active full-bleed video call (remote video, remote camera-off
> placeholder, mirrored self-view PiP, **Mute microphone** / **Camera** / **End Call**), reconnecting,
> error and ended dispositions. Calls and voice channels are mutually exclusive (starting or
> accepting a call leaves voice first; voice Join/Switch is disabled with a "Finish your call
> first." hint while ringing/busy). Signalling uses the frozen `/v1/calls` REST routes plus
> best-effort WS events (`call.ring`, `call.accepted`, `call.declined`, `call.ended`); media uses
> real LiveKit rooms with the existing `livekit-client` 2.26.3. Microphone denial keeps an error
> overlay with Try again/End Call; camera denial continues audio-only with an inline notice and a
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
- **Profile:** the Profile dialog sends `PATCH /v1/users/me` with only changed fields; clearing Bio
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
  honestly: the auth screen shows a small margin note below the auth card, and the signed-in shell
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

## PWA (installable web app)

The hosted HTTPS web build is an installable Progressive Web App aimed first at iPhone
Safari, with Android/desktop Chrome support. Tauri remains a native shell and never registers
the web service worker or shows install hints.

- **Install paths:** iPhone/iPad Safari: Share → **Add to Home Screen** (opens standalone with
  the dark `#111110` status bar / theme color). Android and desktop Chrome: open the community /
  account menu and choose **Install app** when the browser offers its install prompt.
- **Install UI:** `beforeinstallprompt` is captured and exposed as **Install app** in the desktop
  sidebar switcher menu and the compact navigation sheet; it is hidden once installed/standalone
  (`display-mode: standalone` or `navigator.standalone`) or inside Tauri. iOS Safari (not
  standalone) gets a quiet, dismissible in-flow note on the auth card and in the signed-in
  sidebar/compact workspace: “Add Vimto to your Home Screen: tap Share, then Add to Home Screen.”
  Dismissal and prompt state are in-memory only (no `localStorage`/`sessionStorage`) and reset
  per page session.
- **Manifest & icons (`apps/desktop/public/`):** `manifest.webmanifest` carries
  `name`/`short_name` “Vimto”, description “Private communication, without the bloat.”, `id`/`start_url`/
  `scope` `/`, `display: standalone`, `orientation: any`, theme/background `#111110`, and icons
  `icons/icon-192.png` (192×192 any), `icons/icon-512.png` (512×512 any) and
  `icons/maskable-512.png` (512×512 maskable, opaque full-bleed background with the Meet V tile
  at 72%). `index.html` adds `/manifest.webmanifest`, `apple-touch-icon` (`icons/apple-touch-icon.png`,
  180×180 opaque), and the Apple/mobile web-app meta tags (`apple-mobile-web-app-capable`,
  `apple-mobile-web-app-status-bar-style: black-translucent`, `apple-mobile-web-app-title: Vimto`,
  `mobile-web-app-capable`). The existing inline Meet V SVG favicon and `theme-color` stay.
- **Service worker (`public/sw.js` template → `dist/sw.js`):** at build time the small Vite plugin
  in `vite.config.ts` (`vimto-pwa-service-worker`, build-only `closeBundle`) reads the copied
  `dist/sw.js` template and injects a content-hash `BUILD_ID` plus the precache list: `/`,
  `/index.html`, `/manifest.webmanifest`, the four icons, and every hashed `/assets/*` JS/CSS/woff2
  file Vite emitted (including both bundled fonts). Cache name is `vimto-shell-<buildId>`.
  - **Install:** `cache.addAll(precache)` then `self.skipWaiting()`.
  - **Activate:** deletes older `vimto-shell-*` caches then `clients.claim()`.
  - **Fetch (GET only):** identical-origin static shell only. Navigations are network-first with
    fallback to cached `/index.html`; `/assets/*`, `/icons/*`, `/manifest.webmanifest` and `.woff2`
    are cache-first (fetch + put fallback); other same-origin GETs are network-first with cache
    fallback. Only basic same-origin `200 OK` responses are cached. Cross-origin requests (API,
    WebSocket, LiveKit), non-GET requests, `/v1/*`, `/internal/*` and `/sw.js` itself are never
    intercepted or cached. No cookies, tokens, auth responses, messages or API data enter the cache.
- **Registration:** `src/lib/pwa.ts` registers `/sw.js` only when `import.meta.env.PROD` and not
  `isTauriRuntime()`; `pnpm dev` never registers a service worker and the Tauri build is unaffected.
  Registration happens on `load`, logs updates/errors via `console.debug`, and does not force reloads.
- **Offline scope & limits:** offline, the cached app shell, fonts, styles, manifest and icons load
  (Login or the current in-memory UI), but there is no offline API/message history, voice or calls;
  signing in, sending, communities, friends and media require network. On iOS the OS still suspends
  background web apps, so calls/voice drop when backgrounded or locked; call-ring Web Push
  notifications are supported only for installed standalone PWAs (see below).
- **Hosting requirements:** serve the build over HTTPS; `/sw.js` must be at the site root with
  `Cache-Control: no-cache` (revalidate on update so new builds activate); serve
  `.webmanifest` as `application/manifest+json`; copy `dist/icons/` and `dist/manifest.webmanifest`
  alongside `index.html`, `sw.js` and hashed `assets/`. No SPA catch-all is needed (unknown paths
  can stay 404; the SW offline fallback uses the cached `/index.html`).
- **Verification:** headless Edge against a local `http://localhost:4173` static server confirmed
  manifest parsing, SW registration/scope/controller, cache contents (shell + icons + hashed
  JS/CSS + both fonts, no `/v1/` or cross-origin entries), offline reload/fresh navigation rendering
  the Login shell from cache with fonts, online recovery, iOS hint show/dismiss + 390 px fit +
  standalone/Tauri hidden, and desktop/compact **Install app** menu with synthetic
  `beforeinstallprompt`. Vite dev mode was checked separately (no SW registration/request, no hints).

## Call notifications (Web Push, hosted PWA)

Hosted web/PWA builds can show a Web Push notification when someone calls or sends a 1:1
direct message while Vimto is backgrounded or closed. This covers the frozen `call.ring` and
`dm.message` payloads (no friend-request pushes yet). Tauri builds, Vite dev, and non-secure
origins never register or use Web Push.

- **Backend contract (frozen):** `GET /v1/push/config` → `{ enabled, public_key }`;
  `POST /v1/push/subscriptions` (body = `PushSubscription.toJSON()`: `endpoint` + `keys.p256dh` +
  `keys.auth`, extra fields accepted) → `201`; `DELETE /v1/push/subscriptions` with `{ endpoint }`
  → `204` idempotent. All use `authedRequest` (Bearer/refresh/cookie mode), with the standard
  error envelope, `429` + `Retry-After` and `503 SERVICE_UNAVAILABLE` when push is disabled
  server-side. The frontend has no VAPID private key or push env vars; the backend's push
  configuration controls `enabled` / `public_key` (VAPID public key) and delivery.
- **Install/permission flow (`src/lib/push.ts`):** Web Push is available only when
  `!isTauriRuntime()`, `import.meta.env.PROD`, secure context, `serviceWorker` + `PushManager` +
  `Notification` exist, and (on iPhone/iPad) the app is running standalone from the Home Screen —
  iOS Web Push requires iOS 16.4+ and **Add to Home Screen**. On iOS Safari tabs,
  `isIosNonStandalone()` drives guidance copy instead of an Enable button/action.
  - **Enable** (explicit tap only; no prompt on load): reads push config, requests
    `Notification.requestPermission()` from the click gesture, gets/reuses
    `registration.pushManager.getSubscription()`, subscribes with
    `{ userVisibleOnly: true, applicationServerKey }`, and POSTs `subscription.toJSON()`.
    Permission request starts synchronously inside the gesture when status was already loaded,
    otherwise after the config read. Failures map to quiet copy (permission blocked, 429
    Retry-After countdown, 503/disabled, 400, offline/network).
  - **Disable:** best-effort `DELETE /v1/push/subscriptions` with `{ endpoint }`, then
    `subscription.unsubscribe()` locally; both are attempted, errors surface, and success shows
    “Call notifications turned off.”
  - **Auto-sync after login / cookie restore:** when Web Push is available, permission is already
    `granted`, an existing `pushManager` subscription is present, and server config is enabled,
    the client silently POSTs the existing subscription to re-attach it to the signed-in account
    (covers a shared browser or a previous session); failures are ignored/logged with
    `console.debug`.
  - **Logout / “Sign in with another account”:** before clearing the access token, the client
    best-effort DELETEs the current endpoint from the signed-out account using that token. It
    deliberately does **not** call `subscription.unsubscribe()`, keeping browser permission and
    the PushManager subscription so the next login can silently re-sync without another
    permission prompt. Failed cleanup is ignored (token expiry/logoff still completes).
- **UI (Modern Cordial):**
  - **Profile dialog:** a “Call notifications” section shows status copy and an
    `Enable call notifications` / `Disable call notifications` button for actionable states:
    default/unsubscribed (“Get a notification when someone calls while Vimto is closed or in the
    background.”), subscribed (“On for this device.”), denied (“Notifications are blocked in your
    browser settings.”), disabled (“Call notifications aren't available right now.”), and iOS
    non-standalone (“Add Vimto to your Home Screen first to enable call notifications on
    iPhone.”). Unsupported browsers hide the section entirely.
  - **Desktop community-switcher menu and compact navigation sheet:** quick
    `Enable call notifications` / `Disable call notifications` items appear only when Web Push is
    supported and server-enabled (hidden for unsupported/disabled/needs-install/denied states;
    Profile shows the guidance copy). Actions use the same shared in-memory store; success toasts
    are “Call notifications enabled on this device.” and “Call notifications turned off.”; 429
    shows a retry countdown and disables the action until it ends. No `localStorage` /
    `sessionStorage` is used.
- **Service worker (`public/sw.js` → `dist/sw.js`):** the build-injected precache/fetch logic is
  unchanged; the worker adds:
  - `push`: parses `event.data.json()` safely; ignores malformed/other payloads (only `call.ring`
    and `dm.message` are handled). When any window client is visible (`clients.matchAll({ type:
    'window', includeUncontrolled: true })`), it does nothing (the foreground app already rings /
    updates via WebSocket). Otherwise:
    - `call.ring` → `registration.showNotification(caller_name || 'Vimto', { body: 'Incoming
      video call — tap to answer' | 'Incoming voice call — tap to answer', tag: 'call-<call_id>',
      renotify: true, requireInteraction: true, data: { url: payload.url || '/?call=<call_id>' },
      icon/badge: '/icons/icon-192.png' })`.
    - `dm.message` → `registration.showNotification(sender_name || 'Vimto', { body: 'New message
      — tap to open', tag: 'dm-<conversation_id>', renotify: true, data: { url: payload.url ||
      '/?dm=<conversation_id>' }, icon/badge: '/icons/icon-192.png' })` (no `requireInteraction`,
      no message content in the payload). Payload: `{ type: 'dm.message', conversation_id,
      message_id, sender_id, sender_name, url: '/?dm=<conversation_id>' }` (server TTL 3600 s).
    No `actions`/`vibrate` (iOS-safe).
  - `notificationclick`: closes the notification, resolves a same-origin target URL from
    `notification.data.url`, focuses an existing window client and navigates it to the target
    (falling back to `clients.openWindow(target)` when no window client exists). Works for both
    `/?call=...` and `/?dm=<conversation_id>` targets.
- **Notification click → in-app ring (`CallsProvider`):** after authentication is ready (hosted
  cookie restore included), the provider parses `/?call=<uuid>&from=<uuid>&video=0|1`. Valid
  UUIDs clear the query immediately via `history.replaceState` (so reloads do not re-ring), fetch
  caller info from `GET /v1/users/{from}` (fallback name “Someone”, no avatar), and seed the
  existing incoming-call state without needing a WS `call.ring`. The normal incoming alertdialog
  handles Accept (`POST /v1/calls/{id}/accept` → media token → LiveKit connect) and Decline
  (`POST /v1/calls/{id}/decline`); no microphone/camera is requested before Accept. Duplicate
  late WS `call.ring` for the same call id is ignored; local busy state ignores the seed; server
  `call.ended`/timeout dismissal still works; a seeded-only call auto-dismisses after ~35 s with
  toast “Missed call.”, and 404/409 on Accept/Decline dismisses with “This call has ended.”.
  Tapping a notification opens the app and shows the incoming ring — the callee still has to
  tap **Accept** to connect; the backend ring timeout (30 s) and the 35 s fallback bound the ring.
- **Limits:** Web Push needs OS/browser push service reachability (Apple/Google/Mozilla
  endpoints; real delivery cannot be verified headlessly), iOS requires installed standalone PWA
  + iOS 16.4+, and background calls still depend on the in-app ring/Accept flow. `call.ring` and
  `dm.message` are the only push events handled; friend-request pushes are not implemented yet.
  DM pushes deliberately carry no message content and fall back to the OS notification sound.
- **DM notification click → chat (`Workspace`):** opening `/?dm=<conversation_id>` after
  authentication and the DM list load validates the UUID, clears the query with
  `history.replaceState({}, '', pathname)`, selects that conversation (or shows the info toast
  “Conversation not found.”). A compact push click lands directly in the chat with Back to
  messages. A valid call push seed takes priority if both are present (see Direct messages).
- **Verification status:** service-worker `push`/`notificationclick` handlers were verified in a
  Node `vm` sandbox with mocked `self`/`clients`/`registration.showNotification` **17/17**
  (existing `call.ring` voice/video/fallback/visible-suppression/malformed/external-URL cases
  remain, plus `dm.message` title/body/tag/url/icon/badge, no `requireInteraction`, visible-client
  suppression, missing conversation id ignored, unknown types ignored, and `notificationclick`
  same-origin `/...?dm=...` focus+navigate/openWindow/fallback paths). Earlier call-notification
  UI flows were also verified in headless Edge with mocked `/v1/push/*`, `Notification`,
  `PushManager` subscription and `WebSocket` (enable/disable payloads+toasts, 429 countdown, 503,
  denied, server-disabled, iOS guidance, logout DELETE without unsubscribe, login auto-sync, call
  URL seed with caller lookup, call query clearing, duplicate WS ring, stale accept/decline toasts,
  WS `call.ended` and ~35 s fallback). Real-time foreground DM flows and message delivery are
  verified against mocked `/v1/*`, `WebSocket` and `AudioContext` in headless Edge (see Direct
  messages → Verification status); real hosted push delivery (backend → Apple/Google push service
  → installed device) still needs the backend DM push payload deployed and a real device check.

## Microphone & speaker selection (voice channels & calls)

Hosted web and Tauri builds share in-memory audio-device preferences for voice channels and 1:1
calls. The frontend uses the installed `livekit-client` 2.26.3 APIs; no backend or API changes.

- **Where to choose:** **Profile → Voice & video devices** has labelled native **Microphone** and
  **Speaker** selects, each starting with `System default` (value `''` → no preference). During an
  active (voice or video) or reconnecting 1:1 call, the call controls add an **Audio devices**
  button that opens a non-modal popover with the same shared fields. The trigger exposes
  `aria-expanded`/`aria-controls`; opening focuses the first select; Escape closes the popover
  without declining/ending/mutating the call and returns focus to the trigger; outside pointer
  down or the close button also dismisses it. The control is omitted when audio selection is
  unsupported or no devices are available. The popover is centered above the call bar and fits a
  390 px viewport with no horizontal overflow.
- **Session-only preferences:** selected `micDeviceId` / `speakerDeviceId` live in a module-level
  in-memory store (null = system default). They survive voice/call joins, leaves, channel ↔ call
  transitions and Profile dialog close/reopen, and reset to `System default` on reload. Nothing is
  written to `localStorage`, `sessionStorage` or cookies.
- **Device lists (`src/lib/audioDevices.ts`, `useAudioDevices`):** `enumerateDevices()` provides
  `audioinput` / `audiooutput` lists. Synthetic browser entries with deviceId `default` /
  `communications` are filtered out of the selects (the first `System default` option represents
  them), and `videoinput` is ignored. Empty labels fall back to `Microphone N` / `Speaker N`.
  A `labelsAvailable` flag tracks whether any audio label is exposed; the hook refreshes on mount
  and on `devicechange`. If a preferred device disappears, that preference clears to system
  default without disturbing an active room; empty lists show “No microphone found.” /
  “No speaker found.”.
- **Permission for names:** browsers hide device names until microphone permission is granted.
  When labels are empty the section shows “Allow microphone access to see device names.” and a
  quiet **Allow microphone access** button. That explicit action only calls
  `getUserMedia({ audio: true })`, immediately stops every returned track in `finally`, then
  re-enumerates so real labels appear; it never keeps or plays the stream and never prompts on
  dialog open. Denied/unavailable errors map to inline `role="alert"` copy (for example
  “Microphone access is blocked in your browser settings.”).
- **Support gating:** microphone selection requires `navigator.mediaDevices.enumerateDevices` +
  `getUserMedia`; speaker selection requires LiveKit's exported `supportsAudioOutputSelection()`
  (`setSinkId` support, false on Safari/WebKit including iOS). Where output selection is
  unsupported the Speaker select is hidden and helper copy explains that the system controls the
  speaker (iOS mentions Control Center audio routes). Camera device selection is out of scope.
- **Room options (`buildAudioRoomOptions`):** `useVoice` and `CallsProvider` construct
  `new Room(buildAudioRoomOptions())`. A selected microphone is passed as
  `audioCaptureDefaults: { deviceId }` only while still present in the latest list; a selected
  speaker is passed as `audioOutput: { deviceId }` only when supported and still present; when
  `System default` is selected both are omitted so browser defaults apply. LiveKit's
  `LocalParticipant.createTracks()` merges `audioCaptureDefaults` into
  `setMicrophoneEnabled(true)`, so the selected mic is captured on Join/Accept and future joins.
- **Live switching (`registerActiveAudioRoom`):** each active voice/call room registers on
  creation and unregisters on every teardown, error, disconnect, forced leave and unmount path.
  Selecting a device while a room is registered calls
  `room.switchActiveDevice('audioinput' | 'audiooutput', target)` for the active room(s). LiveKit
  updates `audioCaptureDefaults` + the live mic track's `setDeviceId` for input, and calls
  `setSinkId` on attached remote audio elements (plus future remote tracks/participants) for
  output — Vimto's `track.attach()` hidden audio elements are routed accordingly. `System default`
  resolves to the enumerated synthetic `default` entry if present, else a device labelled
  `Default…`, else the first selectable device of that kind, else `'default'`. A rejected/false
  switch keeps the previous preference, leaves the room connected and shows “Couldn't switch your
  microphone/speaker. Try again.”; unregistered rooms are never touched.
- **Verification:** `pnpm typecheck` and `pnpm build` pass; unit harness (rolldown bundle with
  MediaDevices/livekit stubs) **20/20** (filtering, fallback labels, prefs/options, registered-room
  switch calls, system-default resolution, failures, unregister, devicechange removal,
  getUserMedia stop/re-enumerate, denied, unsupported output/mic, zero devices); headless Edge
  Profile flow **14/14** (full labels, selection persistence across dialog close, reload reset,
  labels helper + permission, denied copy, devicechange drop, no-device copies, iOS Safari speaker
  hidden + route copy); isolated call-popover render harness **9/9** (focus first select, Escape
  close/focus return/no bubble, change without closing, outside click, 390 px fit, no-device
  hiding). Integrated active-LiveKit in-call popover rendering and real hardware routing remain
  for a real-device check.

## Sounds — Cordial Tones

In-app sounds are synthesized live with the Web Audio API (**no audio files, no new dependencies,
no web storage**). The engine lives in `src/lib/sounds.ts`; settings are module-level in memory and
reset to defaults on every reload. Tauri builds, hosted web, and dev share the same engine.

- **Motif (“Cordial Tones” Option A):** a warm marimba/glass pluck built from layered sine
  fundamental (0.65) + soft triangle octave (0.12) + quiet sine 4th partial (0.05, faster decay),
  ~3.3 kHz lowpass (Q 0.4), 8 ms attack → exponential decay (~0.25–0.44 s), subtle alternating
  ±0.12 stereo pan. Master level is `volume × 0.55` (default volume `0.6` → 0.33), ramped smoothly
  on volume/enable changes. The signature **Vi-m-to** motif is E5 → G5 → B5.
- **Events & categories:**
  - `messages` (default **on**): `message.received` (G5 → C6, 0 / 0.09 s), `message.mention`
    (E5 → G5 → B5, 0 / 0.08 / 0.16 s, slightly louder), `friend.request` (G5 → B5, 0.11 s gap),
    `friend.accepted` (E5 → G5 → B5, 0 / 0.13 / 0.26 s). `message.received` and
    `message.mention` share a 1200 ms coalesce budget; friend events 300 ms.
  - `calls` (default **on**): `call.connected` (C5 → E5 → G5, 0 / 0.07 / 0.14 s), `call.ended`
    (B5 → G5, 0 / 0.14 s), `call.missed` (soft low E4 → G4 → E4, 0 / 0.13 / 0.26 s).
  - `voice` (default **on**): `voice.join` (G5 → B5), `voice.leave` (B5 → G5), participant
    join/leave (soft single C6 / G5 at 0.4× gain) share an 800 ms coalesce budget.
  - `ui` (default **off**): `ui.toggle` (very short quiet C6 tick, 40 ms coalesce) for successful
    mute/deafen/camera toggles. No sound plays on failed toggles.
- **Looping call tones:** incoming calls loop the E5 → G5 → B5 phrase (0 / 0.14 / 0.28 s) every
  **2.0 s** at 0.55× loop gain; outgoing calls loop a distinct low E4 → B4 pulse every **2.6 s**
  with a 1200 Hz lowpass at 0.3× gain. A lookahead scheduler ticks every 250 ms (0.55 s lookahead)
  using AudioContext time; starting a tone stops any previous tone; stopping clears the interval,
  ramps the loop bus to 0 over ~70 ms and stops its oscillators. `startCallTone` no-ops while
  locked or disabled.
- **Profile → Sounds (`features/shell/SoundSettingsSection.tsx`):** heading + session/OS
  notification helper copy, native **Sounds** switch (role=switch), **Sound volume** range 0–100%
  (step 5, live percentage), **Categories** fieldset with labelled native checkboxes
  (`Messages & friends`, `Calls`, `Voice room`, `Interface clicks` with “Mute, deafen and camera
  toggles” helper; dependent controls are natively disabled and dimmed while master is off), and
  **Test sound** (secondary button → `previewSound('message.mention')`; always enabled and bypasses
  master/category/call suppression, respecting volume). Defaults: sounds on, volume 60%, messages/
  calls/voice on, interface off.
- **Unlock / lifecycle:** `installSoundUnlock()` is called once in `Workspace` (authenticated
  shell) and registers passive `pointerdown`/`keydown`/`touchstart` listeners that lazily create a
  single `AudioContext` and resume it on the first user gesture (never at module import; listeners
  remove themselves once unlocked; missing/failing AudioContext stays a silent no-op).
  Workspace unmount calls `setCallActive(false)` and `stopAllSounds()` (logout/session end).
- **Suppression rules:** `CallsProvider` drives `setCallActive(true)` for call phases
  `incoming | outgoing | connecting | active | reconnecting | error`, and `false` on
  `idle | ended`/unmount. While true, `playSound` suppresses messages/voice/ui categories; calls
  events and `previewSound` still play; a running call tone keeps ringing. Web Push notifications
  for a closed app use the OS notification sound, not Cordial Tones.
- **Trigger wiring:**
  - **Messages (`Workspace`):** global realtime `message.created` only (never history, `ready`
    snapshots, REST backfill/reconnect replays, tombstone/delete events or own messages). Content
    matching `(^|[^a-z0-9_])@<own username>(?![a-z0-9_])` case-insensitively → `message.mention`,
    otherwise `message.received`.
  - **Friends (`useFriends`):** recipient-only `friend.request.created` (deduped per request id,
    5 s) → `friend.request`; `friendship.created` where `requested_by === current user` (another
    user accepted our outgoing request; deduped per friendship id) → `friend.accepted`; accepting
    an incoming request yourself does not double-play via WS.
  - **Calls (`CallsProvider`):** `incoming` starts/stops the incoming ringtone loop; `outgoing`
    starts/stops the outgoing ringback loop (stops when accepted/cancelled/declined/timeout/ended
    or unmounted). First transition to `active` per call id plays `call.connected` once (no replay
    on reconnect/retry). End sounds are guarded once per call id: incoming timeout/cancel and
    outgoing timeout or seeded 35 s fallback → `call.missed`; local decline/cancel/end, remote
    declined, normal ended/disconnected/connection-lost → `call.ended`. Closing an ended dialog
    does not replay a sound. Successful mute/camera toggles play `ui.toggle`.
  - **Voice (`useVoice`):** successful join to `connected` → `voice.join`; explicit non-silent
    user Leave from connected/reconnecting → `voice.leave` (silent leaves/forced teardown, errors,
    unmount/logout and community/channel removal do not play); LiveKit `ParticipantConnected`/
    `ParticipantDisconnected` for remote participants while connected and still current →
    `voice.participant.join`/`leave` (never initial resync/stale rooms). Successful voice
    mute/deafen toggles play `ui.toggle`.
- **Verification status:** engine unit harness (rolldown bundle + mocked AudioContext/timers):
  **53/53** (settings clamp/immutability/subscribers, every event pitch/timing/layer/envelope/
  filter/pan, coalescing budgets, preview and call-active suppression, locked/unsupported no-ops,
  incoming/outgoing loop scheduling/periods/replacement/ramp/stop/auto-stop/stopAllSounds,
  malformed inputs). Headless Edge UI + integration harness (mocked API/WebSocket/AudioContext):
  **28/28** (Profile Sounds defaults/controls/helpers, preview unlock/motif/volume ramp, master
  off disables/dims deps + preview still works, slider 80% → master ramp 0.44, category toggles,
  reload reset, first-gesture unlock idempotence, WS message received/mention/own/boundary, friend
  request/accepted/no double own accept, incoming ring start/repeat/active message suppression/
  Decline ramp+timer clear/call.ended, incoming timeout → call.missed, outgoing ringback + Cancel
  → call.ended + outgoing timeout → call.missed, timers cleared). LiveKit/LiveKit-room voice
  participant and `active` call-connected integration were not exercised headlessly; call.connected
  mapping and `voice.participant.*` wiring are verified by unit tests/source path only. Audio
  quality/naturalness needs real speakers/headphones.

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
- **Navigation model:** state-based, no router. Desktop (≥1024 px) uses a single **256 px sidebar**
  combining the community switcher, the community's plain channel list or the Friends filters
  (People / Online / Requests / Blocked), the On Air card, and the user footer with the Meet V
  lockup, status and connection state. There is no server rail and no permanent member column.
  Content is centered: chat uses a `max-w-3xl` (768 px) column with a 720 px padded composer card,
  and Friends uses a `max-w-4xl` (896 px) panel. The channel header shows the plain channel name
  (`general`, `lounge`) at title-lg. Compact (<1024 px / Android) is a single-pane stack —
  Communities list → Channel list → Channel content — behind a slim top bar with Back and an
  account menu; creating/joining a community opens its first text channel.
- **Flows and permissions:** create/join community dialogs, community settings (General profile
  PATCH-only-changed with explicit `null` clears, Invites code field with Copy/Rotate, Members
  search + role actions, Channels create/edit/delete), typed Destructive confirms, and
  accessible dialogs/sheets/dropdowns (focus trap, Escape, `aria-modal`, focus return, scroll lock,
  inert background, live-region toasts). Owner/admin-only management entry points are hidden from
  members; server 403/404/409 messages are surfaced calmly and inline.
- **Channel surfaces:** text channels render the message ledger; voice channels render the voice
  pane (roster, Join / Switch here, connected controls — see below). Empty states use the Meet V
  mark and quiet Instrument Sans headings with Create/Join actions; loading uses flat skeletons;
  offline / server errors offer Retry.
- **Kept from Phase 1:** the Profile editor (now in a dialog, same PATCH-only-changed and
  `null`-clear semantics), direct Sign out (no confirmation), the session persistence note
  (memory-only band in dev, or the HttpOnly-cookie note in hosted web mode) and the server health
  line in the Profile dialog (plus compact footer).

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
  Rows follow Modern Cordial: 32 px avatar, title-md author + role badge, hover-revealed mono
  timestamp, `(edited)`, plain-text pre-wrap bodies that wrap anywhere, date dividers, struck
  tombstones with no content/actions, and a "New messages" jump pill when a live message arrives
  while scrolled up (>80 px from bottom).
  Live `message.created/updated/deleted` events are deduped/upserted by id; unknown edits trigger
  a latest-page refresh; every reconnect `ready` refreshes the open channel's latest page.
- **Composer (`MessageComposer`):** rounded 12 px surface-low card with the `Write a message…`
  textarea, carmine Send button when a draft exists, auto-growing
  textarea (6 lines desktop / 4 mobile), 4,000 Unicode-code-point limit with 90% counter and paste
  trimming, Enter sends on fine pointers (Shift+Enter newline, IME-safe) and the Send button works
  everywhere; drafts persist per channel in memory while switching and clear after a successful
  send. Failures keep the draft with an inline alert; 429 uses `Retry-After` for a disabled-send
  countdown; 404 refreshes channels. Offline/reconnecting makes the composer read-only with the
  helper copy and shows the flat `ConnectionBanner` (offline copy + Retry, or "Reconnecting…").
  Drafts are memory-only and discarded on sign-out.
- **Edit/delete & permissions:** the restrained row menu (hover/focus or visible on touch, always
  keyboard reachable) offers Edit message and Delete message for the author or community
  owner/admin (tombstones have no actions). Editing is inline (Enter save on fine pointers, Escape
  cancel, 409 tombstoned/404 converts to tombstone and refetches). Delete uses the existing
  tonal-carmine confirm dialog. The server remains authoritative.
- **Typing and read/unread:** typing.start is sent at most once per ~2.8s while the draft is
  non-empty (leading + trailing throttle); `typing.started` displays "Alex is
  typing…" / "Alex and Sam are typing…" / "Several people are typing…" for other users only and
  expires ~5s after the last signal. Read markers come from `ready.read_state` and
  `POST /v1/channels/{id}/read`, debounced ~450ms while viewing at the bottom/visible and flushed
  on channel switch; unread is derived from the latest known message id (seeded cheaply with
  `limit=1` per text channel and updated live) > `last_read_message_id`. Unread channel rows show
  a carmine dot plus `, unread` in the accessible name.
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
- **Navigation (`view: "community" | "friends"` with controlled `FriendsTab` in `Workspace.tsx`):**
  desktop shows Friends filters (People / Online / Requests / Blocked) in the single sidebar;
  the community's channel list is one switcher action away and clicking a channel returns to
  the community view. With no communities, Friends still renders in the content area next to the
  sidebar. Compact adds a top **Friends** entry on the Communities root that pushes a single-pane
  Friends screen with a Back to communities bar. Creating/joining a community from Friends returns
  to the channel view. Phase 1–4 flows remain unchanged.
- **Friends view (`src/features/friends/FriendsView.tsx`, `AddFriendSearch.tsx`):** centered
  Friends panel with a title-lg header and segmented filters/rows from the sidebar selection.
  **People tab:** Add Friend card (labelled `@username` field, helper, Enter/Add Friend button,
  prompt / skeleton / no-results / error+Retry states) plus the accepted friends list; each row
  shows 36 px avatar, name, `@username`, live presence (Online/Offline/Unknown dot + text from
  the shared realtime online set, greyed/dashed Unknown while disconnected), **Voice** / **Video**
  actions, and a keyboard-reachable more menu (hover/focus on fine pointers, visible 44 px on
  touch) with **Remove friend** and **Block** confirm dialogs. Each accepted row also has a
  **Message** action (`aria-label="Message @username"`) that calls `POST /v1/dms { user_id }`
  and opens that 1:1 conversation; Call/Video remain intact. Empty states are plain copy.
  **Online tab:** only friends who are online or in voice, with the same 36 px row, green status
  dot and Voice/Video actions. **Requests tab:** incoming rows (avatar, name, `@username`, mono
  created date, "Wants to be friends", presence, **Accept** / **Decline**, Block menu) with
  per-row busy states and stale/blocked error mapping; outgoing rows (to user, mono date,
  "Waiting for @username to accept.", Pending) with no fake cancel action; separate empty notes.
  **Blocked tab:** blocked rows with an **Unblock** button (no confirm; toast
  `Unblocked @username`), empty copy "You haven't blocked anyone.", and a graceful Retry error
  state when `GET /v1/blocks` is unavailable (e.g. 404 on an older server) or fails.
- **Realtime & state (`useFriends.ts`):** lists are loaded at the workspace level so the pending
  incoming badge updates even outside the Friends view. `friend.request.created` refetches requests
  idempotently and toasts once per request (`X sent you a friend request.`);
  `friendship.created`/`friendship.removed` silently refetch friends/requests/blocks (local
  actions already give feedback → no duplicate toasts); every realtime `ready` (reconnect)
  refetches all three lists because they are not in the ready snapshot. Local actions update
  optimistically and then silently reconcile: Accept (`You and @x are now friends.`), Decline
  (`Request declined.`), Remove (`Removed @x.`), Block (`Blocked @x.`, removes friendship/requests
  and hides both from search; unblocking does not restore friendship), Unblock (`Unblocked @x.`).
- **Limitations by design:** no cancel/withdraw outgoing friend request (no endpoint); no
  friendship restore on unblock; and no Friends presence cache across reconnect — Unknown shows
  while the realtime connection is down. Direct messages are 1:1 and friends-only (see below);
  starting a conversation requires an accepted friendship (`POST /v1/dms` 403 otherwise).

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

## Direct messages (1:1, friends-only)

Private 1:1 chat with accepted friends across hosted web, compact mobile-width layouts and Tauri
desktop. All DM state is in memory (no `localStorage`/`sessionStorage`, no new dependencies,
Modern Cordial tokens only). The backend contract is frozen and implemented concurrently; the
frontend was built against it and verified with mocked `/v1/*`, `WebSocket` and `AudioContext`.

- **API client (`src/lib/dms-api.ts`):** typed `DirectConversation`, `DirectMessage`, `DirectRead`
  DTOs with strict runtime parsers (`parseDirectConversation`, `parseDirectMessage`,
  `parseDirectRead`, UUID helper for URL seeds) and `authedRequest` functions:
  - `GET /v1/dms` → `{ conversations }` (recent-activity order, empty conversations included,
    `unread_count` from server).
  - `POST /v1/dms { user_id }` → `201` new / `200` existing `{ conversation }`.
  - `GET /v1/dms/{conversation_id}/messages?before=<uuid>&limit=50` → newest-first
    `{ messages, next_before }` (tombstones included, exclusive `before` cursor).
  - `POST /v1/dms/{conversation_id}/messages { content }` → `201 { message }`.
  - `PATCH /v1/dms/messages/{message_id} { content }` → `200 { message }` (author only).
  - `DELETE /v1/dms/messages/{message_id}` → `200 { message }` tombstone (author only, idempotent).
  - `POST /v1/dms/{conversation_id}/read { last_read_message_id }` → `200 { read }`
    (forward-only on the server).
  - Error mapping (`describeDmStartError`, `describeDmSendError`, `describeDmListFailure`,
    `describeDmHistoryFailure`, `describeDmEditError`, `describeDmDeleteError`): start 400
    “Cannot message yourself.” / 404 “User not found.” / 403 “You can only message friends.” /
    429 countdown; send 403 “You can only message friends.” / 404 “This conversation is no longer
    available.” (plus list refresh) / 429 “You're sending messages too quickly. Try again in Ns.”
    with `Retry-After` countdown / 400 server copy; offline copy (“You're offline. Reconnect to
    send messages.”); edit 403 server copy, 409 “This message has been deleted.” and 404 “This
    message is no longer available.”; delete 404/409 stale copy. `4,000` Unicode code points max.
- **Realtime (`src/lib/realtime.ts`, `src/features/realtime/RealtimeProvider.tsx`):** parser/types
  add `dm.message.created` / `dm.message.updated` (`{ message }`), `dm.message.deleted`
  (`{ id, conversation_id, deleted_at }`) and `dm.typing.started`
  (`{ conversation_id, user_id }`); unknown/malformed frames are still ignored without closing
  the socket. `RealtimeClient.sendDmTyping(conversationId)` sends
  `{ v: 1, type: "dm.typing.start", payload: { conversation_id } }` only while ready/connected;
  `RealtimeProvider` exposes `sendDmTyping`. Every realtime `ready` (initial/reconnect) silently
  refetches `GET /v1/dms` and the selected conversation's latest history page; `useDms` merges
  pages by message id (no duplicates/reordering, tombstones never resurrected, loaded older pages
  kept, up to a few catch-up pages when a full page is all new).
- **State (`src/features/dms/useDms.ts`):** workspace-level hook so unread totals and tones stay
  live outside the DM view. Holds conversations, selection, active history (newest page 50 +
  `Load older` pagination via `next_before`), messages/send/cooldown state, typing TTL, and
  dedupe/read bookkeeping. Own REST send appends the returned message and records its id so the
  later own WS `dm.message.created` echo is ignored by id; live peer events update the active
  stream and the list preview/unread count; events for an unknown conversation trigger a silent
  list refetch. Edit/delete events upsert/tombstone matching rows and list previews.
- **Entry points & layout (desktop + compact):**
  - Desktop sidebar has a primary **Messages** row (icon + visible “Messages”) with the total
    unread badge (capped at `99+` visually); its accessible name is `Direct messages, N unread`
    (or `Direct messages` when zero) and it gets `aria-current="page"` in the DM view.
  - Compact top-bar navigation sheet starts with **Messages, N unread**, and the compact
    Communities root includes a Messages card with the same accessible label and badge.
  - Accepted friend rows have **Message** (`aria-label="Message @username"`) beside Voice/Video
    on desktop and compact; it POSTs `/v1/dms { user_id }` (201 new/200 existing), selects the
    conversation and switches to the DM view. Start failures toast mapped copy and stay put.
  - Desktop (`features/dms/DmWorkspace.tsx`): 280 px conversation list (`<nav aria-label="Direct
    messages">`, buttons with `aria-current`) + chat pane. With no selection the chat pane shows
    “Your messages” with a Message a friend action. Compact (`390 px` verified): single-pane list
    → chat, visible Back to communities / Back to messages buttons, 44 px touch targets for Back,
    rows, Send, Load older and message action menus, safe-area bottom padding on list/composer,
    no horizontal overflow.
- **Conversation list (`DmConversationList.tsx`):** peer avatar, display name, `@username`,
  last-message preview (`You: …` for own; “This message was deleted.” for tombstones; “No
  messages yet” for empty), mono time (same-day time, else short date), unread pill and active
  highlight. Exact empty copy “No direct messages yet.” / “Message a friend to start chatting.”
  with a Message a friend action; 5-row loading skeleton; error state with Try again.
- **Chat (`DmChat.tsx`, `DmMessageRow.tsx`):** peer avatar/name/`@username` header; same
  editorial row styling as channels (32 px avatar, date dividers, 7-minute same-author grouping,
  hover/focus mono timestamp, pre-wrap bodies). Own messages are visually accented and labelled
  “You” with `message-row--own`; peers show their display name. Empty conversation shows “Say hi
  to {display_name}.” (body names `@username`). Skeleton while history loads; history errors with
  Retry; “Load older messages” button (and scroll-to-top) pages with `next_before` while
  preserving scroll anchor; “Beginning of conversation” marker at the end; newest at bottom with
  auto-scroll / New messages pill behavior. Own rows have a keyboard-reachable actions menu:
  **Edit message** (inline textarea, Enter save on fine pointers, Escape cancel, `(edited)`
  marker) and **Delete message** (ConfirmDialog “Delete message?” / “This can't be undone.”),
  rendering “This message was deleted.” tombstones. Stale edit/delete 404/409 marks the row a
  tombstone, refetches the latest page and shows a toast.
- **Composer:** reuses `MessageComposer` (extended with optional DM placeholder/label props) —
  auto-growing textarea, placeholder `Message {display_name}…`, accessible label `Message
  {display_name}`, Enter sends / Shift+Enter newline on fine pointers, Send button everywhere,
  4,000-char limit/counter. Send failures keep the draft and show inline alerts: 403, 404 (also
  refreshes the list; unavailable conversation pane if it vanished), 429 with live `Retry-After`
  countdown and disabled Send until it expires, offline/reconnecting read-only helper copy.
- **Unread / read markers:** opening a conversation optimistically clears its pill and, once the
  newest page is ready while the tab is visible + focused, posts `POST /read` with the newest
  message id (debounced ~160 ms). Live peer messages while that conversation is active and the
  tab is visible + focused schedule the same debounced read marker and never increment unread.
  While blurred or hidden they append to the open stream, increment the conversation/total
  badge, do not post read, and play the message tone; `focus` / `visibilitychange` visible marks
  the latest message read and clears unread. Switching away retains server totals on refetch;
  the sidebar/nav/root badges update live; optimistic forward-only `last_read_message_id` updates
  follow successful read responses.
- **Typing:** while the draft is non-empty, `dm.typing.start` is sent at most once per 3 seconds
  (throttle resets on conversation switch/send). Peer `dm.typing.started` (own id, other
  conversation, malformed and non-peer ids ignored) shows the existing quiet dots line
  “{display_name} is typing…” for ~4 seconds after the last signal; cleared on peer message,
  conversation switch and realtime `ready`.
- **Cordial Tones:** live WS `dm.message.created` from the peer (author != self, non-tombstone)
  plays `playSound('message.received')` unless the user is actively viewing that conversation
  with the document visible and focused; own messages/echoes never sound; reconnect/history/list
  backfills never sound; duplicate created events are deduped. Call-active suppression, category
  toggles and volume remain owned by `sounds.ts` (unchanged).
- **URL seed `/?dm=<conversation_id>`:** handled in `Workspace` once authenticated and
  `dm.listStatus === 'ready'`. A valid UUID clears the query with
  `history.replaceState({}, '', pathname)` immediately; if the conversation is in the loaded list
  it is selected and the DM view opens (compact lands directly in chat with Back to messages);
  otherwise an info toast says “Conversation not found.” and the normal view stays. Invalid UUIDs
  are ignored. A valid `/?call=<uuid>&from=<uuid>` push seed takes priority (CallsProvider clears
  it first and shows the call overlay); clicking a DM Web Push notification reloads/reopens the
  app at `/?dm=…` and follows the same seed path.
- **Web Push (`public/sw.js`):** `dm.message` pushes are handled beside `call.ring` as described
  in **Call notifications** above: suppressed while any app window is visible; otherwise title
  `sender_name || 'Vimto'`, body “New message — tap to open”, tag `dm-<conversation_id>`,
  `renotify: true`, no `requireInteraction`, `data.url = payload.url || '/?dm=<conversation_id>'`,
  icon/badge `/icons/icon-192.png`. Payload has no message content; OS notification sound applies
  when the app is closed.
- **Limits & known gaps:** 1:1 only (no group DMs in the frozen contract); friends-only (starting
  or sending returns 403 otherwise); 60 messages/min send limit (429 + `Retry-After` countdown);
  conversation history stays readable after unfriend/block while sending is refused by the
  server; push payloads contain no content; no notification grouping beyond the per-conversation
  `tag`; real push delivery (backend → push service → device) and real backend integration were
  not live when this frontend landed (backend teammate implementing concurrently); Cordial Tones
  only play while Vimto is open (closed app uses the OS notification sound).
- **Verification status:** `pnpm --dir apps/desktop typecheck` pass; `pnpm --dir apps/desktop
  build` pass (default env); `node --check dist/sw.js` pass with both `call.ring` and `dm.message`
  handlers. SW Node `vm` sandbox **17/17** (6 call.ring regression + 7 dm.message + 4
  notificationclick cases). Headless Edge/CDP harness against the built bundle with mocked
  `/v1/*` (including auth login), WebSocket, and AudioContext: **111/111 checks** covering
  sidebar/nav badges, list/empty/loading/error/skeletons, open+read, limit=50 + Load older
  pagination, send + own echo dedupe, typing throttle/indicator/TTL/own+malformed ignore, active
  visible read vs blurred/hidden tone+unread+refocus marks read, edit `(edited)`, delete
  tombstone, stale 409 edit toast+refresh, 403/404 send copy and draft preservation, 429 countdown
  with disabled Send, offline copy, WS reconnect refetch/dedupe/no-backfill-tone, unknown
  conversation refetch, URL seeds valid/missing/invalid, friend Message action + start 403,
  compact 390 px list→chat Back/touch targets/no overflow, compact friend action + compact seed,
  zero storage, zero console errors/uncaught exceptions. Real backend DM endpoints/WS/push
  delivery and actual audible sound output still need a live staging/device check.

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
  a voice channel, or rendering the pane. Only activating **Join {channel}**, **Switch here**, or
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
  - **Speaking:** `RoomEvent.ActiveSpeakersChanged` feeds the "Speaking" labels and
    success-green status treatment on tiles/voice strip rows; muted/deafened flags use the error
    text grade in the dark stage. Reduced-motion users get the same static labels with no
    animation.
- **Roster & user mapping (`src/features/voice/roster.ts`):** while connected/joining a channel,
  LiveKit `room.localParticipant` + `room.remoteParticipants` are authoritative for live state
  (speaking, muted); server `ready.voice_states` / `voice.state.updated` participants are merged by
  identity to supply names/joined_at and to render channels the user is not joined to. Identity →
  `PublicUser` uses the signed-in user, the friends list, and best-effort `GET /v1/users/{id}`
  lookups cached in memory; otherwise falls back to the LiveKit/server name or a short id
  monogram. Ordering is stable (`joined_at` ASC, then identity ASC).
- **Voice UI (`src/features/voice/VoiceChannelView.tsx`, `VoiceControls.tsx`, `VoiceBar.tsx`):**
  - **Voice channel pane** (replaces the Phase 2 placeholder in `ChannelContent`): plain channel
    title, connected count/topic line, and participant tiles (64 px avatar, display name,
    `@username`, "You" badge, speaking label, Muted/Deafened status); empty state "No one's here
    yet" with mic-stays-off copy; action panel with **Join {channel}** + explicit "Joining turns on
    your microphone" line when disconnected, **Switch here** (with "You're connected to ~X.") when
    connected elsewhere, **Joining…** while connecting, connected panel with visible
    muted/deafened flags, or the error alert with Try again/Dismiss.
  - **Desktop On Air card:** docked in the sidebar above the user footer (does not cover the
    composer; stays visible while browsing text channels or Friends). It names the active room
    (connected room, or the first active other room from server voice state when idle), shows
    participant count and 24 px avatar stack, and offers **Join** when observing another room or
    **Mute** / **Deafen** / **Leave** when connected.
  - **Compact voice strip:** a static, surface-low voice strip sits in the chat column directly
    above the composer (and in the voice pane) with channel name, community context, connection
    status and Mute/Deafen/Leave controls; it does not overlay the composer.
  - **Channel rows:** voice rows show a quiet mono participant count from voice state (merged
    with the live room while joined), a green status dot when someone is speaking, and an
    accessible name such as "lounge, voice channel, 2 people connected". Compact channel list
    uses the same counts.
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
    ringing/connecting/active/reconnecting (or starting), the voice pane’s **Join {channel}** /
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
    self-view (“Camera off”) in sync; `ActiveSpeakersChanged` drives the voice-stage status
    labels and the avatar speaking ring (static under reduced motion).
  - **Failures & permissions:** LiveKit connect failure cleans up, best-effort `POST end`, and
    shows a `Close` error overlay so neither side is stranded. Microphone denied/unavailable
    tears down the half-connected room and keeps an error overlay with **Try again** (reconnect
    with the stored media token) and **End Call**; if the peer already hung up, the blocked-mic
    error stays visible until the user resolves it. Camera denied/unavailable on a video call
    continues **audio only**: inline notice “Camera unavailable — audio only.”, Camera toggle
    disabled/off, self-view placeholder; the peer sees the camera-off avatar. Mid-call camera
    re-enable denial shows a toast and reverts the toggle. `Reconnecting`/`ConnectionStateChanged`
    drives the reconnecting overlay with media toggles disabled (End Call stays active); restored
    within 10 s resumes, otherwise the call ends with “Call ended — connection lost.” and a toast.
    Local **End Call** persists `POST /end` best-effort (404 still cleans up locally); the other
    side receives `call.ended` (or sees the LiveKit participant leave) → cleanup + toast (“Call
    ended.”, “Call declined.”, “Missed call from {name}.”, “No answer.”).
- **Call overlay (`src/features/calls/CallOverlay.tsx`, `src/styles/calls.css`):** portaled to
  `document.body` at `--z-call-overlay`, fixed dark stage tokens in both themes, `#root`
  marked `inert` while open, focus trapped, initial focus on the heading container, focus returns
  to the invoking call button (or fallback main content) on close, toasts shift to top-center
  while the overlay is open. Incoming/outgoing cards use a 112 px avatar, Instrument Sans name,
  `@username`, quiet kind pill (“Voice call” / “Video call”), **Decline** outline + **Accept**
  primary / **Cancel** secondary. Connecting card shows “Connecting…” + **End Call**. Active voice
  call is a centered card with 112 px speaking-ring avatar, kind pill,
  “Connected” + mono `mm:ss` timer under “1:1 Call · mm:ss”, muted flags, and circular neutral
  Mute/Camera toggles + solid carmine labelled **End Call** button. Active video call fills the
  viewport with remote video or camera-off avatar/copy, top header (name, “1:1 Call · mm:ss”,
  signals, kind pill) and bottom control cluster; remote video and the self-view PiP both use
  `object-fit: contain` (centered) so aspect ratio is preserved — a portrait phone renders tall
  and centered over the dark stage with side bars instead of being cropped, and a landscape
  webcam letterboxes top/bottom; self-view PiP is 192×108 (12 px radius, 1 px
  control boundary), mirrored, `aria-hidden`; compact 390 px has no horizontal overflow and
  controls stay ≥44–60 px inside safe areas. Toggle semantics: Mute aria-label swaps “Mute
  microphone”/“Unmute microphone” with `aria-pressed` = muted; Camera aria-label swaps “Turn
  camera off”/“Turn camera on” with `aria-pressed` = camera on; **End Call** is always labelled
  “End Call”. Hidden polite/alert live region announces state transitions (not the timer each
  second).
- **Entry points (`FriendsView.tsx`):** each accepted friend row has visible keyboard-reachable
  **Voice** (phone icon) and **Video** (video icon) text actions (`aria-label="Call @username"` /
  `"Video call @username"`); they are disabled during a local call or 429 cooldown and `startCall`
  ignores re-entry. Mapped start-call failures
  (400 self, 403 not friends, 404 missing, 409 already in a call / user busy, 429 Retry-After
  countdown, connectivity) are toasted.
- **Verified (headless Edge + fake media devices against live API `:8080` + real LiveKit `:7880`):**
  - Main calls E2E **32/32** (historical pre-restyle run): friends via real UI → Voice/Video actions → outgoing/incoming
    overlays (alertdialog/ARIA, focus heading, zero `getUserMedia` before Accept) → Decline (both
    close, toast, focus returns to invoker) → Cancel path (“Missed call from …”) → accepted real
    LiveKit video call (mic + camera requests only after Accept, remote video + mirrored self-view
    frames on both sides, single hidden remote-audio path, muted remote video) → timer ticks →
    camera off/on reflected on both sides (camera-off placeholder/avatar) → Mute propagates remote
    Muted flag → compact 390 px overlay layout (no overflow) → End Call closes both overlays and
    removes all media elements → voice-call variant (incoming/active copy, audio-only
    `getUserMedia`, no Camera control, avatar stage, remote audio only) → remote End Call.
    The modern restyle run re-verified the voice/video call overlays and end-call flow (see
    **Modern Cordial restyle verification** below).
  - Exclusivity E2E **7/7**: start call while in voice leaves voice first; accept call while in
    voice leaves voice first and connects; decline while in voice keeps voice; voice pane Join
    disabled with “Finish your call first.” hint while ringing, re-enabled after decline.
  - Camera-denied E2E **5/5** (CDP permission camera denied, mic granted): call connects audio
    only, inline “Camera unavailable — audio only.” notice, disabled Camera toggle off, self-view
    “Camera off”, peer sees Alice’s camera-off placeholder; Alice still receives Bob’s video; end
    clean.
  - Mic-denied E2E **3/3** (CDP microphone denied, caller): error overlay “Microphone access is
    blocked.” with Try again + End Call, zero media elements, no half-connected room, survives
    peer hangup, End Call closes and releases `inert`.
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

## Screen sharing (1:1 calls + voice channels)

Single-sharer screen sharing (video-only, no system/tab audio) for 1:1 voice/video calls and
voice channels, built against the installed `livekit-client` 2.26.3. Backend token grants are
implemented (commit `00e38aa`): `screen_share` is in LiveKit `canPublishSources` (`["microphone","screen_share"]`
for voice channels/voice calls, `["microphone","camera","screen_share"]` for video calls) with the
other claims unchanged. A server without the grant would reject the screen publish; the UI shows the
non-cancel failure toast and keeps the call/room connected (covered by backend tests and mocked UI;
live capture pending).
screen publish; the UI shows the non-cancel failure toast and keeps the call/room connected.

- **LiveKit API verified in installed 2.26.3:** `Room` installs the `video` extension
  (`fullExtensions`), which provides `room.localParticipant.setScreenShareEnabled(enabled,
  options?, publishOptions?)` → `Promise<LocalTrackPublication | undefined>` via
  `setTrackEnabled(Track.Source.ScreenShare, ...)`; `Track.Source.ScreenShare = "screen_share"`
  and `Track.Source.ScreenShareAudio = "screen_share_audio"`. `ScreenShareCaptureOptions`
  resolution maps to `getDisplayMedia` constraints (`audio: false`, `video: { width: { ideal },
  height: { ideal }, frameRate }`). Remote subscriptions arrive through
  `RoomEvent.TrackPublished` / `TrackSubscribed` / `TrackUnsubscribed` / `TrackUnpublished`;
  local publish/unpublish emits `RoomEvent.LocalTrackPublished` / `LocalTrackUnpublished`
  (including the browser Stop-sharing bar). Participants expose
  `getTrackPublication(Track.Source.ScreenShare)`.
- **Capture (`src/lib/screenShare.ts`):** `isScreenShareSupported()` checks
  `typeof navigator.mediaDevices?.getDisplayMedia === 'function'`;
  `SCREEN_SHARE_CAPTURE_OPTIONS` is `{ audio: false, video: true, resolution: { width: 1280,
  height: 720, frameRate: 24 }, systemAudio: 'exclude' }`. Capture only starts from an explicit
  Share screen click (the async call begins synchronously inside the click handler before any
  await so user activation is kept); nothing captures on join/connect/mount. Screen-share audio
  tracks (`Track.Source.ScreenShareAudio`) are ignored on purpose.
- **Controls & support gating:**
  - **Calls (`CallControls` in `CallOverlay.tsx`):** 44 px `call-control` button with
    `screen-share` / `screen-share-off` icons and `aria-label`/`title` swapping **Share screen**
    ↔ **Stop sharing**, `aria-pressed` reflecting local sharing, `aria-busy` while the picker is
    pending. Hidden entirely when unsupported (iOS/Android/unsupported browsers; remote screens
    still render). Start is disabled while `reconnecting`, while the peer is already sharing
    (title `{peerName} is sharing their screen.`), or while starting; Stop stays enabled while
    sharing, including during reconnect.
  - **Voice channels (`VoiceControls`):** pane and sheet use labelled secondary buttons
    (`Share screen`/`Stop sharing`, `aria-pressed`, explanatory title); On Air (`bar-desktop`)
    and compact mini-bar (`bar-compact`) use `IconButton`s with the same labels/pressed/title;
    all hidden when unsupported. Start is disabled when not `connected`, while
    reconnecting/joining, while another participant shares (title `{displayName} is sharing
    their screen.`), or while starting; Stop remains available while sharing (including
    reconnecting). Compact pane/sheet/mini-bar controls use 44 px targets.
- **1:1 call stage (`CallsProvider.tsx`, `CallOverlay.tsx`, `calls.css`):**
  - `CallsController` adds `screenShareSupported`, `localScreenSharing`, `remoteScreenSharing`,
    `localScreenTrack`, `remoteScreenTrack`, `remoteScreenSharerName`, `screenShareStarting`,
    `startScreenShare`, `stopScreenShare`. `refreshMediaState` scans local + remote
    `videoTrackPublications` by source; camera reads now only consider `Track.Source.Camera`, so
    screen tracks never appear as camera/self-view or trigger the “camera is off” placeholder.
  - **Remote screen (voice-only or video call):** full dark `.call-screen-stage` with header
    (peer name, timer, muted / you-muted / reconnecting flags), a `{peerName} is sharing their
    screen` badge/status, and a `ScreenShareVideo` host (`muted`, `playsinline`, unmirrored,
    `object-fit: contain`, autoplay) with a “Connecting shared screen…” pending state until the
    first subscription arrives. Remote camera + self-view PiP are intentionally hidden while the
    screen stage is primary; when sharing stops they re-attach once into the restored video
    stage (attach effects depend on video-stage visibility, so no stale/duplicate `<video>`).
  - **Local sharing:** clean Modern Cordial status stage — “You're sharing your screen”
    (reconnect hint when reconnecting), a visible **Stop sharing** button, and the Stop sharing
    call control; Mute, Camera (video calls), Audio devices and End Call remain available. The
    overlay’s hidden `role=status` live region includes local/remote screen-sharing state; stage
    swaps keep keyboard focus inside the dialog (focus moves to the new stage heading if the
    pressed control unmounted), and existing Escape semantics (ignored during active calls) and
    focus trap are unchanged.
  - **Cleanup:** browser Stop-sharing bar (`LocalTrackUnpublished`), End Call, remote call
    end/decline, disconnect, connection-lost, error teardown, sign-out/unmount and race
    revocation all clear screen state and detach/remove video elements; `disposeRoom` calls
    `stopLocalScreenShareBestEffort(room)` before `room.disconnect(true)`.
- **Voice channel stage (`useVoice.ts`, `VoiceChannelView.tsx`, `VoiceScreenStage.tsx`,
  `VoiceBar.tsx`, `voice.css`):**
  - `VoiceController` adds the same support/local/remote/track/sharer/starting fields plus
    `startScreenShare` / `stopScreenShare`; `VoiceRosterMember.isSharingScreen` drives a quiet
    “Sharing screen” pill on participant tiles and sheet rows (roster recomputed on track and
    participant events).
  - **Remote sharing:** prominent 16:9 dark `VoiceScreenStage` inside the voice room pane and
    the compact expanded voice sheet, with a `{name} is sharing their screen` bar,
    `ScreenShareVideo` (same muted/inline/contain/unmirrored host) and pending “Connecting shared
    screen…” state. **Local sharing:** “You're sharing your screen” with a visible Stop sharing
    button (44 px compact). The desktop On Air card gains a quiet sharing line; live
    `role=status` text on On Air/mini-bar/sheet announces local/remote sharing. When nobody
    shares, the normal stage/roster returns.
  - Sharing survives participants joining/leaving (late joiners subscribe to the existing track
    via `TrackSubscribed`; roster and screen winner recompute). Leaving, switching channels (join
    tears down the old room first), forced disconnect (`channel.deleted`, community removal,
    ready reconciliation, error dismiss), and workspace unmount/sign-out stop local capture
    best-effort, clear screen state and remove video elements; silent leaves are included.
  - **Compact 390 px:** pane stage, mini-bar and sheet fit with no horizontal overflow; the mini
    bar shows the Share/Stop button (44 px) and the sheet shows the same stage + controls (44 px).
- **Single-sharer rule & race arbitration (identical in calls + voice):**
  - Any remote `Track.Source.ScreenShare` publication disables the local start button (copy uses
    the sharer’s resolved display name: LiveKit `participant.name`, known-user cache/roster, or
    `Member <short identity>` fallback). Multiple remote sharers during a race window display
    the lexicographically **smallest** LiveKit identity (`participant.identity`, raw string `<`
    comparison, normally lowercase user UUIDs).
  - If a remote screen publication appears while local is sharing: compare
    `room.localParticipant.identity` with the remote identity. The lexicographically **smaller**
    identity wins (`localWinsScreenShareRace` keeps local on `<=`; equal identities are not
    expected). The losing side calls `setScreenShareEnabled(false)` once and shows the calm info
    toast **“Someone else is already sharing.”**; its local stage clears, the winner’s screen
    becomes the stage, and its Share button becomes disabled with the winner’s copy. The winner
    keeps sharing unchanged. Normally the disabled control prevents the race; this is the
    deterministic fallback (also covers a picker resolving after a remote share appears).
- **Lifecycle & errors:** picker cancellation (`NotAllowedError`, `AbortError`, `NotFoundError`,
  including a `cause` chain) is silent — no toast, no state change, call/room stays connected.
  Other failures show **“Couldn't share your screen. Try again.”**, refresh screen state, keep
  the call/room/mic/camera/audio-device state intact and re-enable start for retry. The browser
  Stop-sharing bar / track ended (`LocalTrackUnpublished`) exits sharing cleanly. No
  `localStorage`/`sessionStorage`; `sounds.ts`, audio-device logic and Web Push/service worker
  are unchanged.
- **Verification status:** `pnpm --dir apps/desktop typecheck` pass; default-env `pnpm --dir
  apps/desktop build` pass; `node --check apps/desktop/dist/sw.js` pass. A temporary test build
  aliased `livekit-client` to a faithful fake room/participant/track module (the production
  bundle still uses real livekit-client 2.26.3) and ran headless Edge/CDP against the built UI
  with mocked `/v1/*`, WebSocket, `getDisplayMedia` and AudioContext: **131/131 checks** across
  nine flows — call voice local share start/stop, picker cancel ×3 silent, non-cancel error
  toast + Mute/End/focus regressions, call video remote screen precedence over remote camera/PiP,
  pending publication → subscription, local sharing + camera toggle + reconnect disabled/
  reattach, voice-call remote screen + `ScreenShareAudio` ignored + remote-wins race (toast +
  local unpublish), local-wins race (Mei's `c…` identity sorts before Sam's `d…`) + reconnect while sharing + server disconnect
  cleanup, unsupported call view-only, desktop voice local/remote stage + roster/On Air
  indicators + Mute/Deafen + multiple-remote winner + remote leave + Leave/Switch/forced-
  disconnect cleanup, compact 390 px pane/mini/sheet no-overflow, iOS UA + no
  `getDisplayMedia` view-only rendering, sign-out/unmount cleanup for voice and call, zero
  storage, zero console errors/uncaught exceptions. Tests also asserted `getDisplayMedia`
  received video-only 1280×720@24 constraints and 44 px targets.
  **Not verified headlessly (real-device/lead required):** real browser screen picker/capture
  and audio/video content, WebView2/Tauri `getDisplayMedia` behavior, real LiveKit SFU
  publish/subscribe/remote viewing and multi-client race timing, iOS Safari remote video
playback, live capture against the real backend grant path (token grants are covered by
server/api/tests/{calls,voice}.rs),
  and real audible/visual quality. The frontend pass made no backend/docs/root edits; the
  backend `screen_share` grants landed separately in commit `00e38aa`. Deployed: API image run
  `51029682846`; hosted web `index-DRYavxuf.js` / `index-DiEwLHDH.css` / `sw.js`
  `BUILD_ID = 73bf3068276b`; desktop installers MSI 3.06 MiB / NSIS 2.17 MiB (2026-12-22 11:28
  local).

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
├─ index.html                 # Vite entry, title "Vimto", Meet V inline SVG favicon, PWA manifest/Apple meta, pre-paint light-theme hook
├─ package.json               # vimto-desktop, pnpm@12.15.0, scripts
├─ pnpm-lock.yaml             # committed lockfile
├─ vite.config.ts             # React plugin, build-only SW precache injector, port 1420, envPrefix VITE_/TAURI_ENV_*, target es2021
├─ tsconfig.json              # strict + noUncheckedIndexedAccess, verbatimModuleSyntax, bundler resolution
├─ .env.example               # VITE_API_URL=http://127.0.0.1:8080 (+ commented VITE_WEB_COOKIE_SESSIONS=true)
├─ public/
│  ├─ manifest.webmanifest    # PWA manifest (Vimto, standalone, theme #111110, Meet V icons)
│  ├─ sw.js                   # service worker template (build injects BUILD_ID + precache; push handlers for call.ring + dm.message)
│  └─ icons/                  # icon-192.png, icon-512.png, maskable-512.png, apple-touch-icon.png
├─ src/
│  ├─ main.tsx                # createRoot + StrictMode, theme hook, PWA init/SW registration, CSS imports
│  ├─ App.tsx                 # AuthProvider + state-based AuthGate (restoring/restore-failed/auth/shell)
│  ├─ vite-env.d.ts           # typed ImportMetaEnv (VITE_API_URL?, VITE_WEB_COOKIE_SESSIONS?)
│  ├─ lib/
│  │  ├─ api.ts               # apiRequest<T>, ApiError (status/code/retryAfterSecs/kind), getHealth()
│  │  ├─ auth-api.ts          # typed auth/user endpoints + runtime response guards (cookie-aware refresh/logout)
│  │  ├─ session-mode.ts      # usesWebCookieSessions(): flag true && not Tauri runtime
│  │  ├─ communities-api.ts   # typed Phase 2 communities/members/channels endpoints + guards
│  │  ├─ messages-api.ts      # typed Phase 4 messages/read-state endpoints + guards
│  │  ├─ friends-api.ts       # typed Phase 5 friends/requests/blocks/search endpoints + guards
│  │  ├─ dms-api.ts           # typed 1:1 DM endpoints, strict DTO parsers, UUID seed helper + DM error copy
│  │  ├─ voice.ts             # typed Phase 6 voice join/participants endpoints + voice wire types/guards
│  │  ├─ calls-api.ts         # typed Phase 7 call start/accept/decline/cancel/end endpoints + guards
│  │  ├─ realtime.ts          # ticket WS client, backoff/reconnect, tolerant event parser (channel/friend/voice/call + DM events), typing commands
│  │  ├─ useMediaQuery.ts     # tiny matchMedia hook (desktop vs compact workspace switch)
│  │  ├─ pwa.ts               # production SW registration + install prompt / iOS hint state (in-memory)
│  │  ├─ push.ts              # Web Push client: config, subscribe/unsubscribe, auto-sync, logout detach, status store
│  │  ├─ audioDevices.ts      # in-memory mic/speaker prefs, enumeration/devicechange, label permission, Room options + live switch registry
│  │  ├─ sounds.ts            # Cordial Tones Web Audio engine: settings store, synthesized events, call-tone loops, unlock
│  │  ├─ screenShare.ts       # screen-share support/capture options, cancel-error helpers, single-sharer identity rule, remote scan + best-effort stop
│  │  └─ secure-store.ts      # serialized Tauri invoke wrapper + in-memory browser-dev fallback
│  ├─ components/             # LogoMark, Wordmark, Brand, Icon (incl. screen-share/screen-share-off), Button, IconButton, TextField,
│  │                          # Alert, Avatar, Dialog/ConfirmDialog, Menu, Tabs, Toast, EmptyState,
│  │                          # ErrorState, Skeleton, ChannelRow, CopyField, RoleBadge, PwaInstallHint,
│  │                          # AudioDeviceFields, MemberRow, MessageRow, ScreenShareVideo, ConnectionStatus, ConnectionBanner,
│  │                          # PresenceIndicator
│  ├─ features/auth/          # AuthProvider, session (single-flight refresh; cookie/native modes), LoginForm,
│  │                          # RegisterForm, AuthScreen (centered auth card + tabs), SplashScreen, RestoreFailedScreen,
│  │                          # SessionPersistenceNote, validation, error-copy
│  ├─ features/realtime/      # RealtimeProvider/useRealtime (session-bound client, presence, voiceStates)
│  ├─ features/communities/   # useWorkspace store, Workspace orchestrator (community/friends/dms views + URL seeds),
│  │                          # WorkspaceSidebar (single 256px sidebar + Messages entry), ChannelContent,
│  │                          # CompactWorkspace, Create/Join dialogs, ChannelDialogs,
│  │                          # CommunitySettingsDialog (General/Invites/Members/Channels), validation
│  ├─ features/chat/          # useMessages, TextChannelView, MessageLedger, MessageComposer (shared with DMs), TypingIndicator, DateDivider
│  ├─ features/friends/       # useFriends, FriendsView (Voice/Video/Message actions), AddFriendSearch
│  ├─ features/dms/           # useDms (list/history/unread/read/typing/sync/sound), DmWorkspace, DmConversationList,
│  │                          # DmChat, DmMessageRow (1:1 friends-only direct messages, desktop + compact)
│  ├─ features/voice/         # VoiceProvider/useVoice (LiveKit state machine + screen-share state/race/cleanup), roster (sharing flag),
│  │                          # VoiceChannelView, VoiceControls (Mute/Deafen/Share/Leave), VoiceScreenStage,
│  │                          # VoiceBar (sidebar On Air card + sharing line, compact voice strip/sheet + screen stage)
│  ├─ features/calls/         # CallsProvider (1:1 call state machine + LiveKit media + screen-share state/race), CallOverlay (ringing,
│  │                          # connecting, active voice/video/screen-share stages, reconnecting, error, ended), CallAudioDevicesControl
│  ├─ features/shell/         # AuthenticatedShell (hosts CommunitiesWorkspace), ProfileDialog, ProfileEditor,
│  │                          # CallNotificationsRow, AudioDevicesSection, SoundSettingsSection, HealthIndicator
│  ├─ styles/
│  │  ├─ tokens.css           # Modern Cordial tokens from docs/design/DESIGN_TOKENS.md (Instrument Sans + JetBrains Mono @font-face)
│  │  ├─ global.css           # reset, type utilities, focus ring, visually-hidden, motion/high-contrast
│  │  ├─ components.css       # wordmark/logo, buttons, fields, alerts, avatars, badges, dialogs, toasts
│  │  ├─ auth.css             # centered auth card + tabs, splash, restore-failed card
│  │  ├─ shell.css            # shared leaf/profile editor and connection status styles
│  │  ├─ workspace.css        # single sidebar, compact stack, dialogs/sheets, menus, settings, toasts
│  │  ├─ chat.css             # message rows, rounded composer card, typing, unread, presence, banners
│  │  ├─ friends.css          # centered Friends panel, filter rows, add card, friend/request/block rows
│  │  ├─ voice.css            # voice pane, tiles + Sharing screen pill, sidebar On Air card + sharing line, compact voice strip, sheet, screen stage
│  │  ├─ calls.css            # call overlay stage/cards/controls, video stage + PiP, screen-share stages, friend call buttons
│  │  ├─ dms.css              # DM sidebar entry, conversation list, chat header, compact list→chat, touch/safe-area tweaks
│  │  └─ screen-share.css     # remote screen video host (muted, contain, never mirrored, dark stage)
│  └─ assets/fonts/
│     ├─ instrument-sans-latin-wght-normal.woff2  # Instrument Sans variable (Latin, 30,092 bytes)
│     ├─ instrument-sans-OFL.txt                   # SIL OFL 1.1 for Instrument Sans
│     ├─ jetbrains-mono-latin-wght-normal.woff2    # JetBrains Mono variable (Latin, 40,404 bytes)
│     └─ jetbrains-mono-OFL.txt                    # SIL OFL 1.1 for JetBrains Mono
└─ src-tauri/
   ├─ Cargo.toml              # vimto-desktop, lib vimto_desktop_lib, keyring 3 (native stores)
   ├─ build.rs                # tauri_build::build()
   ├─ tauri.conf.json         # window 1280x800 (min 360x600), bundle icons
   ├─ capabilities/default.json  # core:default for the "main" window
   ├─ icons/                  # app-icon.svg (Meet V) + generated PNG/ICO/ICNS/Android/iOS sets
   └─ src/
      ├─ main.rs              # entry point calling vimto_desktop_lib::run()
      ├─ lib.rs               # Tauri builder + invoke_handler for the secure-store commands
      └─ secure_store.rs      # keyring-backed refresh token commands (store/load/clear)
```

## Styling — Modern Cordial

No CSS framework. `src/styles/tokens.css` mirrors `docs/design/DESIGN_TOKENS.md`
(**Modern Cordial**): deep warm charcoal canvas (`#111110`), low/high/highest surfaces, carmine
primary (`#C82838` fill-only on dark, `#A50423` on light with white text), Instrument Sans for UI
and JetBrains Mono for codes/timers/counts, plus documented accessibility overrides for control
borders (`--color-border-control`: `#7C7B74` dark / `#8D8D86` light), focus ring (`#FFB3B1` dark /
`#A50423` light), and status text grades (`#3DD68C` / `#146C43` success, `#E5A000` / `#8A5A00`
warning, `#FFB4AB` / `#BA1A1A` error). All raw hex values live only in `tokens.css` (and the
isolated Meet V mark colours in `src-tauri/icons/app-icon.svg` plus the inline favicon/theme-colour
in `index.html`); component CSS consumes semantic/component tokens and contains no raw hex.

- **Meet V brand mark:** `LogoMark` draws the inline SVG stop-sign-like tile with a bold V stroke;
  stroke geometry scales by size (92 → 2/13, 48 → 3/14, 32 → 3/15, 20 → 4/16) and is theme-aware
  through tokens. `Wordmark` pairs it with the Instrument Sans 800 “Vimto” wordmark at
  `-0.03em` tracking in `sm` (20/15), `md` (32/26) and `lg` (48/34) lockups; it is used on auth,
  splash, compact top bar, sidebar footer and state screens. Favicon, `src-tauri/icons/app-icon.svg`
  and generated Tauri icons all use the Meet V artwork. No numbering, stamps, droplets, seals,
  measure motifs or all-caps overlines remain.
- **Layout:** desktop has one 256 px sidebar (community switcher, Messages entry with total unread
  badge, channels or Friends filters, On Air card, footer with user status/wordmark). Chat is
  centered at `max-w-3xl` (768 px column, 720 px composer card); Friends is centered at
  `max-w-4xl` (896 px). Direct messages add a 280 px conversation list + chat pane on desktop and
  a single-pane list → chat flow with Back on compact (see Direct messages above). Screen sharing
  uses fixed-dark stages: call remote screen (`.call-screen-stage`) or local status
  (`.call-stage--screen-local`), and a 16:9 voice room/sheet stage (`.voice-screen`); all remote
  tracks mount through `ScreenShareVideo` with `object-fit: contain`, muted, unmirrored video.
  Dialogs use 12/16 px radii, quiet surface-low panels and the control-boundary input border. No
  dead Search, attach or emoji controls are rendered.
- **Auth:** centered card with separate **Sign In** / **Create Account** tabs, Title Case actions
  (`Sign In`, `Create Account`), **Registration code** only on Create Account, and the Meet V
  lockup (`lg` on desktop, `md` with mobile stroke scaling on narrow viewports).
- **Compact / Android (<1024 px auth, <900 px shell):** auth uses the `md` Meet V lockup with
  16 px side margins and 48 px touch fields; the shell stacks Communities → Channels → Content
  behind a slim top bar, with Friends as a single-pane screen and the voice strip above the
  composer. Safe-area insets, 44 px touch targets, 16 px touch input text and no horizontal
  overflow down to ~360–390 px are preserved.
- **Icons:** a single inline Lucide-style outline set (`src/components/Icon.tsx`, 1.75 px stroke,
  round caps/joins, `aria-hidden`, `focusable="false"`). The Meet V mark lives in
  `src/components/LogoMark.tsx`.
- **Theme hook:** `index.html` sets `data-theme="light"` before first paint when the OS reports
  `prefers-color-scheme: light`, and `src/main.tsx` keeps it in sync if the preference changes.
  Dark is the default. There is no in-app theme toggle yet.
- **Accessibility built in:** visible `<label>` for every field, errors linked via `aria-invalid` +
  `aria-describedby` with icon + text, focus moved to the first invalid field on submit and to
  form-level alerts (or back to Password on wrong credentials), `role="alert"` / `role="status"`
  for dynamic messages, heading focus on view changes for touch viewports, 44 px touch targets and
  16 px input text under `(pointer: coarse)`, `prefers-reduced-motion` reducing animations, and
  `forced-colors` / `prefers-contrast: more` fallbacks. AA contrast was verified for primary text,
  muted text, active rows, buttons and status text in both themes.

### Fonts & licensing

Both fonts are bundled locally (no CDN, no runtime network request, not npm runtime dependencies):

- **Instrument Sans** (Instrument / SIL OFL 1.1) — all UI text, headings, messages, buttons and
  the 800-weight `-0.03em` wordmark. `src/assets/fonts/instrument-sans-latin-wght-normal.woff2`
  (30,092 bytes, Latin subset, variable weight, `font-display: swap`); license at
  `src/assets/fonts/instrument-sans-OFL.txt`.
- **JetBrains Mono** (JetBrains / SIL OFL 1.1) — codes, timers, counts and technical hints only
  (never paragraphs, messages, labels or buttons). `src/assets/fonts/jetbrains-mono-latin-wght-normal.woff2`
  (40,404 bytes, Latin subset, variable weight, `font-display: swap`); license at
  `src/assets/fonts/jetbrains-mono-OFL.txt`.
- Include both OFL texts in third-party notices when packaging releases.

### Modern Cordial restyle verification

- **Two-page headless Edge E2E** (local Vite `:1420`, API `:8080`, LiveKit `:7880`, fake media):
  **35/35 checks** passed, covering Create Account tab + registration code, single 256 px sidebar
  with no rail/right member column, plain channel rows and carmine active dot, centered 768 px
  chat / 720 px composer card, live message send + hover timestamp, Friends People/Online/
  Requests/Blocked filters, Add Friend card, voice pane join with 2 live tiles and the sidebar
  On Air card, 1:1 voice and video call overlays (End Call closes both sides), community settings/
  invites/profile dialogs, light-theme computed tokens and AA contrast ratios, compact 390 px
  root/channels/chat/Friends/voice strip, and zero console errors.
- **Auth visual smoke:** **7/7** checks across dark/light desktop and 390 px mobile (card tokens,
  control boundaries, Meet V lockups 48 px strokes 3/14 desktop and 32 px strokes 3/15 + 26 px
  wordmark mobile, Registration code only on Create Account, no dead Search control, no overflow).
- **Builds:** `pnpm typecheck` passes; both `pnpm build` (flag off) and hosted web build
  (`VITE_WEB_COOKIE_SESSIONS=true`, `VITE_API_URL=https://api.vimto.duckdns.org`) pass.
  Bundle CSS/fonts contain only Instrument Sans and JetBrains Mono; no raw hex outside
  `tokens.css` (plus isolated app-icon/favicon); no `localStorage`/`sessionStorage`; every CSS
  `var(--…)` resolves.
- **Local caveats:** the local dev LiveKit webhook returns `401 Unauthorized` (local API/compose
  `LIVEKIT_API_SECRET` mismatch), so server `voiceStates` for rooms the client is not connected
  to are unavailable locally; the “active other room → Join” On Air state could not be exercised
  end-to-end here, while the connected On Air card, live tiles and compact voice strip were
  verified. Native Tauri window/installers were not rebuilt or run in this pass, and human
  microphone/camera/audio quality remains unverified. The design mock’s Search trigger is
  intentionally not rendered because search is not part of v1.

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

The app icon source is `src-tauri/icons/app-icon.svg` — the **Meet V** mark: a dark warm-charcoal
tile with a light rounded-square V stroke (token-aligned colours for the standalone mark). No
text, gradients, glow or rounded frame around the canvas. To regenerate every raster icon from it:

```powershell
pnpm exec tauri icon src-tauri/icons/app-icon.svg
```

`tauri.conf.json` references `icons/32x32.png`, `icons/128x128.png`, `icons/128x128@2x.png`,
`icons/icon.icns` and `icons/icon.ico`; the CLI also refreshes the Windows Store logos and the
Android/iOS sets used by the deferred mobile phase. The CLI rasterizes the single 1024 px master
for every size.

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
  only requested after **Join {channel}** / **Switch here** / **Join call** / **Video call** /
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
