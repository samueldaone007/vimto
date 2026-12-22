# Vimto — Development Guide

This guide covers local setup, environment variables, everyday commands, database migrations, testing, and the conventions every contributor is expected to follow. For the system design see [ARCHITECTURE.md](ARCHITECTURE.md); for wire contracts see [PROTOCOL.md](PROTOCOL.md).

## 1. Prerequisites

| Tool | Version | Notes |
| --- | --- | --- |
| Rust | stable ≥ 1.85 | Install via [rustup](https://rustup.rs/). Includes `cargo`, `rustfmt`, `clippy`. |
| Node.js | 24 | Needed for the Vite/React frontend and pnpm. |
| pnpm | 12 | Package manager for `apps/desktop`. |
| Docker | Compose v2 | Runs the development stack: Postgres 17 and LiveKit (`livekit/livekit-server:v1.14.1`). |
| SQLx CLI | latest 0.8-compatible | Optional. Only needed to create/run migrations (`sqlx-cli`). |
| Tauri prerequisites | per OS | Required only for `tauri dev`; see the Tauri 2 documentation for Windows WebView2/build tools. |

No Redis and no reverse proxy are needed for development — the dev stack is the API, Postgres + LiveKit (from `infrastructure/docker-compose.yml`), and the frontend. The API requires LiveKit configuration since Phase 6, so the dev compose command starts both containers. The desktop voice and call UIs (`apps/desktop/src/features/voice/*`, `features/calls/*`, both on `livekit-client` 2.26.3) connect to the dev LiveKit service. Real media on the hosted deployment was exercised by the owner + friend live test on real devices; the repo's automated voice/call checks use headless Edge + fake media against the dev API and dev LiveKit, and physical Android/Tauri devices remain unverified. The frontend uses the **Vimto — Modern Cordial** design system: self-hosted **Instrument Sans** + **JetBrains Mono** variable woff2 fonts (OFL, `apps/desktop/src/assets/fonts/`), the **Meet V** logo mark (`src/components/LogoMark.tsx`), a single 256 px sidebar (`features/communities/WorkspaceSidebar.tsx`) + centered stream (`max-w-3xl` chat / `max-w-4xl` Friends). The earlier Cordial Press identity (Fraunces/Azeret Mono, stamps/seals/Drop motifs, numbered ledger) is removed; see [modern-cordial-redesign.md](reports/modern-cordial-redesign.md) and [ARCHITECTURE.md §8](ARCHITECTURE.md#8-client-strategy-windows-pc--android).

## 2. First-time setup

All commands run from the repository root.

```powershell
Copy-Item .env.example .env
docker compose --env-file .env -f infrastructure/docker-compose.yml up -d
cargo run -p vimto-api
```

In a second terminal:

```powershell
curl http://127.0.0.1:8080/healthz
curl http://127.0.0.1:8080/readyz
```

Expected: `/healthz` returns `200`; `/readyz` returns `200` while Postgres is reachable and `503` (with a JSON body containing `status` and `database`) when it is not.

Frontend:

```powershell
pnpm --dir apps/desktop install
pnpm --dir apps/desktop dev        # Vite on http://localhost:1420
pnpm --dir apps/desktop tauri dev  # Tauri desktop window
```

> **Android:** the Android project and build are intentionally deferred to the Phase 6 WebRTC spike (see [ROADMAP.md](ROADMAP.md) and [ADR-0008](adr/0008-client-strategy-pc-and-android.md)).

## 3. Environment variables

The root `.env.example` is the current template (Phases 0–3). Copy it to `.env` (untracked) and adjust values locally. **Never commit `.env` or real secrets.** The dev compose file reads its variables via `--env-file .env`, and the API reads its variables from the process environment (or the local `.env`). For local development the clearly fake placeholders in `.env.example` (`CHANGE_ME_DEV_CODE`, `change_this_to_a_long_random_secret_at_least_32_bytes`) work as-is.

### 3.1 Backend and infrastructure variables

| Variable | Required | Default | Read by | Notes |
| --- | --- | --- | --- | --- |
| `VIMTO_HOST` | No | `127.0.0.1` | API | Bind address. Use `0.0.0.0` inside containers. |
| `VIMTO_PORT` | No | `8080` | API | HTTP listen port. |
| `VIMTO_ENV` | No | `development` | API | `development` or `production`. |
| `DATABASE_URL` | **Yes** | — | API | PostgreSQL connection string, e.g. `postgres://vimto:<POSTGRES_PASSWORD>@127.0.0.1:5432/vimto`. Must match the dev compose credentials. |
| `POSTGRES_PASSWORD` | **Yes** (dev compose) | — | `infrastructure/docker-compose.yml` | Password for the dev `vimto` database user; keep `DATABASE_URL` in sync. Not read by the API directly. |
| `VIMTO_CORS_ORIGINS` | No in development; **Yes in production** | `http://localhost:1420,tauri://localhost,https://tauri.localhost,http://tauri.localhost` (development only) | API | Comma-separated browser-origin allowlist for Tauri/Vite clients. When `VIMTO_ENV=production` it must be set explicitly — unset/blank is a startup config error; development keeps the default origins. `Retry-After` and `Access-Control-Allow-Credentials: true` are exposed via CORS. For the hosted web app the allowlist must include the web origin (e.g. `https://vimto.duckdns.org`). |
| `VIMTO_WEB_SESSION_COOKIES` | No | `false` | API | Hosted web builds only: `true`/`1` enables `HttpOnly; Secure; SameSite=Lax` refresh cookies (`vimto_refresh`, `Path=/v1/auth`) so browser sessions survive reloads; `false`/`0`/blank disables; any other value is a startup config error. Pair with a web build using `VITE_WEB_COOKIE_SESSIONS=true` and a CORS allowlist containing the web origin. Tauri/native clients are unaffected (body tokens still returned). |
| `VIMTO_REGISTRATION_CODE` | **Yes** (Phase 1) | — | API | Platform invite code required by `POST /v1/auth/register`. Must be non-empty (startup fails otherwise). Submitted and configured values are trimmed, uppercased, and compared in constant time (so casing does not matter to clients). `.env.example` has a fake dev placeholder; use a shared secret in real deployments and rotate if leaked. |
| `VIMTO_JWT_SECRET` | **Yes** (Phase 1) | — | API | HS256 signing key for access tokens; must be at least 32 characters/bytes (startup fails otherwise). Generate a random value, e.g. `openssl rand -hex 32`. |
| `VIMTO_ACCESS_TOKEN_TTL_SECS` | No | `900` | API | Access-token (JWT) lifetime in seconds; must be an integer in **[1, 3600]** (out-of-range fails startup). |
| `VIMTO_REFRESH_TOKEN_TTL_DAYS` | No | `30` | API | Refresh-token lifetime in days; must be an integer in **[1, 365]** (out-of-range fails startup). |
| `VIMTO_WS_TICKET_TTL_SECS` | No | `60` | API | WebSocket ticket lifetime in seconds; must be an integer in **[5, 300]** (Phase 3). |
| `VIMTO_PRESENCE_GRACE_SECS` | No | `30` | API | Grace window in seconds after a user's last WebSocket connection closes before `presence.updated offline` is published; must be an integer in **[1, 300]** (Phase 3). |
| `LIVEKIT_URL` | **Yes** (Phase 6) | dev: `ws://127.0.0.1:7880` | API | Public LiveKit URL returned to clients by `voice/join`; must be a `ws://` or `wss://` URL with a host. Production: `wss://livekit.<domain>`. |
| `LIVEKIT_API_KEY` | **Yes** (Phase 6) | dev: `devkey` | API + LiveKit | LiveKit API key — `iss` of minted voice tokens and the expected `iss` of webhook JWTs. Must be non-empty. The dev value matches `infrastructure/livekit/livekit.dev.yaml`; never reuse it in production. |
| `LIVEKIT_API_SECRET` | **Yes** (Phase 6) | dev: `vimto_dev_livekit_secret_0123456789abcdef` | API + LiveKit | HMAC secret used to sign voice tokens and verify LiveKit webhooks; at least 32 characters (startup fails otherwise). The dev value is committed and dev-only — generate a real secret (`openssl rand -hex 32`) for production. |
| `VIMTO_VOICE_TOKEN_TTL_SECS` | No | `600` | API | LiveKit token lifetime in seconds for voice channels **and** 1:1 calls; must be an integer in **[30, 3600]** (out-of-range fails startup). |
| `VIMTO_CALL_RING_TIMEOUT_SECS` | No | `30` | API | Ring timeout in seconds for an unanswered 1:1 call: when it fires, the call is removed, `call.ended { reason: "timeout" }` is emitted, and the LiveKit room is deleted (best effort). Must be an integer in **[5, 120]** (out-of-range fails startup). |
| `VAPID_PUBLIC_KEY` / `VAPID_PRIVATE_KEY` / `VAPID_SUBJECT` | No (all three or none) | unset (Web Push disabled) | API | Optional Web Push triple (call-ring notifications). `VAPID_PUBLIC_KEY`: base64url uncompressed P-256 point, 65 bytes / 87 chars, validated on the curve and normalized; `VAPID_PRIVATE_KEY`: base64url raw 32-byte scalar, 43 chars, must match the public key, redacted in `Debug`, never commit; `VAPID_SUBJECT`: `mailto:…` or `https://…`. Blank = unset; partial or invalid = startup config error. Generate a keypair with `npx web-push generate-vapid-keys` (or a Node/OpenSSL script/`web-push` helper) and store the private key only in `.env`/server secrets; the hosted server has its own generated pair in `/srv/vimto/.env`. |

`DATABASE_URL`, `VIMTO_REGISTRATION_CODE`, `VIMTO_JWT_SECRET`, `LIVEKIT_URL`, `LIVEKIT_API_KEY`, and `LIVEKIT_API_SECRET` are always required, and `VIMTO_CORS_ORIGINS` is additionally required whenever `VIMTO_ENV=production` (in development it falls back to the dev origins above). Token/TTL values are range-checked (`[1, 3600]` s, `[1, 365]` days, `[5, 300]` s for WS tickets, `[1, 300]` s for presence grace, `[30, 3600]` s for voice/call tokens, `[5, 120]` s for the call ring timeout). 1:1 calls reuse `LIVEKIT_URL`/`LIVEKIT_API_KEY`/`LIVEKIT_API_SECRET` and `VIMTO_VOICE_TOKEN_TTL_SECS`. Configuration is validated fail-fast at startup, and `Debug` output for the config redacts the secrets (`[redacted]`); `VoiceJoinResponse` and `CallMedia` redact their tokens.

**Realtime internal defaults (not environment variables, not configurable without code):** server WebSocket Ping every 25 s; a socket with no inbound frame for 75 s is closed; event-bus capacity 1024 events per subscriber (a lagging subscriber is disconnected); at most 20 live WS tickets per user (oldest evicted); `typing.start` coalesced per `(user, channel)` to one broadcast per 3 s (test-overridable via `Config.typing_coalesce_window`). The call ring timeout defaults to 30 s and is env-configurable via `VIMTO_CALL_RING_TIMEOUT_SECS` (`Config.call_ring_timeout`).

### 3.2 Frontend variable

| Variable | Required | Default | Read by | Notes |
| --- | --- | --- | --- | --- |
| `VITE_API_URL` | No | `http://127.0.0.1:8080` | Frontend (Vite) | Base URL the frontend calls. Set in the frontend environment, not in the API. |
| `VITE_WEB_COOKIE_SESSIONS` | No | unset (off) | Frontend build (Vite) | Hosted web builds only: string `true` enables HttpOnly cookie sessions (`credentials: 'include'`, `{}` refresh/logout, no JS-accessible refresh token). Ignored inside Tauri, which always uses the OS keyring + body-token flow. Read at build/dev-server start; documented in `apps/desktop/.env.example`. |

The `vimto-api` binary loads `.env` from the working directory when present (`dotenvy`); process environment variables take precedence as usual. It also honors the standard `RUST_LOG` tracing filter (default `vimto_api=info,tower_http=info` when unset or invalid); `RUST_LOG` is optional and not part of `.env.example`.

**Startup sequence:** `dotenvy` loads `.env` → `Config` fails fast on invalid/missing values → tracing initializes → `PgPool` connects → embedded SQLx migrations run automatically (failure exits nonzero) → router is built → TCP listener binds with `ConnectInfo<SocketAddr>` → serves with graceful shutdown.

LiveKit settings (`LIVEKIT_URL`, `LIVEKIT_API_KEY`, `LIVEKIT_API_SECRET`) are required since Phase 6; `.env.example` carries the dev values that match `infrastructure/livekit/livekit.dev.yaml`. Production-only variables (`API_DOMAIN`, `LIVEKIT_DOMAIN`, `ACME_EMAIL`, `BACKUP_RETENTION_DAYS`, `BACKUP_INTERVAL_SECONDS`, `BACKUP_REMOTE`) and the production templates are documented in [`infrastructure/README.md`](../infrastructure/README.md).

## 4. Common commands

| Task | Command |
| --- | --- |
| Start dev stack (Postgres + LiveKit) | `docker compose --env-file .env -f infrastructure/docker-compose.yml up -d` |
| Stop dev stack | `docker compose --env-file .env -f infrastructure/docker-compose.yml down` |
| Postgres logs | `docker compose --env-file .env -f infrastructure/docker-compose.yml logs -f postgres` |
| LiveKit logs | `docker compose --env-file .env -f infrastructure/docker-compose.yml logs -f livekit` |
| Run the API | `cargo run -p vimto-api` |
| Check liveness | `curl http://127.0.0.1:8080/healthz` |
| Check readiness | `curl http://127.0.0.1:8080/readyz` |
| Install frontend deps | `pnpm --dir apps/desktop install` |
| Run frontend in browser (Vite, port 1420) | `pnpm --dir apps/desktop dev` |
| Run frontend in Tauri shell | `pnpm --dir apps/desktop tauri dev` |
| Frontend typecheck | `pnpm --dir apps/desktop typecheck` (`tsc --noEmit`) |
| Frontend production build | `pnpm --dir apps/desktop build` (`tsc --noEmit && vite build`) |
| Format check | `cargo fmt --all --check` |
| Lint (CI-strict) | `cargo clippy --workspace --all-targets -- -D warnings` |
| Tests | `cargo test --workspace` (Postgres must be running and `DATABASE_URL` set — see §6) |
| Build | `cargo build --workspace` |
| Check Tauri shell | `cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml` |
| Hosted web build (cookie sessions) | `$env:VITE_API_URL='https://api.vimto.duckdns.org'; $env:VITE_WEB_COOKIE_SESSIONS='true'; pnpm --dir apps/desktop build` (bash: `VITE_API_URL=… VITE_WEB_COOKIE_SESSIONS=true pnpm --dir apps/desktop build`) |

Frontend CI runs `pnpm install --frozen-lockfile`, `pnpm typecheck`, and `pnpm build` inside `apps/desktop`.

**Hosted web mode.** The live web app is a static build of `apps/desktop` with `VITE_API_URL=https://api.vimto.duckdns.org` and `VITE_WEB_COOKIE_SESSIONS=true`, served at `https://vimto.duckdns.org`; the hosted API runs with `VIMTO_WEB_SESSION_COOKIES=true` and `https://vimto.duckdns.org` in `VIMTO_CORS_ORIGINS`. In this mode every API fetch sends credentials, the refresh token lives only in the server's `HttpOnly` cookie (startup restore calls `POST /v1/auth/refresh` with `{}`; a `401` triggers a single-flight cookie refresh and retry; logout sends `{}`), and the UI note reads "This session is kept by a secure HttpOnly cookie in this browser." With the flag off (plain `pnpm dev` / local Tauri builds) nothing changes: Tauri uses the OS keyring, and the browser preview keeps the refresh token in memory only. Verified on the hosted site with a headless-Edge clean-profile run: first visit shows a quiet Login; register → auto login with the `vimto_refresh` cookie; **reload stays signed in** via a silent 200 refresh with no Login flash; a second tab is signed in; creating a community and sending a message work after reload; a synthetic 401 triggers one cookie refresh + retry; logout → 204 + clearing cookie and reload stays signed out; WS ticket + `wss` → `ready`; `document.cookie` is empty; 0 console errors. Hosted deployment details, verification, and limitations are in [`docs/reports/hosted-deployment.md`](reports/hosted-deployment.md), [`infrastructure/README.md`](../infrastructure/README.md), and [ARCHITECTURE.md §9](ARCHITECTURE.md#9-deployment-topology-dev-stack-live-hosted-deployment-on-38867892-clean-vps-caddy-templates-for-phase-8). The deployed build is the **Modern Cordial + PWA + Web Push** build (`index-D1KPMAxS.js` 1,108,694 B, `index-BIi9GItU.css` 109,660 B, Instrument Sans 30,092 B, JetBrains Mono 40,404 B, `sw.js` 7,219 B with `BUILD_ID = 276c8fea6659` and push/notificationclick handlers, `manifest.webmanifest` 716 B, Meet V `icons/*` + `favicon.ico`; old bundles 404), and host nginx was hardened and PWA-configured (query-masked per-site logs, no SPA catch-all, `/sw.js` no-store + `Service-Worker-Allowed: /`, manifest no-cache + `application/manifest+json`) — see [modern-cordial-redesign.md](reports/modern-cordial-redesign.md) and [pwa.md](reports/pwa.md). The hosted build emits `dist/sw.js` (template `public/sw.js`; the build-only Vite plugin in `vite.config.ts` injects a content-hashed precache list and `BUILD_ID`), `manifest.webmanifest`, and `icons/`. Only production web builds register a service worker (`import.meta.env.PROD && !isTauriRuntime()`); `pnpm dev` and Tauri never do. Local PWA suite 15/15 + install UI 8/8, hosted live HTTPS E2E 22/22 (manifest, SW scope `/`, cache only shell entries — no `/v1/`, `/internal/`, cross-origin, or `/sw.js`; CDP offline reload + fresh navigation rendered cached shell with both fonts and recovered online; iOS hint show/dismiss/standalone-hidden; zero console errors). Real-device checks remain: iPhone Safari Share → Add to Home Screen → standalone launch → sign-in cookie persistence → airplane relaunch, and a genuine Chrome/Android install prompt (the live test used synthetic `beforeinstallprompt`). **Web Push call-ring is now implemented/deployed** (VAPID env server-side; migration `…0006_create_web_push_subscriptions.sql`; `GET /v1/push/config` + `POST/DELETE /v1/push/subscriptions`; SW `push`/`notificationclick`; Profile **Call notifications** / switcher quick item; `/?call=&from=&video=` seeds the incoming ring). Current hosted web build is `index-D1KPMAxS.js` / `index-BIi9GItU.css` / `sw.js` (7,219 B, `BUILD_ID = 276c8fea6659`, listeners `install/activate/fetch/push/notificationclick`); old bundles return 404. Verification: backend 227 tests (212 + 1 config + 6 push unit + 8 push integration), SW sandbox 8/8, mocked UI/CDP 26/26, builds/typecheck pass; live API checks confirmed config enabled + 87-char key, subscribe/upsert/validate/delete and temp-user cleanup. Real-device push delivery (iPhone iOS 16.4+ installed PWA / Android / desktop Chrome background/closed) remains unverified; only call-ring pushes exist (no message/friend pushes or notification action buttons), a notification tap still requires Accept within the 30 s ring window, and visible app windows suppress the OS notification. See [web-push.md](reports/web-push.md).

After registering a local account, you can exercise the API with `curl` — e.g. `POST /v1/auth/register`, `POST /v1/auth/login`, `GET /v1/users/me`, `POST /v1/communities`, `POST /v1/channels/{id}/messages`, `POST /v1/friends/requests`, `POST /v1/channels/{id}/voice/join`, `POST /v1/calls`; see [PROTOCOL.md](PROTOCOL.md) (§4 auth, §5 REST, §6 WebSocket) for request/response shapes. The desktop UI (`pnpm --dir apps/desktop dev` or `tauri dev`) covers invite-code auth (Sign In / Create Account tabs, Registration code on Create Account) and session restore, the Modern Cordial community workspace (single 256 px sidebar + centered stream), the chat stream (send/edit/delete, unread markers, typing), the Friends view (sidebar filters People / Online / Requests / Blocked, add-by-username card, search, presence, **Call** / **Video call** buttons), profile dialog, sign-out, **voice channels** (Join voice / Switch here — the microphone is requested only after that click — Mute, Deafen, Leave voice, the roster-first ON AIR view and sidebar On Air card, compact mini-bar), and **1:1 calls** (incoming Accept/Decline ring, outgoing "Calling…" with Cancel, active voice/video overlay with remote video, camera-off placeholder, muted mirrored self-view PiP, timer, Mute/Camera toggles, End call; reconnecting/ended/error states; toasts for declined/cancelled/timeout/ended). Starting or accepting a call leaves an active voice channel first and disables voice Join/Switch with "Finish your call first." while a call is active or ringing.

**Local voice testing.** `POST /v1/channels/{id}/voice/join` returns the dev LiveKit URL (`ws://127.0.0.1:7880`) and a signed token; in the app, open a voice channel and click **Join voice** / **Switch here** — the microphone is requested only after that click, and real audio needs a microphone and speakers (real audio on the hosted deployment was exercised by the owner + friend live test on real devices; the repo's automated checks use fake media). The dev LiveKit config **enables the webhook by default** (`webhook.api_key: devkey`, `urls: ["http://host.docker.internal:8080/internal/livekit/webhook"]` in `infrastructure/livekit/livekit.dev.yaml`), so room events reach the host-run API and populate the in-memory participant list and `voice.state.updated`; the dev `livekit` service declares `extra_hosts: ["host.docker.internal:host-gateway"]` so the same name resolves on Linux Docker Engine as well as Docker Desktop. To disable webhook delivery, remove or comment the `webhook:` block in `livekit.dev.yaml` and recreate LiveKit (`docker compose --env-file .env -f infrastructure/docker-compose.yml up -d --force-recreate livekit`). Note: the dev infra check did not separately observe dev-container webhook delivery (container healthy, host API reachable from the container), and the automated voice/call UI checks used fake media flags; the owner + friend live test on the hosted deployment (real devices) exercised real media end-to-end.

**Local call testing.** Open **Friends**, find an accepted friend, and click **Call** or **Video call** (or use `POST /v1/calls` directly); the callee sees an incoming ring with Accept / Decline. Microphone and camera are requested only after starting or accepting a call — never while merely ringing. Mic denial shows an error overlay (Try again / End call); camera denial continues audio-only with a notice. The automated calls E2E (32/32 + 7/7 exclusivity + 5/5 camera-denied + 3/3 mic-denied) ran in headless Edge with fake-media flags against the real API and real dev LiveKit; the owner + friend live test on the hosted deployment (real devices) completed end-to-end with real media, while physical Android/Tauri devices remain unverified. The `livekit-client` bundle (~1 MB) triggers Vite's chunk-size warning; that is expected until code-splitting is added.

**Local audio device selection.** Voice channels and 1:1 calls support microphone/speaker choices (frontend-only; no backend/API changes): open **Profile → Voice & video devices** (or the **Audio devices** popover in an active/reconnecting 1:1 call). Choices are in-memory for the app session (reset on reload; no `localStorage`/`sessionStorage`), apply to future joins via LiveKit `Room` options and immediately to registered active rooms via `room.switchActiveDevice(...)`; device names require clicking **Allow microphone access** (`getUserMedia({audio:true})` → stop all tracks → re-enumerate; never auto-prompts). Speaker selection is gated by LiveKit's `supportsAudioOutputSelection()` (`setSinkId`) and is hidden on Safari/WebKit/iOS with system-route copy; `devicechange` refreshes lists and resets a vanished device to system default without forcing a switch. Files: `src/lib/audioDevices.ts`, `components/AudioDeviceFields.tsx`, `features/shell/AudioDevicesSection.tsx`, `features/calls/CallAudioDevicesControl.tsx`, wired into `useVoice.ts`/`CallsProvider.tsx`. Verification (mocked): module harness 20/20, headless Edge Profile UI 14/14, isolated call-popover harness 9/9; typecheck + default/hosted builds + `node --check dist/sw.js` pass; no new dependencies. **Not verified on real hardware:** actual routing/echo/Bluetooth and integrated mid-call switching against a real live LiveKit room. See [`apps/desktop/README.md`](../apps/desktop/README.md) and [ARCHITECTURE.md §7.6](ARCHITECTURE.md#76-audio-device-selection-implemented--frontend-only). The hosted web was redeployed on 2026-12-22 with `index-D1KPMAxS.js` (1,108,694 B) / `index-BIi9GItU.css` (109,660 B) / `sw.js` build `276c8fea6659`; desktop installers were rebuilt 2026-12-22 ~01:35 local with audio devices + Cordial Tones: MSI 3.05 MiB / NSIS 2.16 MiB (hosted API, no cookie flag; release exe launched for local verification).

**Local Cordial Tones sounds.** In-app sounds are synthesized live with the Web Audio API (`src/lib/sounds.ts`; no audio files/assets, no new deps, zero `localStorage`/`sessionStorage`; frontend-only — no API/DB changes, backend stays 227 tests). Profile → **Sounds** (`features/shell/SoundSettingsSection.tsx`) has a master **Sounds** switch, **Sound volume** 0–100% step 5, category toggles (`Messages & friends`, `Calls`, `Voice room`, `Interface clicks` default off), and **Test sound**; defaults are enabled/60%/messages+calls+voice on/ui off, all in memory and reset on reload. The “Cordial Tones” Option A motif is E5–G5–B5 (warm marimba/glass pluck; no samples). Events cover `message.received`/`message.mention` (client-side `@username` token detection only), `friend.request`/`friend.accepted`, `call.connected`/`ended`/`missed`, `voice.join`/`leave`/participant cues, `ui.toggle`; coalescing budgets 1200/800/300/40 ms; incoming ringtone loops every 2.0 s and outgoing ringback every 2.6 s (250 ms scheduler/0.55 s lookahead, ramp stop, auto-stop on disable). `Workspace` unlocks AudioContext on first pointer/key/touch gesture, plays message cues only for live `message.created` (never own/history/tombstone), and cleans up on unmount/logout; `useFriends`, `CallsProvider` (loops + connected/missed/ended cue guards + call-active suppression + mute/camera clicks) and `useVoice` (join/leave/participant + mute/deafen clicks) wire triggers. Closed-app Web Push uses the OS notification sound. Verification (mocked AudioContext/API/WS): engine Node harness **53/53**, headless Edge CDP **28/28**; `pnpm typecheck` + default/hosted builds + `node --check dist/sw.js` pass; greps clean. **Not verified:** real listening/audible quality or loudness, real LiveKit room voice.join/leave + participant cues, and live active-call `call.connected` (unit/source only). Desktop installers were rebuilt with Cordial Tones on 2026-12-22 (~01:35 local; hosted API, no cookie flag; release exe launched for local verification): MSI 3.05 MiB / NSIS 2.16 MiB. Hosted web was redeployed 2026-12-22 with `index-D1KPMAxS.js` (1,108,694 B) / `index-BIi9GItU.css` (109,660 B) / `sw.js` build `276c8fea6659` (push/notificationclick intact; old bundle 404). See [`apps/desktop/README.md`](../apps/desktop/README.md) and [ARCHITECTURE.md §7.7](ARCHITECTURE.md#77-cordial-tones--client-sound-system-implemented--frontend-only).

`infrastructure/README.md` documents the dev LiveKit setup and the production templates (`docker compose -f infrastructure/docker-compose.prod.yml` — not deployed).

## 5. Database migrations

Migrations live in the root `migrations/` directory. They are **embedded in the API binary** via `sqlx::migrate!("../../migrations")` and **applied automatically at API startup** after the pool connects; if a migration fails, the API exits nonzero. Six migrations exist (Phase 6 added none — voice state is in memory; migration 6 was added for Web Push):
- `migrations/20261221000001_create_auth_tables.sql` — `citext` extension plus `users` and `refresh_tokens`.
- `migrations/20261221000002_refresh_tokens_expires_at_idx.sql` — index `refresh_tokens_expires_at_idx` on `refresh_tokens(expires_at)`, reserved for a future expiry/revocation pruning job (pruning is deferred; there are no background workers).
- `migrations/20261221000003_create_communities_tables.sql` — `communities`, `community_members` (partial unique index: one owner per community), `channels`.
- `migrations/20261221000004_create_messages_tables.sql` — `messages` (index `(channel_id, id DESC)`) and `channel_reads`.
- `migrations/20261221000005_create_friendship_tables.sql` — `friendships` (canonical pair, `UNIQUE (user_a, user_b)`) and `user_blocks`.
- `migrations/20261221000006_create_web_push_subscriptions.sql` — `web_push_subscriptions` (`id` UUIDv7, `user_id` FK CASCADE, `endpoint`, `endpoint_hash` bytea UNIQUE = SHA-256(endpoint), `p256dh`, `auth`, `user_agent`, `created_at`, `updated_at`; index on `user_id`).

`sqlx-cli` remains the tool for authoring new migrations.

### 5.1 Install the SQLx CLI (optional, one-time)

```powershell
cargo install sqlx-cli --no-default-features --features rustls,postgres
```

### 5.2 Create a migration

```powershell
sqlx migrate add <descriptive_name>
```

This creates a timestamped SQL file in `migrations/`. Write the schema change (tables, indexes, constraints) there. Use `sqlx migrate add -r <name>` if you want a paired up/down migration.

### 5.3 Applying migrations

- **Normal path:** start the API (`cargo run -p vimto-api`). Pending embedded migrations are applied automatically; the server refuses to start if a migration fails.
- **Manual/CLI path** (optional, with Postgres running and `DATABASE_URL` set — the CLI also reads the root `.env`):

```powershell
sqlx migrate run
sqlx migrate info    # list applied/pending migrations
```

Phases 1–4 migrations are all applied automatically; later phases add their tables in the phase that owns them — see [ARCHITECTURE.md §4](ARCHITECTURE.md#4-data-model-phases-1-2-and-4-tables-implemented-phase-5-planned).

### 5.4 Rules of thumb

- **Never edit a migration that has already been applied** to a shared database; add a new migration instead.
- Migrations are forward-only in shared environments. Reversible (`-r`) migrations are for local convenience only.
- Runtime SQL lives in the owning domain crate (for example `crates/auth/src/service.rs`), using **runtime SQLx queries** (`query` / `query_as` with bound parameters) — not `query!` macros. Never interpolate user input into SQL strings. Migrations are reviewed like code.
- To rebuild a local database from scratch, remove the dev volume with `docker compose --env-file .env -f infrastructure/docker-compose.yml down -v`, bring Postgres back up, and start the API (or run `sqlx migrate run`). This deletes local data only. The dev database holds the Phase 1–5 tables and rows created by the API and tests.

### 5.5 Offline/compile-time-checked queries (future)

Not in use today: the codebase uses SQLx runtime queries, so no `.sqlx/` offline cache is required to build. If compile-time-checked macros (`query!`, `query_as!`) are adopted later, builds will need either a live `DATABASE_URL` or cached query metadata:

```powershell
cargo sqlx prepare             # would write .sqlx/ metadata for offline builds
cargo sqlx prepare --check     # would verify the cache is current in CI
```

The generated `.sqlx/` directory would then be committed. The CI Postgres service already provides a live database for tests and builds.

## 6. Testing

### 6.1 Layers

| Layer | Where | What it covers |
| --- | --- | --- |
| Unit tests | Domain crates (`crates/*`) and `server/api` modules | Pure logic: validation, password hashing/token rules, config parsing, error mapping, rate limiter, community role rules, ticket store, presence/event bus, message validation/typing coalescing, friendship/block/search rules, voice token claims, webhook parsing/verification, voice state store, call registry state machine, call token claims (mic vs. mic+camera), wire DTOs. No HTTP server or database needed. |
| Integration tests | `server/api/tests/` | Routes, extractors, error mapping, SQL queries, session rotation, permissions, pagination, rate limits, friendship flows, voice join/webhook behavior, 1:1 call flows (ring/accept/decline/cancel/end/timeout, busy, errors, rate limits, WS events), WebSocket flows, and **web session cookies** (`web_sessions.rs`: cookie attributes, `{}` refresh/logout, Origin allowlist checks on cookie paths, body-token precedence, reuse → clearing cookie + family revocation). `health.rs` uses an in-process router with a lazy pool (no database); `auth.rs`, `communities.rs`, `messages.rs`, `friends.rs`, `voice.rs`, `calls.rs`, `ws.rs`, and `web_sessions.rs` run against a real Postgres (local compose or the CI service). |
| Permission tests | Per phase | Negative authorization cases for each phase's acceptance criteria: Phase 1 auth/ownership, Phase 2 communities/channels (non-member 404, role rules, invite rotation/expiry, ownership transfer), Phase 4 messages (author/admin-only edit/delete, non-member rejection, voice-channel rejection), Phase 5 friends/blocks (recipient-only, blocked-either-way, no reverse duplicates), Phase 6 voice (non-member 404, text channel 400, unsigned/forged webhook 401), Phase 7 calls (non-friend/blocked 403, wrong-role 403, state 409, non-participant 404, self-call 400, busy 409). |
| Frontend checks | CI frontend job | Frozen-lockfile install, typecheck, production build. |

### 6.2 Running tests

**Postgres must be running and `DATABASE_URL` must be set (or present in the root `.env`) for the database-backed tests** in `server/api/tests/`. Bring up the dev stack first (the compose command starts Postgres and LiveKit), then run the suite:

```powershell
docker compose --env-file .env -f infrastructure/docker-compose.yml up -d
cargo test --workspace              # all Rust tests (reads DATABASE_URL or the root .env)
cargo test -p vimto-voice -p vimto-auth -p vimto-messaging   # targeted crates
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
```

The DB-backed integration tests run the embedded migrations themselves once per test binary (and load `DATABASE_URL` from the root `.env` if it is not already in the environment), so no manual migration step is required before `cargo test` — only a reachable Postgres. They panic with a clear message if the database cannot be reached. The WebSocket integration tests (`server/api/tests/ws.rs`) connect a real WebSocket client using `tokio-tungstenite` + `futures-util` (dev-dependencies of `vimto-api`) to the in-process router. Voice and call tests do not need a live LiveKit server: webhook handling is exercised with JWTs signed using the test API secret, call tokens are checked by signature/claims, call state lives in the in-memory `CallRegistry`, and LiveKit room deletion is mocked through the `MediaAdmin` trait.

At the current v1 state (through Web Push) the suite is **227 passing tests**: 40 `vimto-api` unit (33 prior incl. 4 cookie/config tests + 1 Web Push config + 6 push unit), 24 `auth` integration, 10 `communities` integration, 11 `friends` integration, 5 `health` integration, 7 `messages` integration, 7 `voice` integration, 12 `calls` integration, 11 `ws` integration, 6 `web_sessions` integration, 8 `push` integration, 25 `vimto-auth` unit, 11 `vimto-common` unit, 9 `vimto-communities` unit, 3 `vimto-messaging` unit, 11 `vimto-presence` unit, 27 `vimto-voice` unit. (The calls, web-sessions, and push suites were run twice with no flakes.)

**Relevant dependencies:** `jsonwebtoken` 9 signs and verifies tokens directly (access JWTs and LiveKit voice/call/webhook JWTs); `livekit-api` 0.12.3 (`services` + `rustls-tls-webpki-roots`, default features off) is used only for the LiveKit admin room-delete call behind `MediaAdmin`; `tokio-tungstenite`/`futures-util` are dev-dependencies for WebSocket tests. Web session cookies added no new dependencies (server: `server/api/src/cookies.rs` + `routes/auth.rs`; client: `src/lib/session-mode.ts`). Web Push adds pure-Rust server crypto/transport crates (`p256 0.13`, `aes-gcm 0.10`, `hkdf 0.12`, `sha2 0.10` for RFC 8291 `aes128gcm` + VAPID ES256; `reqwest 0.13` with `rustls-no-provider`/`http2`, `rustls 0.23` (`ring`), `webpki-roots` — no OpenSSL; the `web-push` crate was rejected for OpenSSL transports); the frontend adds no new dependencies. Frontend: `livekit-client` 2.26.3 powers voice channels and 1:1 calls (`src/lib/voice.ts`, `src/lib/calls-api.ts`, `features/voice/*`, `features/calls/*`; no new dependencies were added for calls) and adds roughly 1 MB to the JS bundle (Vite chunk-size warning; no code-splitting yet).

Guidance:

- Keep domain tests fast and deterministic; inject traits for clocks, RNG, stores, and the rate limiter where behavior depends on time or randomness (token expiry, ring timeouts, tickets, rate-limit windows). Rate limits are configurable on `Config` so tests can override them.
- **Test isolation without cleanup:** integration tests create users/communities with unique names (random suffix) per test so they are parallel-safe, rather than truncating tables; they can run against a shared dev database. Do not assume an empty database; make new tests independent of pre-existing rows.
- Use the in-memory `RateLimiter`/`TicketStore`/`EventBus`/`PresenceStore` implementations in tests; Redis adapters, when added, get their own tests. Presence grace and typing coalescing windows are configurable on `Config` so tests can shorten them.
- HTTP integration tests call `vimto_api::build_app` and exercise the router in-process (e.g., via `tower::ServiceExt::oneshot`), without binding a port; `health.rs` uses a lazy pool pointed at an unreachable port where no database is needed. WebSocket tests (`ws.rs`) bind the built app to an ephemeral local port and drive it with a `tokio-tungstenite` client. DB-backed tests read `DATABASE_URL` from the environment or the root `.env`.
- Do not run the full suite when a targeted crate or test is sufficient during development.

### 6.3 CI

`.github/workflows/ci.yml` runs two jobs on changes:

- **Rust job:** `cargo fmt` check, `cargo clippy` with `-D warnings`, `cargo test`, and `cargo build`, with a PostgreSQL service container available for DB-backed tests/builds.
- **Frontend job:** pnpm install with a frozen lockfile, typecheck, and production build.

CI must stay green on every change. See [ROADMAP.md](ROADMAP.md) for phase acceptance criteria.

## 7. Code conventions

### 7.1 Architecture boundaries (enforced in review)

- **No Axum/HTTP in domain crates.** `crates/*` contain services, SQLx queries, domain errors, and DTOs only. Routers, middleware, extractors, status codes, CORS, and WebSocket handling live in `server/api`.
- **Domain crates never depend on each other.** The dependency graph is `crates/common ← domain crates ← server/api`. Cross-domain authorization (for example, authorizing a voice join against community membership and call eligibility) is orchestrated in `server/api`.
- **`server/api` is the composition root.** It owns `/v1` routes, auth extractors, rate limiting, the WS gateway, the LiveKit webhook endpoint, and mapping domain errors to the JSON error envelope.
- **The frontend never depends on backend internals.** `apps/desktop` talks only HTTP/WS as documented in [PROTOCOL.md](PROTOCOL.md). `apps/desktop/src-tauri` stays excluded from the root Cargo workspace.

### 7.2 Data and identifiers

- **IDs:** UUIDv7 for messages and primary entities (time-ordered, index-friendly); UUIDv4 is acceptable for opaque tokens.
- **SQLx:** use runtime queries (`sqlx::query` / `query_as`) with bound parameters; compile-time `query!` macros are not used yet. SQL lives in the owning domain crate; schema changes go through `migrations/`.
- **Usernames:** stored lowercase in a `citext` unique column (3–32 chars `[a-z0-9_.]`; trimmed + lowercased on registration/login); unique case-insensitively, so casing variants are the same account.
- **Timestamps:** store and transmit in UTC (`timestamptz` in Postgres; RFC 3339 strings on the wire).
- **Messages:** `content` ≤ 4000 characters; deletes are tombstones (`deleted_at`), never hard deletes; deleted content is not served to clients.
- **Friendships:** always stored canonically with `user_a < user_b` and `UNIQUE (user_a, user_b)` so duplicate and reverse requests are impossible.
- **Voice participant state is not persisted.** LiveKit is the source of truth; the in-memory map is fed by verified webhooks.

### 7.3 Errors and API responses

- Use the error envelope `{ "error": { "code": "UPPER_SNAKE_CASE", "message": "..." } }` for every non-2xx REST response.
- Domain crates return typed domain errors; `server/api` maps them to HTTP status + envelope code. Domain crates must not know HTTP status codes.
- Do not leak sensitive details (SQL errors, tokens, internal paths) in `message`.
- Every `/v1/*` response — success and errors — carries `Cache-Control: no-store`; `/healthz` and `/readyz` are left unchanged.
- Oversized request bodies (> 1 MiB) are rejected with `400 BAD_REQUEST`, not `413 Payload Too Large` (pinned by a test).
- PATCH handlers ignore unknown JSON fields and apply only allow-listed fields (no mass assignment). For `PATCH /v1/users/me`: omitted fields are unchanged, explicit `null` clears only `avatar_url` and `bio`, and `"display_name": null` behaves as omitted (unchanged).
- WebSocket frames always use `{ "v": 1, "type": "...", "payload": { ... } }`. Wire types live in `crates/common`; keep [PROTOCOL.md](PROTOCOL.md) in sync when they change.

### 7.4 Security

- **No secrets in Git.** Never commit `.env`, real credentials, API keys, registration codes, JWT secrets, or `LIVEKIT_API_SECRET`. `.env.example` holds clearly fake **dev-only** placeholders (`CHANGE_ME_DEV_CODE`, a placeholder JWT secret, and the LiveKit dev key/secret that matches the committed `infrastructure/livekit/livekit.dev.yaml`) — production must use its own values (`LIVEKIT_URL=wss://livekit.<domain>`, fresh API key, ≥ 32-char secret). `Config`'s `Debug` output redacts secrets; keep it that way.
- **Passwords:** Argon2id only (default params, on `spawn_blocking`; dummy verification for unknown usernames on login). Never log passwords, password hashes, access tokens, refresh tokens, or WS tickets.
- **Access tokens:** HS256 JWT signed with `VIMTO_JWT_SECRET` (≥ 32 bytes), default TTL 900 s (1–3600 range enforced at startup), claims `sub`/`iat`/`exp`/`iss="vimto"`/`jti`/`typ="access"`, leeway 0. Kept in client memory only. Already-issued tokens stay valid until expiry even after logout (residual window ≤ access TTL).
- **Refresh tokens:** 32 random bytes (base64url, no padding); only the SHA-256 hash is stored. TTL default 30 days (1–365 range enforced at startup). Rotate on every use; the replacement inherits `user_agent`; revoke the whole family on reuse and log a `warn!` with `user_id`/`family_id` only. Logout is idempotent, revokes only the caller's presented token (other sessions stay active), and is a no-op for an already-rotated token. Expired/revoked row pruning is deferred (no background workers in Phase 1).
- **Registration codes:** `VIMTO_REGISTRATION_CODE` is required; compare trimmed + uppercased values in constant time. Never log submitted codes.
- **Access tokens never in URLs.** WebSocket auth uses single-use tickets from `POST /v1/auth/ws-ticket` (32 random bytes, only the SHA-256 hash kept in memory, TTL default 60 s / bounds 5–300, max 20 live per user, atomic consume). If an `Origin` header is present on the WS upgrade it must match `VIMTO_CORS_ORIGINS` (ASCII case-insensitive); an absent `Origin` is allowed for native clients/tests.
- **Client storage:** in Tauri, refresh tokens go in OS secure storage (OS keychain via Tauri `keyring` commands), never `localStorage`; the plain browser-dev fallback keeps them in memory only. The hosted web build (`VITE_WEB_COOKIE_SESSIONS=true` + server `VIMTO_WEB_SESSION_COOKIES=true`) keeps the refresh token in an `HttpOnly; Secure; SameSite=Lax` cookie (`vimto_refresh`, `Path=/v1/auth`) that JavaScript never reads — access tokens stay in memory and are sent only as `Authorization: Bearer`.
- **Web session cookies (CSRF/Origin):** cookie-authenticated `POST /v1/auth/refresh` and `/logout` require an `Origin` header present and on the CORS allowlist, else `401` with no state change; CORS uses `allow_credentials(true)` with the explicit origin allowlist (never wildcard). Refresh rotates and re-sets the cookie; any refresh `401` and every successful logout clear it (`Max-Age=0`). A non-empty body `refresh_token` always wins over the cookie (native path, no `Origin` needed). Register, ws-ticket, and non-auth routes never set cookies.
- **Rate-limit keys:** key by the TCP peer IP (`ConnectInfo<SocketAddr>`), never trust `X-Forwarded-For`; include `Retry-After` on every 429 and expose it via CORS. Login buckets record failures only (checked before authentication); register and refresh consume on every request.
- **CORS:** keep `VIMTO_CORS_ORIGINS` an explicit allowlist; credentials are allowed only for listed origins (never wildcard). With `VIMTO_ENV=production` the variable is mandatory (unset/blank fails startup). The hosted API lists the Tauri origins plus `https://vimto.duckdns.org`.
- **Media:** mic/camera acquisition only after explicit user action (Join / call accept). Mute and deafen are client-side state only. Voice tokens are short-lived (default 600 s, range 30–3600), scoped to room `ch:<channel_id>` with microphone-only publish sources, signed with `LIVEKIT_API_SECRET`, and never logged (`VoiceJoinResponse` debug output redacts the token).
- **1:1 calls:** call state is in memory (`CallRegistry`, single-instance; no migration, nothing persisted; a restart drops active calls). Only the callee gets a token, and only after accepting; call tokens are scoped to room `call:<call_id>` with `metadata: {"call_id": …}` and `canPublishSources` `["microphone"]` or `["microphone","camera"]` depending on the `video` flag, TTL `VIMTO_VOICE_TOKEN_TTL_SECS`, never logged (`CallMedia` debug output redacts the token). Participants must be accepted friends with no block either way, and neither participant may already be in a ringing or accepted call. Terminal states (decline, cancel, end, or the `VIMTO_CALL_RING_TIMEOUT_SECS` ring timeout) emit `call.ended` and best-effort delete the LiveKit room; failures never affect the REST response. Desktop call UI: microphone/camera are requested only after the explicit start/accept action (0 `getUserMedia` before Accept while ringing); mic denied shows an error overlay (Try again / End call), camera denied continues audio-only with a notice; starting or accepting a call leaves an active voice channel first and voice Join/Switch is disabled ("Finish your call first.") while a call is active or ringing; Escape declines incoming, cancels outgoing, and never ends an active call.
- **LiveKit webhook:** `POST /internal/livekit/webhook` verifies the HS256 JWT with `LIVEKIT_API_SECRET`, requires `iss` == `LIVEKIT_API_KEY` and a non-expired token, and answers `401 UNAUTHORIZED` otherwise; only rooms named `ch:<uuid>` affect state. Every verified, parseable event returns `200 { "received": true }`. The production webhook URL is served through Caddy under the API domain; in dev the webhook is **enabled by default** in `livekit.dev.yaml` (URL `http://host.docker.internal:8080/internal/livekit/webhook`, `api_key: devkey`) and can be disabled by removing or commenting the `webhook:` block and recreating the `livekit` service.
- **Rate limits:** register, refresh, community join (`join:ip` 10/5 min/IP), WS ticket (`ws_ticket:user` 30/5 min/user), message send (`message_send:user` 60/min/user), friend requests (`friend_request:user` 20/h/user), user search (`user_search:user` 60/min/user), voice join (`voice_join:user` 30/5 min/user), and call creation (`call_create:user` 30/5 min/user) consume a slot on every request; login counts failed attempts only.

### 7.5 Real-time and state

- WebSocket events are best-effort; REST is the source of truth after reconnect. Never make correctness depend on receiving a WS frame.
- In-process state (`RateLimiter`, `EventBus`, `PresenceStore`, `TicketStore`, `VoiceStateStore`, `CallRegistry`) must be accessed through its trait or store abstraction so Redis adapters / external stores can be added without rewriting domain logic. The system is single-instance until those adapters exist. A restart empties the in-memory voice map until new LiveKit webhooks arrive and drops any ringing/accepted calls.

### 7.6 Rust and TypeScript style

- Rust: `rustfmt` formatting, clean `clippy -D warnings`, `thiserror`-style typed errors in crates, no panics on request paths for user-triggerable errors, `tracing` for structured logs.
- TypeScript/React: strict typing, protocol types mirrored from [PROTOCOL.md](PROTOCOL.md), no backend-internal imports, Vite + pnpm.

### 7.7 Documentation and decisions

- Update [PROTOCOL.md](PROTOCOL.md) in the same change as any wire-contract change and [ARCHITECTURE.md](ARCHITECTURE.md) for structural changes.
- Record significant architecture decisions as ADRs in `docs/adr/` (next number `0009`).
- Clearly label planned features as planned; do not document unimplemented behavior as if it were live.

## 8. Repository artifact map (final v1 state: Phases 0–7 complete; hosted deployment live; Modern Cordial redesign + PWA + Web Push + audio device selection + Cordial Tones deployed; clean-VPS templates + web cookie sessions added)

| Path | Purpose |
| --- | --- |
| `README.md` | Project overview, quickstart, documentation index. |
| `context.md` | Single-file agent/contributor quick context (owned by the project lead; may lag the latest phase). |
| `docs/reports/` | Per-phase reports (`phase-1.md`, `phase-2.md`, `phase-3-4.md`, `phase-5.md`, `phase-6.md`, `phase-7.md`, `phase-8.md`), `hosted-deployment.md` (hosted endpoints, cookie sessions, verification, follow-ups), `modern-cordial-redesign.md` (Vimto — Modern Cordial + Meet V redesign, verification, deployed web bundle/installers, nginx hardening), `pwa.md` (installable hosted web PWA on iOS-first: manifest/SW cache policy/install hints, hosted 22/22 verification, limits/follow-ups), and `web-push.md` (call-ring Web Push: migration 0006, VAPID env, endpoints/sender, SW push/notificationclick + call-seed, 227 tests, live API checks, real-device checks pending). |
| `.env.example` | Environment template: dev placeholders for required settings and optional WS/presence/voice/call TTLs, dev LiveKit URL/key/secret (matching `livekit.dev.yaml`), commented `VIMTO_WEB_SESSION_COOKIES`, and commented optional VAPID triple (`VAPID_PUBLIC_KEY` / `VAPID_PRIVATE_KEY` / `VAPID_SUBJECT` — generate a P-256 pair; never commit a private key). |
| `Cargo.toml` | Root Cargo workspace (MIT). |
| `crates/common` | Wire DTOs (users, auth, communities/channels, messages, read state, friends/blocks, voice, calls in `src/call.rs`, Web Push subscription/payload types in `src/push.rs`), authoritative WebSocket protocol types (`protocol.rs`), protocol version. |
| `crates/auth` | Auth domain: validation, Argon2id passwords, HS256 access tokens, refresh-token rotation/family revocation, users/profiles, and social services (`src/social.rs`: friends, requests, blocks, user search, plus `are_friends`/`is_blocked_between` used for call eligibility). |
| `crates/communities` | Community/member/channel services, role rules, invite codes, validation, SQLx queries. |
| `crates/messaging` | Message and read-state services, validation, cursor pagination, typing coalescing helpers. |
| `crates/presence` | In-process `TicketStore`, `PresenceStore`, `EventBus` trait implementations. |
| `crates/voice` | Implemented (Phases 6–7): LiveKit token minting for voice and call rooms (`token.rs`: `call_room_name`, `mint_call_token`), in-memory `VoiceStateStore` (`state.rs`), in-memory `CallRegistry` (`calls.rs`: ringing/accepted state, busy lookup, terminal removal), webhook parsing/verification (`webhook.rs`), `MediaAdmin` trait + `livekit-api` room deletion (`media.rs`). |
| `server/api` | Axum 0.8 binary + library (`vimto-api`): config (incl. `call_ring_timeout`, `web_session_cookies`, optional VAPID triple), error envelope, rate limiter, extractors, `cookies.rs` (hosted web `vimto_refresh` cookie build/parse/clear), `push.rs` (Web Push config, subscription service and VAPID/aes128gcm `HttpPushSender`), `realtime.rs` (presence/fan-out glue, call event publish helpers), `typing.rs`, routes (`/healthz`, `/readyz`, `/v1/*` incl. `/v1/ws`, `/v1/friends/*`, `/v1/blocks`, `/v1/channels/{id}/voice/*`, `/v1/calls*`, `/v1/push/*`, plus `/internal/livekit/webhook`; `routes/{auth,users,social,communities,messages,voice,calls,push,ws}.rs`), tests (`tests/{health,auth,communities,friends,messages,voice,calls,ws,web_sessions,push}.rs`). |
| `infrastructure/docker-compose.yml` | Dev stack: `postgres:17-alpine` (`vimto-dev-postgres`) + `livekit/livekit-server:v1.14.1` (`vimto-dev-livekit`, config `infrastructure/livekit/livekit.dev.yaml`, loopback ports 7880/tcp, 7881/tcp, 50000–50100/udp, `extra_hosts: host.docker.internal:host-gateway`; webhook enabled by default → `http://host.docker.internal:8080/internal/livekit/webhook`). |
| `infrastructure/docker-compose.prod.yml`, `infrastructure/docker/api.Dockerfile`, `infrastructure/caddy/Caddyfile`, `infrastructure/livekit/livekit.yaml`, `.dockerignore` | Production templates (Phase 8): `api`, `postgres`, `livekit`, `caddy`, `backup` services; optional tuning envs pass through to `api`; validated locally only — **not deployed/verified on a VPS** (see `infrastructure/README.md` and `docs/reports/phase-8.md`). |
| `scripts/backup-postgres.sh`, `scripts/restore-postgres.sh` | Backup/restore scripts for the production backup service (syntax-checked; not executed yet). |
| `migrations/` | SQLx migrations, embedded and applied at API startup: `…0001` auth tables, `…0002` `refresh_tokens(expires_at)` index, `…0003` communities/members/channels, `…0004` messages/channel_reads, `…0005` friendships/user_blocks, `…0006` `web_push_subscriptions` (Web Push endpoint hash/keys, user index). |
| `apps/desktop` | Tauri 2 + React + TypeScript client using **Vimto — Modern Cordial** (Instrument Sans + JetBrains Mono self-hosted OFL woff2 in `src/assets/fonts/`; **Meet V** mark in `src/components/LogoMark.tsx`; single 256 px sidebar in `features/communities/WorkspaceSidebar.tsx` + centered stream; no server rail/right member column): auth card with segmented **Sign In | Create Account** tabs and **Registration code** on Create Account, invite-code registration, session restore via refresh token in the OS keychain (Tauri `keyring`; service `com.vimto.desktop`, account `vimto-refresh-token`), community workspace + settings tabs, chat stream (`features/chat/*`), realtime provider + presence + connection status (`features/realtime/*`, `lib/realtime.ts`), Friends view (`features/friends/*`: sidebar filters People / Online / Requests / Blocked, add-by-username card, debounced search, Voice/Video/Remove rows), profile dialog, sign-out, health colophon, and the roster-first voice UI (`features/voice/*`, `src/lib/voice.ts`, `src/styles/voice.css`; `livekit-client` 2.26.3): explicit Join voice / Switch here (mic only after the click), Mute, Deafen, Leave voice, ON AIR view + sidebar On Air card, circular avatars/speaking rings, compact mini-bar, live roster merging LiveKit with server state; and the call UI (`features/calls/*`, `src/lib/calls-api.ts`, `src/styles/calls.css`): Call / Video call on accepted friends, incoming Accept/Decline ring, outgoing "Calling…" with Cancel, active voice/video overlay on the dark stage (remote video, camera-off placeholder, muted mirrored self-view PiP, timer, Mute/Camera toggles, carmine End Call), reconnecting/ended/error states, toasts, consent-only mic/camera, and voice-channel exclusivity. Also builds as the hosted web app with `VITE_WEB_COOKIE_SESSIONS=true` (`src/lib/session-mode.ts`, `SessionPersistenceNote.tsx`): `credentials: 'include'`, `{}` refresh/logout, no JS refresh token, note "This session is kept by a secure HttpOnly cookie in this browser."; ignored inside Tauri. `.env.example` inside `apps/desktop` documents `VITE_WEB_COOKIE_SESSIONS`. Hosted-web PWA: `public/manifest.webmanifest`, `public/sw.js` template + build-only `vite.config.ts` plugin injecting the content-hashed precache list and `BUILD_ID` into `dist/sw.js`, `public/icons/*` (Meet V 192/512/maskable/apple-touch), `src/lib/pwa.ts` (`initPwa`/`registerServiceWorker`, production web only — never dev or Tauri), `src/components/PwaInstallHint.tsx` (Chrome **Install app** menu item + iOS Safari **Add to Home Screen** note; in-memory only). Legacy Cordial Press components (`CordialMotifs`, `CommunityPlate`, `UnreadDropMarker`, `CommunityRail`, `ChannelSidebar`) and the Fraunces/Azeret Mono fonts were deleted; app icon + Tauri icon set + web `favicon.ico` regenerated with Meet V. See [modern-cordial-redesign.md](reports/modern-cordial-redesign.md) and [pwa.md](reports/pwa.md). Web Push call-ring: `src/lib/push.ts` (config/subscribe/unsubscribe, auto-sync, logout detach, status store), `CallNotificationsRow` in Profile + quick enable/disable item in switcher menu/compact sheet, `public/sw.js` `push`/`notificationclick` handlers, and `CallsProvider` URL seed from `/?call=<uuid>&from=<uuid>&video=0|1` (clears query via `history.replaceState`; no mic/camera before Accept). See [web-push.md](reports/web-push.md). Audio device selection: `src/lib/audioDevices.ts` (in-memory mic/speaker prefs, enumerate/filter/fallback labels, explicit label permission, `buildAudioRoomOptions`, `registerActiveAudioRoom` → `switchActiveDevice`), `src/components/AudioDeviceFields.tsx`, `src/features/shell/AudioDevicesSection.tsx` (Profile → **Voice & video devices**), `src/features/calls/CallAudioDevicesControl.tsx` (in-call **Audio devices** popover), wired into `features/voice/useVoice.ts`, `features/calls/CallsProvider.tsx`, `ProfileDialog.tsx`, `CallOverlay.tsx`, `Icon.tsx` (`sliders-horizontal`), `styles/shell.css`, `styles/calls.css`; no new dependencies, zero storage; speaker gated by `supportsAudioOutputSelection()`. Frontend-only — no backend/API/DB changes. Cordial Tones sounds: `src/lib/sounds.ts` (Web Audio synth engine, in-memory `SoundSettings`, unlock/preview/loops/suppression, events + coalescing), `src/features/shell/SoundSettingsSection.tsx` (Profile → **Sounds**: switch, volume slider, category checkboxes, Test sound), wired into `Workspace.tsx` (message/mention cues + cleanup), `friends/useFriends.ts`, `features/calls/CallsProvider.tsx` (call-active suppression, loops, connected/missed/ended guards, mute/camera clicks), `features/voice/useVoice.ts`; no audio assets, no new dependencies, zero storage; frontend-only — backend stays 227 tests. |
| `apps/desktop/README.md` | Frontend guide; includes the PWA section (install paths, app-shell cache policy, limits, verification), **Call notifications (Web Push, hosted PWA)** section, **Microphone & speaker selection (voice channels & calls)** section, and **Sounds — Cordial Tones** section. |
| `.github/workflows/ci.yml` | Rust and frontend CI (tests + builds). |
| `.github/workflows/docker-publish.yml` | Builds and pushes the API image `ghcr.io/samueldaone007/vimto-api:latest` (plus a commit-SHA tag); pulled by the hosted server. |
| `docs/` | Architecture, protocol, development, roadmap, ADRs, reports, and UX/design docs (`docs/design/`, owned by the design track). |
