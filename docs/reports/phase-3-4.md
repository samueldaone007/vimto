# Phase 3 & 4 Report — Real-time core + Messaging

**Status:** Complete (backend + desktop UI).

## Phase 3 — real-time core

- **Backend:** `POST /v1/auth/ws-ticket` (single-use 60 s tickets, 32 random bytes, SHA-256 hash kept in memory, 30/5 min per user); `GET /v1/ws?ticket=…` with Origin allowlist check (absent Origin allowed for native clients), ticket consumed before upgrade, `401 UNAUTHORIZED` envelope otherwise. Traits `TicketStore` / `PresenceStore` / `EventBus` in `crates/presence` (in-process, single-instance). Presence with multi-connection refcount + 30 s grace window (`VIMTO_PRESENCE_GRACE_SECS`), server heartbeat 25 s / 75 s idle timeout, slow-consumer `Lagged` closes socket. Protocol authoritative in `crates/common/src/protocol.rs` (envelope `{v:1,type,payload}`).
- **Events:** `ready` snapshot (`user`, `communities:[{community,channels}]`, `online_user_ids`, `read_state`, `voice_states`), `presence.updated`, `channel.created|updated|deleted`, `community.member.joined|updated|removed`, `community.updated|deleted`, plus Phase 4 message/typing events and Phase 6 `voice.state.updated`. Fan-out after REST mutations, best effort, recipients = affected community members / visible co-members; `friend.*` events in Phase 5.
- **Frontend:** `src/lib/realtime.ts` + `features/realtime/RealtimeProvider.tsx` — session-bound, ticket via `authedRequest` (single-flight refresh), `ws(s)://…/v1/ws?ticket=`, exponential backoff + jitter ×0.5→15 s, fresh ticket per attempt, ready timeout, generation guards against stale sockets, immediate retry on `online`/visibility, stop on logout/session expiry; tolerant envelope parsing; `typing.start` helper. Workspace wires `ready` reconciliation, presence, community/channel/member events; `ConnectionStatus` in colophon (`Live` / `Reconnecting…` / `Offline`) + `ConnectionBanner`; presence on member rows; `UnreadDropMarker` on channel rows.
- **Env:** `VIMTO_WS_TICKET_TTL_SECS` (60; 5–300), `VIMTO_PRESENCE_GRACE_SECS` (30; 1–300). Rate limit `ws_ticket:user` 30/5 min.

## Phase 4 — messaging

- **Backend:** migration `20261221000004_create_messages_tables.sql` (`messages` + index `(channel_id, id DESC)`, `channel_reads`). `crates/messaging`. Endpoints: `POST /v1/channels/{id}/messages` (201 `{message}`; content 1–4000 Unicode chars after trim, stored raw; 60/min/user `message_send:user`), `GET /v1/channels/{id}/messages?before=&limit=1..=100` (default 50; newest-first; `{messages, next_before}`; tombstones with `content:null`; embedded `author: PublicUser`), `PATCH /v1/messages/{id}` (author or owner/admin; tombstoned 409), `DELETE /v1/messages/{id}` (tombstone; clears DB content; idempotent), `POST /v1/channels/{id}/read` (forward-only upsert; `{read}`), WS `typing.start` → coalesced `typing.started` (3 s per user+channel; sender excluded). Voice channel on message routes → 400 "Channel is not a text channel". Events `message.created|updated {message}`, `message.deleted {id, channel_id, deleted_at}` to community members.
- **Frontend:** `messages-api.ts`, `features/chat/{useMessages,TextChannelView,MessageLedger,MessageComposer,TypingIndicator,DateDivider}`, `MessageRow` — Cordial Press ledger (no bubbles), newest 50 → Load older / scroll-top with anchor preservation, date dividers, author grouping, edited marker, tombstone row with no actions, inline edit, Delete confirm, 4000-char counter, draft per channel kept on error, 429 Retry-After countdown, typing throttle ~2.8 s + indicator expiry ~5 s, read/unread with Drop + latest-id seeding (`limit=1`), "New messages" jump stamp, reconnect refresh on `ready`, compact layout + drafts.

## Verification

- Backend at Phase 4: 140 tests passing (WS suite 11, messages 7, messaging unit 3, presence unit 11; run 3× no flakes). Phase 6 later raised workspace total to 180.
- Frontend: `pnpm typecheck` + `pnpm build` pass; headless Edge CDP E2E against live API **33/33** (pagination 52 messages → 50 + Load older → Beginning, live send both ways, typing appear/expire, edit live + Esc cancel, unread Drop + clear, self promotion live, presence text+aria, admin edit/delete of others → tombstone, forced socket close → Reconnecting → Live + fresh `ready` reconciliation, offline banner + read-only composer, compact 390 px no overflow, `community.deleted` live).
- Not exercised via E2E: send 429 countdown, 409 edit-tombstone race, scroll-top auto-load, "New messages" pill while scrolled up, session-expired ticket path, self-removal event, real touch long-press.

## Deviations / notes

- Message limit/copy is 4,000 characters (design docs mention 2,000; backend/contract 4,000 wins).
- No optimistic pending bubbles; successful rows come from REST response/events (dedupe by id); draft retained on failure.
- Row menu = Edit message / Delete message only (no Copy, no long-press sheet; visible keyboard-reachable More button on touch).
- No in-ledger `NEW` unread divider — channel-row Drop + "New messages" jump stamp instead.
- Composer read-only while offline/reconnecting even if REST is reachable.
- Compact resize remounts chat view (desktop/compact trees differ) → brief skeleton + latest page refetch.
