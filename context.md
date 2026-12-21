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
Frontend: `VITE_API_URL` (default `http://127.0.0.1:8080`).

## API (prefix /v1; JSON; snake_case; errors `{ "error": { "code", "message" } }`)
Codes: `BAD_REQUEST|UNAUTHORIZED|FORBIDDEN|NOT_FOUND|CONFLICT|TOO_MANY_REQUESTS|INTERNAL_SERVER_ERROR`. 429 includes `Retry-After` (CORS-exposed). All `/v1/*` responses carry `Cache-Control: no-store`. Rate limits (in-process sliding window): register 5/hour/IP; login 10/5min/IP + 5/5min/username (failures only recorded); refresh 60/5min/IP; community join 10/5min/IP (`join:ip`); ws-ticket 30/5min/user (`ws_ticket:user`); message send 60/min/user (`message_send:user`) — all consume-on-request except login. `PATCH /users/me`: `display_name: null` = unchanged; only `avatar_url`/`bio` clear via null.
- Phase 2 (live): `POST/GET /v1/communities`, `GET/PATCH/DELETE /v1/communities/{id}`, `POST /v1/communities/join` `{invite_code}` (8-char code, trim+uppercase; 404 invalid, 409 already member), `POST /v1/communities/{id}/invite/rotate`, `GET /v1/communities/{id}/members`, `PATCH /v1/communities/{id}/members/{user_id}` `{role}` (owner/admin rules; `role:"owner"` on another member = transfer), `DELETE /v1/communities/{id}/members/{user_id}` (leave/kick), `GET/POST /v1/communities/{id}/channels`, `PATCH/DELETE /v1/channels/{id}`. Create makes caller owner + default channels `general` (text) + `lounge` (voice). Non-member → 404; missing role → 403; `invite_code` in `Community` only for owner/admin. Channel name lowercased `[a-z0-9_-]{1,32}`; channels ordered text-then-voice, position, created_at, id. Owner cannot leave; admin kicks members only; ownership transfer sets old owner admin.
- Phase 3/4 (live backend): `POST /v1/auth/ws-ticket` → `{ticket, expires_in:60}`; `GET /v1/ws?ticket=…` (Origin if present must be in CORS allowlist) → `ready` snapshot `{user, communities:[{community,channels}], online_user_ids, read_state:[ChannelRead]}`; presence with 30 s grace; events: `presence.updated`, `channel.created|updated|deleted`, `community.member.joined|updated|removed`, `community.updated|deleted`, `message.created|updated {message}`, `message.deleted {id,channel_id,deleted_at}`, `typing.started {channel_id,user_id}`; command `typing.start {channel_id}` (coalesced 3 s, sender excluded). Messages: `POST/GET /v1/channels/{id}/messages` (GET `?before=&limit=1..=100`, newest-first, `{messages,next_before}`; send 201 `{message}`), `PATCH/DELETE /v1/messages/{id}` (`{message}`; edit author/admin/owner, tombstoned 409; delete tombstone content=null, idempotent), `POST /v1/channels/{id}/read {last_read_message_id}` → `{read}` forward-only. `Message = {id, channel_id, author_id, author: PublicUser, content|null, created_at, edited_at|null, deleted_at|null}`. Voice channel on message routes → 400 "Channel is not a text channel".
- Phase 0 (live): `GET /healthz` · `GET /readyz`
- Phase 1 (frozen contract): `POST /v1/auth/register` `{username,display_name,password,registration_code}` → 201 `{user}` (403 wrong code, 409 taken) · `POST /v1/auth/login` → 200 `{access_token,refresh_token,token_type:"Bearer",expires_in,user}` · `POST /v1/auth/refresh` `{refresh_token}` → same 200 shape · `POST /v1/auth/logout` (Bearer) `{refresh_token}` → 204 · `GET/PATCH /v1/users/me` → `{user}` (PATCH: display_name?, bio?, avatar_url?; null clears) · `GET /v1/users/{id}` → `{user}`.
- `PublicUser = {id, username, display_name, avatar_url|null, bio|null, created_at}`. Username lowercased 3–32 `[a-z0-9_.]`; password 8–128; display_name 1–64; bio ≤280; avatar_url ≤512 http(s).
- Phase 2+: communities/channels/messages/friends/voice/calls — see `docs/PROTOCOL.md` §5.

## Commands
```
docker compose --env-file .env -f infrastructure/docker-compose.yml up -d   # dev Postgres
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

## Status
- **Phase 0 — done** (commit `af6ba10`).
- **Phase 1 — done** (see `docs/reports/phase-1.md`): auth backend + hardening (78 tests at the time), auth frontend, Cordial Press restyle, docs. Deferred: real Tauri window E2E (`pnpm tauri dev` + keyring), trusted-proxy IP/IPv6 keying, pruning job, post-logout residual window.
- **Phase 2 — DONE (backend + frontend)**: migration `20261221000003_create_communities_tables.sql`; backend in `crates/communities` + `server/api/src/routes/communities.rs`; frontend Cordial Press workspace (`apps/desktop/src/features/communities/**`, committed `1c19909`), 80-check CDP run passed.
- **Phase 3 — backend DONE; frontend in progress** (WS client/presence): `crates/presence` (`TicketStore`, `PresenceStore`, `EventBus`) + `server/api/src/{realtime.rs,routes/ws.rs}` + protocol in `crates/common/src/protocol.rs`; 11 WS integration tests.
- **Phase 4 — backend DONE; frontend in progress** (message ledger UI): migration `20261221000004_create_messages_tables.sql`; `crates/messaging` + `server/api/src/routes/messages.rs`, `typing.rs`. Workspace tests: 140 at Phase 4 backend. Docs reconciled through Phase 4 backend.
- **Phase 5 (friends/blocks/search) — backend in progress** (not yet in running API). Frontend pending.
- Next: Phase 6 voice/LiveKit (real audio needs a human); Phase 7 calls; Phase 8 production configs (no VPS deploy). Reports live in `docs/reports/`.
- Known notes: Android `tauri android init` + WebRTC spike deferred; macOS client not in v1; no real VPS deploy / real mic verification during overnight run.
