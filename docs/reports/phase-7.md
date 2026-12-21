# Phase 7 Report — One-to-one voice & video calls

**Status:** Complete for everything locally verifiable (backend + desktop call UI). Real human microphone/camera/audio-video quality still needs a person with a real device.

## Backend (in-memory, no migration)

- `crates/common/src/call.rs` DTOs; `crates/voice/src/calls.rs` (`CallRegistry`), `token.rs` (`call_room_name`, `mint_call_token`); `crates/auth/src/social.rs` (`are_friends`, `is_blocked_between`); `server/api/src/routes/calls.rs`; tests `server/api/tests/calls.rs`.
- Env: optional `VIMTO_CALL_RING_TIMEOUT_SECS` (30; 5–120). Rate limit `call_create:user` 30/5 min/user.
- Token/room: `call:<call_id>`; HS256 claims as voice tokens; `canPublishSources` = `["microphone"]` for voice calls or `["microphone","camera"]` for video calls; TTL = `VIMTO_VOICE_TOKEN_TTL_SECS` (600).
- Endpoints: `POST /v1/calls {callee_id, video}` → `201 {call, media}` (caller token, ring timer); `POST /v1/calls/{id}/accept` (callee, ringing) → `200 {call, media}`; `/decline` (callee) → 204; `/cancel` (caller) → 204; `/end` (either, accepted) → 204.
- Rules: friends-only + no block (`403 "You can only call friends"`); self `400`; unknown callee `404`; caller busy `409 "You are already in a call"`; callee busy `409 "User is busy"`; role errors `403`; state errors `409` ("Call is no longer ringing"/"Call has not been accepted"); terminal calls removed → `404 "Call not found"`; ring timeout emits `call.ended reason=timeout` (no-op after accept); room delete best-effort on decline/cancel/end/timeout.
- WS events: `call.ring` → callee connections only; `call.accepted`, `call.declined`, `call.ended {call_id, reason}` (`declined|cancelled|timeout|ended`) → both participants; decline order `call.declined` then `call.ended(declined)`.

## Desktop UI

- `src/lib/calls-api.ts`, `src/features/calls/CallsProvider.tsx`, `CallOverlay.tsx`, `src/styles/calls.css`; realtime parsing for `call.*`; Friends rows now expose **Call** / **Video call** buttons (44 px on touch; disabled while a call is active).
- State machine `idle → outgoing | incoming → connecting → active ⇄ reconnecting → idle` + error/ended dispositions; focus-trapped `alertdialog` incoming ring (Accept/Decline, caller info via `GET /v1/users/{id}`; Escape declines), outgoing "Calling…" with Cancel, ring timeout/missed-call toasts.
- Media via `livekit-client 2.26.3` against real LiveKit: mic (+ camera for video), remote video full-bleed stage, remote camera-off placeholder, muted mirrored self-view PiP (120×160; 96×128 compact), single hidden `<audio>` per remote audio track, timer, `aria-pressed` Mute / Camera toggles, prominent End call; speaking Measure.
- Permissions: no mic/camera requested before explicit action (0 `getUserMedia` before Accept while ringing). Mic denied → error overlay with Try again / End call (no half-connected media). Camera denied → continues audio-only with notice, camera toggle disabled, peer sees camera-off placeholder. Connect failure → cleanup + best-effort `end` + Close.
- Exclusivity with voice channels: starting/accepting a call leaves an active voice channel first; while in a call, voice Join/Switch are disabled with "Finish your call first."; declining keeps voice connected.
- Cleanup on logout/unmount, remote hang-up, LiveKit disconnect/participant-left, reconnect timeout; call ids remembered to ignore duplicate/echo events.

## Verification

- Backend: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` — **202 passed** (12 calls integration run twice + extended voice unit tests). Lead live smoke on rebuilt API 18/18: token decode (voice vs video sources, `call:<id>`, ttl 600), busy/role/state/not-found/self/non-friend/tokenless statuses, accept/decline/cancel/end flows.
- Frontend: `pnpm typecheck` + `pnpm build` pass (expected Vite chunk-size warning for LiveKit; no code splitting yet). Headless Edge + fake media against real API + real dev LiveKit: calls E2E **32/32** (incoming video ring, no pre-accept media, decline/cancel/missed, accepted real LiveKit video call both directions, self PiP, timer, camera off/on both sides, mute propagation, compact 390 px layout, End call both sides cleanup, voice-call variant, remote end), exclusivity **7/7**, camera-denied **5/5**, mic-denied **3/3**. Final lead run: fmt/test/typecheck/build pass.

## Not verified (needs a human)

- Real microphone/camera capture, audible audio quality/levels, physical Android/Tauri permissions and touch behaviour.
- Live 10 s reconnect-timeout and 30 s ring-timeout UI waits were not exercised in browser E2E (backend timeout path covered by tests; shorter waits only in unit/integration configs).
- Live busy-error UI mapping beyond API smoke (409 shapes) not exercised end-to-end in the browser.
- Notes: Escape declines incoming / cancels outgoing / never ends an active call; friend call buttons are always visible (not hover-only) for keyboard reachability.
- Note: the harness restarted mid-task (Docker/API/Vite were down); the frontend agent restarted Docker Desktop, Postgres, dev LiveKit, API and Vite, and all were healthy at completion.
