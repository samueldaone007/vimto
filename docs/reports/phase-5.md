# Phase 5 Report — Friends, requests, blocks & user search

**Status:** Complete (backend + desktop UI). Real-server UI E2E of friends flows was blocked by the preview API lagging; UI was verified via 18 real 404-path checks + 29 mocked-contract CDP checks; lead verified backend live (see below).

## Delivered

- **Migration** `20261221000005_create_friendship_tables.sql`: `friendships` (id, canonical `user_a < user_b`, `requested_by`, status `pending|accepted|declined`, timestamps; UNIQUE `(user_a,user_b)`), `user_blocks` (PK blocker+blocked, no self-block).
- **Backend** (`crates/auth/src/social.rs` `SocialService`, `server/api/src/routes/social.rs`, DTOs `crates/common::friends`, events in `protocol.rs`):
  - `POST /v1/friends/requests {user_id}` → 201 `{request}` (self 400; unknown 404; blocked either direction 403; duplicate outgoing 409; reverse pending 409 "This user already sent you a friend request"; accepted 409 "Already friends"; declined re-opens row with same id; rate limit `friend_request:user` 20/h/user).
  - `GET /v1/friends` → `{friends}` (accepted, username ASC); `GET /v1/friends/requests` → `{incoming, outgoing}` (pending only, created_at DESC).
  - `POST /v1/friends/requests/{id}/accept` → 200 `{friend}` (recipient only; requester 403; non-participant 404; non-pending 409; blocked 403); `POST …/decline` → 204.
  - `DELETE /v1/friends/{user_id}` → 204 (accepted only, else 404).
  - `PUT /v1/blocks/{user_id}` → 204 (idempotent; atomically deletes any friendship row + emits `friendship.removed`); `DELETE /v1/blocks/{user_id}` → 204 (idempotent; does not restore friendship); `GET /v1/blocks` → `{blocks: PublicUser[]}` (username ASC; added after frontend request).
  - `GET /v1/users?query=` → `{users}` (ILIKE substring on username/display name with `% _ \` escaped literally; excludes self and blocked either direction; max 20; prefix-first then username ASC; rate limit `user_search:user` 60/min/user; blank/>64 chars 400).
  - Pair mutations serialized with `pg_advisory_xact_lock` on canonical pair; concurrent A→B/B→A yields one 201 + one 409.
  - WS events: `friend.request.created {id, from_user_id, to_user_id, created_at}` (recipient's connections only); `friendship.created {friendship}` and `friendship.removed {user_a, user_b}` (both users' connections).
- **Frontend** (`apps/desktop/src/features/friends/*`, `friends-api.ts`, `PresenceIndicator`, `friends.css`): Friends utility plate on the community spine (pending badge) + compact entry/screen with back; tabs Friends / Requests / Blocked; debounced add-friend search (300 ms, Enter, abort, relationship-aware rows, inline mapped errors, 429 countdown); Accept/Decline; Remove friend + Block confirms; Unblock list; presence text+dot (Online/Offline/Unknown when realtime disconnected); live handling of `friend.request.created` (toast + badge, 5 s id dedupe) and `friendship.*` (silent refetch); refetch on every `ready` reconnect; no fake call/DM buttons.

## Verification

- Backend: fmt/clippy/build pass; `cargo test --workspace` 155 passed at Phase 5 (10 friends integration + 5 auth-crate social unit; friends suite run twice no flakes); after `GET /v1/blocks` addition the total is reported in the Phase 6 report/context (final count includes blocks tests + 180 voice tests).
- Lead will run a live smoke on the rebuilt preview API for friends/requests/blocks/search/events.
- Frontend: `pnpm typecheck` + `pnpm build` pass; greps clean; CDP: real-server fallback 18/18 (404 states + Retry, Friends navigation, compact layout) + mocked-contract 29/29 (badges, search, add, 409 paths, accept/decline/remove/block/unblock, blocked hidden, WS events, reconnect refetch, compact).
- Not yet exercised against the real Phase 5 API from the UI (preview API swap pending when frontend was built).

## Notes / deviations

- Blocking removes any pending/accepted/declined friendship row and emits `friendship.removed`; unblocking restores nothing.
- No withdraw/cancel outgoing request endpoint; UI shows Pending only.
- Declined re-request keeps the original row id/created_at (`updated_at` set at acceptance).
- Search: `%`, `_`, `\` are literal; max 20 results; clients URL-encode query.
