# Vimto — Roadmap

Vimto is built in phases. Each phase ships a coherent slice that is testable on its own and leaves the previous phase working. A phase is **complete** only when all of its acceptance criteria are met and CI is green.

**Legend:** ✅ Complete · 🔜 Planned

## Phase overview

| Phase | Name | Status | Primary outcome |
| --- | --- | --- | --- |
| 0 | Foundations | ✅ Complete | Repository, modular-monolith workspace, API skeleton, dev Postgres, frontend shell, CI, docs/ADRs. |
| 1 | Auth & users | 🔜 Planned | Invite-code registration, Argon2id logins, rotating refresh tokens, profiles and `/users/me`, auth rate limits. |
| 2 | Communities & channels | 🔜 Planned | Community and channel CRUD, roles, rotatable invite codes, permission tests. |
| 3 | Real-time core | 🔜 Planned | WebSocket gateway with tickets, in-process event bus, presence, `ready` snapshot. |
| 4 | Messaging | 🔜 Planned | Send/list/edit/tombstone-delete messages, cursor pagination, read state, typing indicator. |
| 5 | Friends & profiles | 🔜 Planned | Friend requests, accept/decline, blocks, real-time friendship events. |
| 6 | Voice channels | 🔜 Planned | Client WebRTC spike, LiveKit container/config, token minting, verified webhooks, participant list, desktop voice UI. |
| 7 | 1:1 calls & video | 🔜 Planned | Call state, WebSocket signaling, ring timeout, video grants over LiveKit. |
| 8 | Production hardening & deploy | 🔜 Planned | Production compose, Caddy, LiveKit public ports, backups + restore drill, monitoring, smoke/load test, runbook. |

---

## Phase 0 — Foundations ✅ Complete

**Delivered**

- Cargo workspace with the modular-monolith layout: `crates/common`, `crates/auth`, `crates/messaging`, `crates/presence`, `crates/communities`, `crates/voice`, and the composition root `server/api` (Axum 0.8, package `vimto-api`).
- Implemented endpoints: `GET /healthz` (liveness, no database) and `GET /readyz` (pings Postgres; `200` ready / `503` unavailable with a `{"status","database"}` body).
- Development Postgres 17 via `infrastructure/docker-compose.yml` (`postgres:17-alpine` on `127.0.0.1:5432`, database/user `vimto`), started with `docker compose --env-file .env -f infrastructure/docker-compose.yml up -d`.
- Root `.env.example` with the Phase 0 variables (`VIMTO_HOST`, `VIMTO_PORT`, `VIMTO_ENV`, `DATABASE_URL`, `POSTGRES_PASSWORD`, `VIMTO_CORS_ORIGINS`).
- Frontend shell in `apps/desktop` (Tauri 2 + React + TypeScript, Vite, pnpm; Vite on port 1420, `VITE_API_URL` default `http://127.0.0.1:8080`).
- CI (`.github/workflows/ci.yml`): Rust job (fmt check, clippy `-D warnings`, tests, build with a Postgres service) and frontend job (frozen-lockfile install, typecheck, build).
- Documentation: `README.md`, architecture, protocol, development guide, roadmap, and ADRs 0001–0008.

**Acceptance criteria**

- [x] Server boots: `cargo run -p vimto-api` starts and serves requests.
- [x] `GET /healthz` returns 200 without touching the database.
- [x] `GET /readyz` returns 200 when Postgres answers and 503 otherwise.
- [x] Development Postgres container starts healthy via the dev compose command.
- [x] CI workflow is green (Rust + frontend jobs).
- [x] `docs/` and ADRs are committed in the repository.

---

## Phase 1 — Auth & users 🔜 Planned

**Scope:** invite-code-only registration using the server-side `VIMTO_REGISTRATION_CODE` (added to `.env.example` as a placeholder in this phase), Argon2id password hashing, short-lived access JWT + opaque rotating refresh tokens with family revocation, `POST /v1/auth/ws-ticket` may land with Phase 3, `/v1/users/me` (GET/PATCH) and `/v1/users/{id}`, case-insensitive `citext` usernames, initial SQLx migrations (`users`, `refresh_tokens`), auth rate limits.

**Acceptance criteria**

- [ ] Register → login → refresh → old refresh token is rejected → logout revokes the session.
- [ ] Duplicate username (including different casing) is rejected.
- [ ] Login is rate-limited.
- [ ] No plaintext tokens (refresh tokens, WS tickets) are stored in the database — only hashes.

---

## Phase 2 — Communities & channels 🔜 Planned

**Scope:** community CRUD, unique rotatable invite codes and join-by-code, membership and roles (`owner`/`admin`/`member`), text and voice channel CRUD, role-based authorization, permission test suite.

**Acceptance criteria**

- [ ] Non-members receive `403` or `404` on community and channel routes.
- [ ] Joining a community with a valid invite code works; rotated/old codes do not.
- [ ] Owner/admin-only mutations (channels, invite rotate, member management, community delete/transfer) are enforced for every route.
- [ ] Deleting a channel removes it from listings.

---

## Phase 3 — Real-time core 🔜 Planned

**Scope:** WebSocket gateway (`GET /v1/ws?ticket=...`) with single-use 60 s tickets from `POST /v1/auth/ws-ticket`, `EventBus`, `PresenceStore`, `TicketStore` behind traits (in-process implementations), `ready` snapshot, presence updates, protocol types finalized in `crates/common`, serverside permission filtering of fan-out.

**Acceptance criteria**

- [ ] Two WS clients connect and each receives a `ready` snapshot.
- [ ] Connect/disconnect emits `presence.updated` within the grace window.
- [ ] Invalid, expired, and reused tickets are rejected at upgrade.
- [ ] Reconnecting replays a fresh `ready` snapshot.

---

## Phase 4 — Messaging 🔜 Planned

**Scope:** send/list/edit/tombstone-delete messages with `POST/GET /v1/channels/{id}/messages`, `PATCH/DELETE /v1/messages/{id}`, cursor pagination (`?before=<uuid>&limit=50`) using the `(channel_id, id DESC)` index, `channel_reads`, typing (`typing.start` → `typing.started`), message WS events.

**Acceptance criteria**

- [ ] A message sent by A appears live for B.
- [ ] Cursor pagination across a channel has no gaps or duplicates.
- [ ] A non-member cannot read or post messages.
- [ ] Only the author or a community admin/owner can edit or delete a message; deletion is a tombstone rendered as "message deleted".

---

## Phase 5 — Friends & profiles 🔜 Planned

**Scope:** friend requests (`GET/POST /v1/friends/requests`, accept/decline), friends list, remove friend, blocks (`PUT/DELETE /v1/blocks/{user_id}`), user search (`GET /v1/users?query=`), canonical `friendships` with `user_a < user_b`, WS events (`friend.request.created`, `friendship.created`, `friendship.removed`), authorization rules used later for DMs/calls.

**Acceptance criteria**

- [ ] Duplicate and reverse friend requests are rejected.
- [ ] A blocked user's call attempt is rejected with `403`.
- [ ] Both sides receive friendship events over WS.

---

## Phase 6 — Voice channels 🔜 Planned

**Scope:** **client WebRTC spike first** (mic/camera in the Tauri shell on Windows and Android, including Tauri Android runtime permissions; Capacitor is the fallback shell), LiveKit container/config, token minting via `livekit-api` (TTL ~10 min, room `ch:{channel_id}`, microphone source, `canPublishSources`), `POST /v1/channels/{id}/voice/join`, `GET /v1/channels/{id}/voice/participants`, JWT-verified `POST /internal/livekit/webhook` updating the in-memory voice map and emitting `voice.state.updated`, channel delete ends the room, desktop voice UI (mic only after explicit Join; mute/deafen client-side).

**Acceptance criteria**

- [ ] The Phase 6 WebRTC spike is signed off (or the Capacitor fallback is adopted) before call UI work starts.
- [ ] Two clients on different networks hear each other in a voice channel.
- [ ] The microphone prompt appears only after the user clicks Join (never on app open).
- [ ] Deleting a voice channel empties its LiveKit room.
- [ ] A test proves the LiveKit webhook signature is verified (forged requests are rejected).

---

## Phase 7 — 1:1 calls & video 🔜 Planned

**Scope:** call state machine in the API, `POST /v1/calls`, accept/decline/cancel, WS signaling (`call.ring`, `call.accepted`, `call.declined`, `call.ended`), ~30 s ring timeout, LiveKit room `call:{call_id}`, callee receives a token only after accepting, camera grant when the video flag is set, busy/blocked/non-friend rejections.

**Acceptance criteria**

- [ ] Caller rings → callee accepts → both join the LiveKit room with video.
- [ ] Decline, cancel, and timeout all emit `call.ended`.
- [ ] Blocked and non-friend callers are rejected.
- [ ] Calling a user who is already in a call is rejected as busy.

---

## Phase 8 — Production hardening & deploy 🔜 Planned

**Scope:** production Docker Compose (`api`, `postgres`, `livekit`, `caddy`), Caddyfile for HTTPS/WSS and `livekit.<domain>`, LiveKit public ports (`7881/tcp`, `50000–50100/udp` direct on the VPS firewall; `7880/tcp` internal behind Caddy), built-in TURN, daily automated offsite backups (`pg_dump`) + tested restore, structured `tracing` and monitoring/alerts, smoke and load testing, deployment runbook.

**Acceptance criteria**

- [ ] Restore-from-backup into a fresh Postgres volume succeeds and is documented.
- [ ] A clean-VPS deployment following the README/runbook works end to end.
- [ ] Container health checks pass (`/healthz`, `/readyz`).
- [ ] A 20-virtual-user smoke test has been run and its p95 latency recorded.
- [ ] No secrets are present in Git.

---

## Next-phase backlog (after v1)

Items intentionally deferred, in rough priority order:

- **Screen sharing** — LiveKit supports it; add publish sources and UI after calls are stable.
- **File sharing / attachments** — deferred schema (`attachments`); needs storage design and limits.
- **Group video** — more than two participants in a video call.
- **Push notifications** — needed for reliable ringing/notifications when the Android app is backgrounded.
- **Redis when needed** — swap the in-process `EventBus`, `PresenceStore`, `TicketStore`, and rate limiter for Redis adapters only when measurements justify scaling beyond one API instance.
- **Deferred schema conveniences** — multi-use/expiring community invites (`community_invites`), reactions.

## Out of scope for v1

- Screen sharing
- File sharing (attachments)
- Group video calls
- Redis / external broker or cache
- Message search
- Push notifications
- Horizontal scaling (multiple API replicas)
- Linux desktop client

## Status reporting

Each phase update should state: phase status, which acceptance criteria are met, any deferred or changed criteria (with an updated ADR if a decision changed), and the next phase's readiness. Keep this file and [PROTOCOL.md](PROTOCOL.md)/[ARCHITECTURE.md](ARCHITECTURE.md) accurate as phases land.
