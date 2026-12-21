# Vimto — Agent Context (read this first)

Single-file handoff so agents don't re-read the tree. Deep docs live in `docs/`; read only the specific file you need.

## Product
Private Discord alternative for a friend group (5–10 users at launch). "Private communication, without the bloat."
Hosted on Linux VPS. Clients: Windows PC + Android (one React app in Tauri 2). No iOS/Linux desktop in v1.

## Stack (actual versions in repo)
- Rust 1.98 / edition 2024, tokio 1, axum 0.8, sqlx 0.8 (Postgres 17, runtime queries — no `query!` macros yet), tower-http 0.6, thiserror 2, chrono 0.4, uuid v4+v7
- Frontend: `apps/desktop` — Tauri 2.13, React 19.3, TypeScript 7.1, Vite 8.4, pnpm 12 (`pnpm-lock.yaml` committed). `src-tauri` is excluded from the root Cargo workspace via its own `[workspace]`.
- Docs: `docs/ARCHITECTURE.md`, `PROTOCOL.md`, `DEVELOPMENT.md`, `ROADMAP.md`, `docs/adr/0001–0008`, `docs/design/{DESIGN_TOKENS,UX_SPEC,COMPONENTS,WIREFRAMES}.md`

## Locked decisions
- Modular monolith. Domain crates (`crates/{common,auth,messaging,presence,communities,voice}`) contain NO Axum/HTTP. `server/api` is composition root. common ← domain crates ← server/api; domain crates never depend on each other.
- Postgres; UUIDv7 for entities/messages. Roles: owner/admin/member only. Registration: invite-code only (`VIMTO_REGISTRATION_CODE`). Message delete = tombstone (`deleted_at`).
- Auth: Argon2id; HS256 access JWT ~15 min; opaque 32-byte refresh token stored SHA-256-hashed, rotated each use, `family_id` fully revoked on reuse; logout revokes; client keeps refresh token in OS secure storage (Tauri `keyring` commands) — never localStorage.
- WS (Phase 3+): single-use 60 s tickets from `POST /v1/auth/ws-ticket`; `/v1/ws?ticket=…`. WS = best-effort fan-out; REST is source of truth.
- Media (Phase 6+): LiveKit self-hosted, tokens via `livekit-api`; room `ch:{channel_id}` / `call:{call_id}`; built-in TURN (no separate coturn); 7880/tcp only via Caddy at livekit.<domain>, 7881/tcp + 50000–50100/udp direct on firewall.
- Single-instance presence/event bus/rate limiter behind traits (Redis later). No microservices, no Redis now.
- Design: "Cordial Ink" (docs/design/DESIGN_TOKENS.md is authoritative): warm ink/paper neutrals, carmine Cordial red accent (#B02042 dark / #941634 light), vermilion only for destructive, Fraunces display only (bundled woff2), system UI stack. No purple, gradients, glow, glass, emoji icons, raw hex in components.

## Repo map
- `server/api` — Axum binary `vimto-api` + library (`build_app(state, &config)`). Routes in `src/routes/mod.rs`; config/error in `src/{config,error}.rs`; tests in `tests/`.
- `crates/**` — domain crates. `migrations/**` — sqlx migrations (embedded via `sqlx::migrate!("../../migrations")` at startup).
- `apps/desktop/src` — `App.tsx`, `lib/api.ts`, `styles/{tokens,global}.css`, `assets/fonts/`; `src-tauri/` — Rust shell, icons.
- `infrastructure/docker-compose.yml` — dev Postgres only (top-level `name: vimto-dev`, container `vimto-dev-postgres`, `127.0.0.1:5432`, must run with `--env-file .env`). Prod compose = Phase 8.
- `.github/workflows/ci.yml` — rust job (fmt, clippy, test, build + Postgres service) and frontend job (pnpm frozen, typecheck, build).
- `docs/` — architecture/protocol/roadmap/ADRs; `docs/design/` — UI/UX + tokens.

## Env vars (root `.env`, gitignored; `.env.example` committed)
`VIMTO_HOST` (127.0.0.1) · `VIMTO_PORT` (8080) · `VIMTO_ENV` (development|production) · `DATABASE_URL` (required) · `POSTGRES_PASSWORD` (dev compose) · `VIMTO_CORS_ORIGINS` (default `http://localhost:1420,tauri://localhost,https://tauri.localhost,http://tauri.localhost`)
Phase 1 adds: `VIMTO_REGISTRATION_CODE` (required; trimmed+uppercased constant-time compare), `VIMTO_JWT_SECRET` (required, ≥32 chars), optional `VIMTO_ACCESS_TOKEN_TTL_SECS` (900, bounds 1–3600), `VIMTO_REFRESH_TOKEN_TTL_DAYS` (30, bounds 1–365). In production (`VIMTO_ENV=production`) `VIMTO_CORS_ORIGINS` must be set explicitly (dev keeps defaults).
Phase 3 adds (optional): `VIMTO_WS_TICKET_TTL_SECS` (60, bounds 5–300), `VIMTO_PRESENCE_GRACE_SECS` (30, bounds 1–300). Internal defaults: WS ping 25 s / idle timeout 75 s / bus 1024 / 20 live tickets per user / typing coalesce 3 s.
Phase 6 adds (required): `LIVEKIT_URL` (ws:// or wss://, public URL to clients), `LIVEKIT_API_KEY`, `LIVEKIT_API_SECRET` (≥32 chars); optional `VIMTO_VOICE_TOKEN_TTL_SECS` (600, 30–3600, also call tokens), `VIMTO_CALL_RING_TIMEOUT_SECS` (30, 5–120). Dev values: `LIVEKIT_URL=ws://127.0.0.1:7880`, key `devkey`, secret `vimto_dev_livekit_secret_0123456789abcdef` (matches `infrastructure/livekit/livekit.dev.yaml`; dev only).
Frontend: `VITE_API_URL` (default `http://127.0.0.1:8080`).

## API (prefix /v1; JSON; snake_case; errors `{ "error": { "code", "message" } }`)
Codes: `BAD_REQUEST|UNAUTHORIZED|FORBIDDEN|NOT_FOUND|CONFLICT|TOO_MANY_REQUESTS|INTERNAL_SERVER_ERROR`. 429 includes `Retry-After` (CORS-exposed). All `/v1/*` responses carry `Cache-Control: no-store`. Rate limits (in-process sliding window): register 5/hour/IP; login 10/5min/IP + 5/5min/username (failures only recorded); refresh 60/5min/IP; community join 10/5min/IP (`join:ip`); ws-ticket 30/5min/user (`ws_ticket:user`); message send 60/min/user (`message_send:user`); friend request 20/hour/user (`friend_request:user`); user search 60/min/user (`user_search:user`); voice join 30/5min/user (`voice_join:user`); call create 30/5min/user (`call_create:user`) — all consume-on-request except login. `PATCH /users/me`: `display_name: null` = unchanged; only `avatar_url`/`bio` clear via null.
- Phase 2 (live): `POST/GET /v1/communities`, `GET/PATCH/DELETE /v1/communities/{id}`, `POST /v1/communities/join` `{invite_code}` (8-char code, trim+uppercase; 404 invalid, 409 already member), `POST /v1/communities/{id}/invite/rotate`, `GET /v1/communities/{id}/members`, `PATCH /v1/communities/{id}/members/{user_id}` `{role}` (owner/admin rules; `role:"owner"` on another member = transfer), `DELETE /v1/communities/{id}/members/{user_id}` (leave/kick), `GET/POST /v1/communities/{id}/channels`, `PATCH/DELETE /v1/channels/{id}`. Create makes caller owner + default channels `general` (text) + `lounge` (voice). Non-member → 404; missing role → 403; `invite_code` in `Community` only for owner/admin. Channel name lowercased `[a-z0-9_-]{1,32}`; channels ordered text-then-voice, position, created_at, id. Owner cannot leave; admin kicks members only; ownership transfer sets old owner admin.
- Phase 5 (live): `POST /v1/friends/requests {user_id}` (201 `{request}`; 400 self, 404 unknown, 403 blocked, 409 duplicate/reverse/already friends; declined re-opens row), `GET /v1/friends` (`{friends}` username ASC), `GET /v1/friends/requests` (`{incoming, outgoing}`), `POST /v1/friends/requests/{id}/accept` (200 `{friend}`) / `decline` (204), `DELETE /v1/friends/{user_id}` (204), `PUT/DELETE /v1/blocks/{user_id}` (204 idempotent; block removes friendship rows + emits `friendship.removed`), `GET /v1/blocks` (`{blocks}` own blocks username ASC), `GET /v1/users?query=` (`{users}` ≤20, ILIKE literal-escaped, excludes self+blocked, prefix-first). WS: `friend.request.created` (recipient only), `friendship.created {friendship}`, `friendship.removed {user_a, user_b}` (both users).
- Phase 6 (live): `POST /v1/channels/{id}/voice/join` → 200 `{url, token, room_name: "ch:<id>", expires_at, expires_in}` (member + voice channel; mic-only token, grants roomJoin, room, canPublish, canSubscribe, canPublishData, canPublishSources ["microphone"]; text channel → 400 "Channel is not a voice channel"); `GET /v1/channels/{id}/voice/participants` → `{participants: [{identity, user_id|null, name|null, joined_at}]}` from in-memory map; `POST /internal/livekit/webhook` (LiveKit-signed JWT HS256 + iss check; 401 envelope otherwise; handles participant_joined/left, room_finished; 200 `{received:true}`; unknown/`call:` rooms ignored) → WS `voice.state.updated {channel_id, participants}` to community members; `ready.voice_states: [{channel_id, participants}]` (non-empty channels of caller's communities). Deleting a voice channel best-effort deletes LiveKit room `ch:<id>`. Manual HS256 tokens via jsonwebtoken; `livekit-api 0.12.3` only for admin `delete_room` behind `MediaAdmin`.
- Phase 7 (live backend): `POST /v1/calls {callee_id, video}` → 201 `{call, media}` (room `call:<id>`; grants mic only for voice, mic+camera for video; `call.ring` to callee only); `POST /v1/calls/{id}/accept` (callee, ringing) → 200 `{call, media}` (`call.accepted` to both); `/decline` → 204 (`call.declined` then `call.ended reason=declined`); `/cancel` (caller, ringing) → 204 (`call.ended reason=cancelled`); `/end` (either, accepted) → 204 (`call.ended reason=ended`). Ring timeout 30 s → `call.ended reason=timeout` (no-op after accept). Rules: friends-only + no block → 403 "You can only call friends"; self 400; busy 409 ("You are already in a call" / "User is busy"); role 403s ("Only the callee can accept this call", "Only the caller can cancel this call", …); state 409 ("Call is no longer ringing", "Call has not been accepted"); terminal calls removed → 404 "Call not found". `Call = {id, caller_id, callee_id, video, state, created_at, accepted_at}`; `CallMedia = {url, token, room_name, expires_at, expires_in}` (redacted). In-memory `CallRegistry` in `crates/voice`; no migration.
- Phase 3/4 (live backend): `POST /v1/auth/ws-ticket` → `{ticket, expires_in:60}`; `GET /v1/ws?ticket=…` (Origin if present must be in CORS allowlist) → `ready` snapshot `{user, communities:[{community,channels}], online_user_ids, read_state:[ChannelRead]}`; presence with 30 s grace; events: `presence.updated`, `channel.created|updated|deleted`, `community.member.joined|updated|removed`, `community.updated|deleted`, `message.created|updated {message}`, `message.deleted {id,channel_id,deleted_at}`, `typing.started {channel_id,user_id}`; command `typing.start {channel_id}` (coalesced 3 s, sender excluded). Messages: `POST/GET /v1/channels/{id}/messages` (GET `?before=&limit=1..=100`, newest-first, `{messages,next_before}`; send 201 `{message}`), `PATCH/DELETE /v1/messages/{id}` (`{message}`; edit author/admin/owner, tombstoned 409; delete tombstone content=null, idempotent), `POST /v1/channels/{id}/read {last_read_message_id}` → `{read}` forward-only. `Message = {id, channel_id, author_id, author: PublicUser, content|null, created_at, edited_at|null, deleted_at|null}`. Voice channel on message routes → 400 "Channel is not a text channel".
- Phase 0 (live): `GET /healthz` · `GET /readyz`
- Phase 1 (frozen contract): `POST /v1/auth/register` `{username,display_name,password,registration_code}` → 201 `{user}` (403 wrong code, 409 taken) · `POST /v1/auth/login` → 200 `{access_token,refresh_token,token_type:"Bearer",expires_in,user}` · `POST /v1/auth/refresh` `{refresh_token}` → same 200 shape · `POST /v1/auth/logout` (Bearer) `{refresh_token}` → 204 · `GET/PATCH /v1/users/me` → `{user}` (PATCH: display_name?, bio?, avatar_url?; null clears) · `GET /v1/users/{id}` → `{user}`.
- `PublicUser = {id, username, display_name, avatar_url|null, bio|null, created_at}`. Username lowercased 3–32 `[a-z0-9_.]`; password 8–128; display_name 1–64; bio ≤280; avatar_url ≤512 http(s).
- Phase 2+: communities/channels/messages/friends/voice/calls — see `docs/PROTOCOL.md` §5.

## Commands
```
docker compose --env-file .env -f infrastructure/docker-compose.yml up -d   # dev Postgres + LiveKit (:7880, webhook enabled)
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace            # DB tests need DATABASE_URL + Postgres up
cargo run -p vimto-api
pnpm --dir apps/desktop typecheck && pnpm --dir apps/desktop build
pnpm --dir apps/desktop dev       # http://localhost:1420
pnpm --dir apps/desktop tauri dev # native window (compiles)
cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml
```
Run Rust commands from repo root. Don't leave servers/dev processes running.

## Working rules
- Token-aware: give agents a narrow file ownership map; no file may be edited by two agents at once. Reuse existing subagent sessions (they already hold context) instead of spawning fresh ones. Read this file + only the docs you need; use grep before reading whole files. Consult latest upstream docs (docs.rs, official sites) for APIs — runtime is newer than training.
- Never commit `.env` or secrets. Don't `git commit` unless asked. Don't touch files outside your ownership.
- Keep verification scoped: fmt/clippy/test/build for Rust; typecheck/build for frontend. Report files changed + exact verification results + deviations.

## Design (current): "Cordial Press"
`docs/design/BRAND.md` + `DESIGN_TOKENS.md` are authoritative. Five signature moves: the Drop is the tittle in the wordmark `Vımto` (same glyph for unread/seal/icon); stamp controls (1.5 px ink outline + hard zero-blur `--shadow-print-*`, 90 ms press, hover lift); numbered ledger structure (Azeret Mono indices); ledger messages, no bubbles (future); auth/empty states as printed matter (poster leaf + invitation slip, seal + honey measure). Fonts: Fraunces (display) + Azeret Mono (indices/meta) bundled locally with OFL; system UI stack for reading text. No purple/gradients/glow/glass. Depth/motion via `--shadow-print-*`, `--press-*`, `--color-border-ink`, `--color-drop`.

## Design — Cordial Press (current)
`docs/design/BRAND.md` + `DESIGN_TOKENS.md` are authoritative. Key motifs: Drop as the tittle in `Vımto`; stamp controls (1.5 px ink outline + hard zero-blur print shadows, 90 ms press); numbered ledger structure (Azeret Mono indices); ledger messages, no bubbles; auth as printed matter (poster leaf + invitation slip, seal + honey Measure). Fonts: Fraunces (display) + Azeret Mono (indices/meta) bundled locally OFL; system UI stack for reading. No purple/gradients/glow/glass. Stage tokens for call overlay are fixed dark.

## Status
- **Phase 0** — done (`af6ba10`); **Phase 1** — done (Cordial Press restyle; auth + hardening); **Phase 2** — done (communities/channels backend + workspace UI, `1c19909`); **Phases 3–6** — done (realtime/presence, messaging, friends/blocks/search, voice channels + LiveKit dev/prod infra; checkpoint commit `41cd1e1`); **Phase 7** — done (calls backend + desktop voice/video call UI, 202 tests, fake-media LiveKit E2E passed); **Phase 8** — production templates/scripts/runbook complete & locally validated in `infrastructure/` — NOT deployed or verified on a VPS.
- Runtime currently (dev preview): Postgres + dev LiveKit (`vimto-dev-livekit`, webhook enabled by default) + API (`:8080`, Phases 1–7 build) + Vite (`:1420`).
- Reports in `docs/reports/`: `phase-1.md`, `phase-2.md`, `phase-3-4.md`, `phase-5.md`, `phase-6.md`, `phase-7.md`, `phase-8.md`.
- **Unverified / needs a human:** real microphone/camera capture + audible audio quality (fake devices used in headless checks), physical Android build/mic (`tauri android init` + WebRTC spike deferred), real Tauri native window + Windows Credential Manager round-trip, real VPS deploy/DNS/ACME/UDP-TURN paths, backup+restore drill run, LiveKit→API webhook event delivery observed against a real room (config enabled, not yet observed), TURN/TLS on 443 (intentionally disabled; caddy-l4 path documented).
- **Deferred hardening (Phase 8 / later):** trusted-proxy client IP (`X-Forwarded-For` only from configured proxies) + IPv6 `/64` rate-limit keying behind Caddy; refresh-token pruning job; post-logout access-token residual window; oversized body stays 400 (not 413); no code-splitting yet (~1 MB LiveKit bundle).
