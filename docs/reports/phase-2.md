# Phase 2 Report — Communities, members, roles & channels

**Status:** Complete (backend + desktop UI).

## Delivered

- **Migration** `20261221000003_create_communities_tables.sql`: `communities`, `community_members` (role `owner|admin|member`, one-owner partial unique index), `channels` (citext name, kind `text|voice`, position, unique name per community).
- **Backend** (`crates/communities`, `server/api/src/routes/communities.rs`, DTOs in `crates/common::community`):
  - `POST/GET /v1/communities`, `GET/PATCH/DELETE /v1/communities/{id}` — creation is atomic: owner membership + default channels `general` (text, 0) and `lounge` (voice, 0).
  - `POST /v1/communities/join` (8-char invite code, trim+uppercase, 404 invalid, 409 already member; rate limit `join:ip` 10/5 min/IP), `POST /v1/communities/{id}/invite/rotate` (old code dies immediately).
  - Members: `GET .../members`, `PATCH .../members/{user_id}` (owner/admin rules; `role:"owner"` on another member = ownership transfer → old owner becomes admin), `DELETE .../members/{user_id}` (self-leave or kick; owner cannot leave).
  - Channels: `GET/POST /v1/communities/{id}/channels`, `PATCH/DELETE /v1/channels/{id}` (owner/admin; names lowercased `[a-z0-9_-]{1,32}`; text-then-voice ordering by position; duplicate → 409).
  - `invite_code` visible only to owner/admin; non-members get 404; members lacking a role get 403; malformed UUID → 400.
- **Frontend** (`apps/desktop/src/features/communities/**`, commit `1c19909`): Cordial Press three-pane workspace (72 px numbered community spine → 240 px channel index → channel masthead/content) and compact single-pane stack for narrow/Android widths; create/join dialogs; community settings (General / Invites / Members / Channels) with the full role matrix, typed-username transfer confirm, typed-name delete confirm, leave/kick, invite Copy + Rotate, channel create/edit/delete; Profile moved to an avatar-menu dialog; toasts, skeletons, error/empty states, accessible dialogs/sheets. Text channels show a "messages arrive in Phase 4" placeholder and voice channels an honest "later phase" placeholder (no fake composer/Join/mic).
- **Docs**: `PROTOCOL.md` §5.3 finalized, `ARCHITECTURE.md`, `ROADMAP.md` (Phase 2 ✅), `README.md`, `DEVELOPMENT.md`, `infrastructure/README.md`, `context.md`.

## Verification

- Backend: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo build` pass; `cargo test --workspace` 100 passed at that point (10 communities integration + 9 communities unit added), communities suite 3× no flakes.
- Lead live smoke (scratch port, real Postgres): 20/20 checks — create + defaults, join normalization, outsider 404, member 403, channel normalization/duplicate 409, invite rotate invalidates old, promote, admin restrictions, ownership transfer (A=admin, B=admin, C=owner), owner-only delete cascade.
- Frontend: `pnpm typecheck` + `pnpm build` pass; headless Edge CDP against real API: 80 checks (empty state, create/join, settings tabs, copy/rotate, rename/clear description, channel create/duplicate/edit/delete, role actions, transfer, leave/delete confirms, compact 390 px flow) + 9/9 after compact-selection refinement. All design-token checks clean (0 raw hex outside tokens, 0 localStorage, 0 unresolved vars).

## Deviations / notes

- 409 "Already a member" envelope carries no community id, so the join dialog refreshes the list and offers "Close and view list" instead of auto-selecting.
- Settings tabs order: General, Invites, Members, Channels.
- Compact entry shows the Communities list first (no auto-jump); desktop auto-selects first community + first text channel.
- Messaging and voice UIs are intentionally placeholders until Phases 4 and 6.
