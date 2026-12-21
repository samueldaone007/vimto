# Vimto — Agent Context (read this first)

Single-file handoff so agents don't re-read the tree. Deep docs live in `docs/`; read only the specific file you need.

## Product
Private Discord alternative for a friend group (5–10 users at launch). "Private communication, without the bloat."
Clients: Windows PC (Tauri 2) + **hosted web app** (`https://vimto.duckdns.org`); Android via Tauri 2 mobile still deferred (WebRTC spike). No iOS/Linux desktop in v1.

## Live deployment (38.86.78.92, Ubuntu 24.04 — host nginx, no Caddy)
- Public repo **https://github.com/samueldaone007/vimto** (main); GH Actions: `ci.yml` (rust + frontend jobs) and `docker-publish.yml` → `ghcr.io/samueldaone007/vimto-api:latest` (public package).
- Web: **https://vimto.duckdns.org** (static build at `/srv/vimto/web`, nginx + Let's Encrypt cert `vimto-web`).
- API: **https://api.vimto.duckdns.org** → `127.0.0.1:8080` (container `vimto-api`, image from GHCR, `read_only`, production env, migrations auto-run) — cert `vimto`.
- LiveKit: **wss://livekit.vimto.duckdns.org** → `127.0.0.1:7880`; media ports `7881/tcp`, **`3479/udp`** (built-in TURN; `3478/udp` belongs to co-hosted NetBird), `50000–50100/udp`; `node_ip 38.86.78.92`; webhook → internal `http://api:8080/internal/livekit/webhook`.
- Server layout `/srv/vimto/` (`infrastructure/docker-compose.yml` = api/postgres/livekit/backup, image from GHCR, not built on server; `infrastructure/backups/` daily dumps; `.env` chmod 600 with generated secrets + registration code — never commit; server-side host-nginx files are NOT yet a repo template). NetBird (`/root/docker-compose.yml`) restored and co-hosted.
- VPS constraints: 1 CPU, ~1.9 GB RAM, ~2 GB free disk. Do not build Rust on it — push → GH Actions builds the image → server `docker compose pull api && up -d api`.
- Hosted web sessions: cookie mode (`VIMTO_WEB_SESSION_COOKIES=true` + web built with `VITE_WEB_COOKIE_SESSIONS=true`) — HttpOnly `vimto_refresh` refresh cookie. Tauri keeps Windows Credential Manager + body-token flow.
- Verified live: hosted browser reload E2E (cookie session persists, logout clears, WS `ready`) and **owner + friend live test on the hosted deployment (real devices/networks) passed**.
- Known hosted caveats: rate-limit IP buckets key on the TCP peer (nginx → `127.0.0.1`), so per-IP limits are shared across users (per-user/per-username buckets fine); host-nginx deploy files not committed as a repo template; backup restore drill + 20-VU load test not run.

## Stack (actual versions)
- Rust 1.98 / edition 2024, tokio 1, axum 0.8, sqlx 0.8 (runtime queries — no `query!` macros), tower-http 0.6, thiserror 2, chrono 0.4, uuid v4+v7, jsonwebtoken 9, argon2 0.5, livekit-api 0.12.3 (admin room delete only; media tokens are manual HS256), tokio-tungstenite 0.29 (dev).
- Frontend: `apps/desktop` — Tauri 2.13, React 19.3, TypeScript 7.1, Vite 8.4, pnpm 12, `livekit-client` 2.26.3; fonts **Instrument Sans** + **JetBrains Mono** (bundled variable woff2 + OFL; Fraunces/Azeret removed). `src-tauri` excluded from root Cargo workspace via its own `[workspace]`.
- Docs: `docs/{ARCHITECTURE,PROTOCOL,DEVELOPMENT,ROADMAP}.md`, `docs/adr/0001–0008`, `docs/design/{BRAND,DESIGN_TOKENS,UX_SPEC,COMPONENTS,WIREFRAMES}.md`, `docs/reports/phase-*.md`.

## Locked decisions
- Modular monolith. Domain crates (`crates/{common,auth,messaging,presence,communities,voice}`) contain NO Axum/HTTP. `server/api` is composition root. common ← domain crates ← server/api; domain crates never depend on each other.
- Postgres 17; 5 migrations (`migrations/20261221000001..0005_*.sql`), embedded migrator runs at API startup. UUIDv7 IDs. Roles owner/admin/member. Invite-code-only registration (`VIMTO_REGISTRATION_CODE`). Message delete = tombstone (content cleared in DB, `content: null` in API).
- Auth: Argon2id; HS256 access JWT ~15 min; opaque 32-byte refresh token SHA-256-stored, rotated each use, `family_id` revoked on reuse, `pg_advisory_xact_lock` serialized. Storage: Tauri OS keyring (`com.vimto.desktop` / `vimto-refresh-token`); hosted web = HttpOnly cookie; dev browser = memory-only. Never localStorage.
- WS: single-use 60 s tickets (`POST /v1/auth/ws-ticket`), `GET /v1/ws?ticket=…` (Origin allowlist if present); presence 30 s grace; heartbeat 25 s ping / 75 s idle; bus 1024 (lag → socket closes, client reconnects for fresh `ready`); WS = best-effort, REST source of truth.
- Media: LiveKit self-hosted; rooms `ch:<channel_id>` (voice) and `call:<call_id>` (1:1 calls); tokens TTL 600 s; voice grants `canPublishSources ["microphone"]`, video calls `["microphone","camera"]`; in-memory voice/call state; `POST /internal/livekit/webhook` verified by LiveKit JWT; deleting voice channel best-effort deletes room.
- In-process rate limiter, presence, event bus, ticket store, call registry behind traits (single-instance; Redis later). No microservices, no Redis.
- Design: **Vimto — Modern Cordial** (`docs/design/BRAND.md` + `DESIGN_TOKENS.md` authoritative; approved from a Google Stitch export): Radix sand/charcoal dark (`#111110`→`#191918`→`#1E1E1C`→`#262624`→`#31312E`, hairline `#2E2E2B`) + carmine `#C82838` fill / `#FFB3B1` dark text accent; full light theme; **Instrument Sans** UI + **JetBrains Mono** meta only (no serif); **Meet V** logo (rounded tile + two round-capped strokes forming V: cream left + `#E5484D` carmine right on dark; `Vimto` wordmark Instrument Sans 800, no dot/droplet — deliberately no drink cues); radii 4/6/8/12/16/24/full, flat container stepping + hairlines, control borders `#7C7B74`/`#8D8D86`, dark focus `#FFB3B1`; **single 256px sidebar** (community switcher, plain channel rows with carmine dots, On Air card, footer user+wordmark) + centered stream (`max-w-3xl` chat / `max-w-4xl` Friends), Friends sidebar filters; **no server rail, no right member column, no numbered ledger/stamps/seals, no dead Search/attach/emoji controls**; call stage fixed dark. See `docs/reports/modern-cordial-redesign.md`.

## Repo map (highlights)
- `server/api/src`: `main.rs`, `lib.rs` (AppState), `config.rs`, `error.rs`, `extract.rs`, `rate_limit.rs`, `realtime.rs`, `typing.rs`, `cookies.rs`, `routes/{mod,auth,users,communities,messages,social,voice,calls,ws}.rs`; tests `tests/{health,auth,communities,friends,messages,voice,calls,ws,web_sessions}.rs`.
- `crates/{common,auth,communities,messaging,voice,presence}` implemented; `crates/presence` has TicketStore/PresenceStore/EventBus; `crates/voice` has tokens/state/webhook/media/calls.
- `apps/desktop/src`: `lib/{api,auth-api,secure-store,session-mode,realtime,messages-api,friends-api,voice,calls-api}.ts`; `features/{auth,communities,realtime,chat,friends,voice,calls,shell}/`; `styles/{tokens,global,components,auth,shell,workspace,chat,friends,voice,calls}.css`; `src-tauri/src/{lib,main,secure_store}.rs`.
- `infrastructure/`: dev compose (`name: vimto-dev`, Postgres + LiveKit with webhook enabled), `livekit/livekit.dev.yaml`, prod templates (`docker-compose.prod.yml` with Caddy, `docker/api.Dockerfile`, `caddy/Caddyfile`, `livekit/livekit.yaml`), `scripts/{backup,restore}-postgres.sh`.
- `scripts/`: backup/restore helpers. `.env.example` documents all env vars.

## Env vars (root `.env`, gitignored)
- Core: `VIMTO_HOST` (127.0.0.1), `VIMTO_PORT` (8080), `VIMTO_ENV` (development|production), `DATABASE_URL` (required), `POSTGRES_PASSWORD`, `VIMTO_CORS_ORIGINS` (required explicit in production; hosted = Tauri origins + `https://vimto.duckdns.org`).
- Auth: `VIMTO_REGISTRATION_CODE` (required), `VIMTO_JWT_SECRET` (required ≥32), `VIMTO_ACCESS_TOKEN_TTL_SECS` (900; 1–3600), `VIMTO_REFRESH_TOKEN_TTL_DAYS` (30; 1–365), `VIMTO_WEB_SESSION_COOKIES` (optional bool default false; true on hosted web).
- Realtime: `VIMTO_WS_TICKET_TTL_SECS` (60; 5–300), `VIMTO_PRESENCE_GRACE_SECS` (30; 1–300).
- Media: `LIVEKIT_URL`, `LIVEKIT_API_KEY`, `LIVEKIT_API_SECRET` (≥32) required; `VIMTO_VOICE_TOKEN_TTL_SECS` (600; 30–3600), `VIMTO_CALL_RING_TIMEOUT_SECS` (30; 5–120).
- Frontend: `VITE_API_URL` (dev default `http://127.0.0.1:8080`; hosted `https://api.vimto.duckdns.org`), `VITE_WEB_COOKIE_SESSIONS=true` (hosted web build only; ignored inside Tauri).
- Dev values: `VIMTO_REGISTRATION_CODE=VIMTO-DEV-CODE-2026`, `LIVEKIT_URL=ws://127.0.0.1:7880`, `LIVEKIT_API_KEY=devkey`, `LIVEKIT_API_SECRET=vimto_dev_livekit_secret_0123456789abcdef`. Production values only on server.

## API (prefix `/v1`; JSON snake_case; errors `{ "error": { "code", "message" } }`)
- Codes: `BAD_REQUEST|UNAUTHORIZED|FORBIDDEN|NOT_FOUND|CONFLICT|TOO_MANY_REQUESTS|INTERNAL_SERVER_ERROR`. All `/v1/*` responses `Cache-Control: no-store`; 429s carry `Retry-After` (CORS-exposed). CORS now `allow_credentials(true)` with explicit origin list.
- Rate limits (in-process): register 5/h/IP; login 10/5min/IP + 5/5min/username (failures only recorded, success free); refresh 60/5min/IP; join 10/5min/IP; ws-ticket 30/5min/user; message send 60/min/user; friend request 20/h/user; user search 60/min/user; voice join 30/5min/user; call create 30/5min/user (consume-on-request).
- Health: `GET /healthz`, `GET /readyz` (root, not under /v1).
- Auth: register (201 `{user}`), login (200 `{access_token,refresh_token,token_type:"Bearer",expires_in,user}`), refresh, logout (204), `GET/PATCH /users/me`, `GET /users/{id}`, `GET /users?query=`.
  - **Web cookie mode** (`VIMTO_WEB_SESSION_COOKIES=true`): login sets `vimto_refresh=…; HttpOnly; Secure; SameSite=Lax; Path=/v1/auth; Max-Age=<TTL>` (JSON unchanged). Refresh/logout request `refresh_token` is optional (`{}` valid): body token wins (native, no Origin); else cookie token → requires `Origin` in CORS allowlist else 401; rotation re-sets cookie; any refresh 401 clears cookie; logout 204 always clears cookie; no token: enabled → 401 (refresh) / 204 (logout), disabled → 400.
- Communities: CRUD, join by code (8-char alphabet `ABCDEFGHJKMNPQRSTUVWXYZ23456789`, trim+uppercase), rotate invite, members/roles (ownership transfer = PATCH another member `role:"owner"`; owner can't leave; admin kicks members only), channels (text/voice; `general` + `lounge` defaults; ordered text-then-voice, position, created_at, id). Non-member 404, missing role 403; `invite_code` only for owner/admin.
- Messages: `POST/GET /v1/channels/{id}/messages` (`limit` 1–100 default 50, newest-first, `{messages, next_before}`), `PATCH/DELETE /v1/messages/{id}` (author or owner/admin; tombstone), `POST /v1/channels/{id}/read` (forward-only). `Message = {id, channel_id, author_id, author: PublicUser, content|null, created_at, edited_at|null, deleted_at|null}`. Text channel only (400 "Channel is not a text channel").
- Friends: requests send/list/accept/decline, `DELETE /v1/friends/{user_id}`, blocks `PUT/DELETE /v1/blocks/{user_id}` (block removes friendship rows), `GET /v1/blocks` (`{blocks}`), search. Declined request re-opens on re-request; pair mutations serialized.
- Voice: `POST /v1/channels/{id}/voice/join` → `{url, token, room_name:"ch:<id>", expires_at, expires_in}`; `GET /v1/channels/{id}/voice/participants` → `{participants: [{identity, user_id|null, name|null, joined_at}]}`; webhook `POST /internal/livekit/webhook` (200 `{received:true}`, 401 on bad JWT).
- Calls: `POST /v1/calls {callee_id, video}` → 201 `{call, media}`; `/accept` → 200 `{call, media}`; `/decline`, `/cancel`, `/end` → 204. Friends-only/no-block, busy 409s, role 403s, state 409s, terminal removed → 404. Ring timeout 30 s → `call.ended reason=timeout`.
- WS: `POST /v1/auth/ws-ticket` → `{ticket, expires_in:60}`; `GET /v1/ws?ticket=…`. Envelope `{v:1,type,payload}`. `ready = {user, communities:[{community,channels}], online_user_ids, read_state:[ChannelRead], voice_states:[VoiceState]}`. Events: `presence.updated`, `channel.created|updated|deleted`, `community.member.joined|updated|removed`, `community.updated|deleted`, `message.created|updated {message}`, `message.deleted`, `typing.started`, `voice.state.updated`, `friend.request.created`, `friendship.created|removed`, `call.ring|accepted|declined|ended`. Client command `typing.start {channel_id}`. Unknown commands/v ignored.

## Commands
```
docker compose --env-file .env -f infrastructure/docker-compose.yml up -d   # dev Postgres + LiveKit
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace            # DATABASE_URL + Postgres up; 212 tests at final
cargo run -p vimto-api
pnpm --dir apps/desktop typecheck && pnpm --dir apps/desktop build
pnpm --dir apps/desktop dev       # :1420 (default API localhost:8080)
$env:VITE_API_URL='https://api.vimto.duckdns.org'; $env:VITE_WEB_COOKIE_SESSIONS='true'; pnpm --dir apps/desktop build   # hosted web bundle
pnpm --dir apps/desktop tauri dev | tauri build     # native (installers in src-tauri/target/release/bundle/{msi,nsis})
```
Rust commands from repo root. Verification on the server: push to GitHub → wait for "Build API image" → on server `/srv/vimto`: `docker compose --env-file .env -f infrastructure/docker-compose.yml pull api && ... up -d api`; web: scp `apps/desktop/dist/*` → `/srv/vimto/web` then `chmod -R a+rX /srv/vimto/web`.

## Working rules
- Token-aware: narrow ownership per agent; no file edited by two agents at once; reuse existing subagent sessions (they hold context); read this file + only needed docs; grep before reading; check latest upstream docs (docs.rs / official) for APIs.
- Never commit `.env` or secrets. Don't `git commit` unless asked. Don't touch files outside your ownership.
- Scoped verification: fmt/clippy/test/build (Rust), typecheck/build (frontend). Report files changed + exact results + deviations.

## Status / Reports
- **Phases 0–7 complete** (backend + desktop UI, full v1 feature set): auth, Modern Cordial UI, communities/channels, realtime/presence, messaging, friends/blocks, voice channels (LiveKit), 1:1 voice/video calls. **Phase 8**: production templates + runbook AND **live hosted deployment** (web + API + LiveKit on 38.86.78.92) + web session cookies done.
- Tests: **212** passing (`cargo test --workspace`): api unit 33, auth 24, communities 10, friends 11, health 5, messages 7, voice 7, calls 12, ws 11, web_sessions 6, vimto-auth unit 25, vimto-common 11, vimto-communities 9, vimto-messaging 3, vimto-presence 11, vimto-voice 27 (sum 212 + 0-test crates).
- Reports in `docs/reports/`: `phase-1.md`, `phase-2.md`, `phase-3-4.md`, `phase-5.md`, `phase-6.md`, `phase-7.md`, `phase-8.md`, `hosted-deployment.md`, `modern-cordial-redesign.md`, `pwa.md`.
- **PWA (2026-12-21 evening):** hosted web is installable (manifest, Meet V icons 192/512/maskable/apple-touch 180, hand-written `sw.js` with build-injected precache → `vimto-shell-6da32d8121aa`, iOS Add-to-Home-Screen hint + Chrome Install app item). Live hosted build: `index-BtTa4Ivs.js` / `index-BvN-JU-D.css` / `sw.js` (no-store, Service-Worker-Allowed /) / `manifest.webmanifest` (application/manifest+json, no-cache) / `icons/*`; hosted HTTPS E2E 22/22 (SW controls, cache = 11 shell entries only, offline reload + fresh nav show offline restore card with cached fonts). nginx `mime.types` + `vimto-web` updated (backups in `/root/nginx-backups-vimto-20261221/`). Still real-device-check: iPhone Safari install/standalone + cookie persistence, Android Chrome install prompt. PWA does NOT keep calls alive when iOS backgrounds/locks the app (needs Web Push for installed PWAs and/or native Android).
- **Design refresh (2026-12-21 evening):** Cordial Press replaced by **Vimto — Modern Cordial + Meet V logo**; installers rebuilt (`Vimto_0.1.0_x64_en-US.msi` 3.02 MiB / `Vimto_0.1.0_x64-setup.exe` 2.12 MiB); hosted web now serves `index-BtTa4Ivs.js` / `index-BvN-JU-D.css` / `sw.js` (build id `6da32d8121aa`) / `manifest.webmanifest` / `icons/*` / `favicon.ico` (old bundles 404). Host nginx hardened: query-masked per-site logs (`vimto-api/web/livekit.access.log`), no SPA catch-all (unknown paths 404), `/favicon.ico` + `/robots.txt` Disallow + security headers; backups `/root/nginx-backups-vimto-20261221/`; host-nginx config still server-side only.
- Runtime notes: local dev stack (Windows) Postgres + LiveKit + API + Vite may be running; release desktop exe (`apps/desktop/src-tauri/target/release/vimto-desktop.exe`) points to hosted API; installers `Vimto_0.1.0_x64_en-US.msi` / `Vimto_0.1.0_x64-setup.exe` (unsigned).
- **Verified live:** hosted browser reload E2E with cookie sessions, and owner + friend live test on the hosted deployment (real devices/networks).
- **Unverified / needs a human:** physical Android + Tauri Android init; macOS client; native Tauri keyring round-trip by a human (installers built, release window opened); backup restore drill; 20-VU load test; host-nginx deploy files as a repo template; TURN/TLS 443 (disabled; caddy-l4 documented).
- **Deferred hardening:** trusted-proxy client IP + IPv6 `/64` rate-limit keying (behind nginx); refresh-token pruning job; post-logout access-token residual window; oversized body stays 400; no code-splitting yet (~1 MB LiveKit bundle).
