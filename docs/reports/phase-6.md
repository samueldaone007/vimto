# Phase 6 Report — Voice channels (LiveKit) + production infrastructure templates

**Status:** Complete for everything locally verifiable (backend, dev LiveKit, desktop voice UI, prod templates). Real microphone/audible audio and real VPS deployment are unverified — they need a human.

## Delivered

- **Backend** (`crates/voice` — token, state, webhook, media; `crates/common::voice`; `server/api/src/routes/voice.rs`, `realtime.rs`):
  - Manual HS256 LiveKit JWTs (workspace `jsonwebtoken 9`): `iss` = API key, `sub` = user UUID, `name` = display name, `nbf/exp` TTL default 600 s (`VIMTO_VOICE_TOKEN_TTL_SECS`, 30–3600), `metadata {"user_id"}`, grants `roomJoin`, `room: "ch:<channel_id>"`, `canPublish`, `canSubscribe`, `canPublishData`, `canPublishSources: ["microphone"]`.
  - `POST /v1/channels/{id}/voice/join` → 200 `{url, token, room_name, expires_at, expires_in}` (member + voice channel; text channel → 400 "Channel is not a voice channel"; rate limit `voice_join:user` 30/5 min/user).
  - `GET /v1/channels/{id}/voice/participants` → `{participants: VoiceParticipant[]}` from in-memory `VoiceStateStore` (`identity`, `user_id`, `name`, `joined_at`).
  - `POST /internal/livekit/webhook` — LiveKit-signed JWT verified (HS256 with API secret, `iss` = API key; 401 envelope otherwise); handles `participant_joined`, `participant_left`, `room_finished`; unknown/`call:` rooms ignored with 200 `{received:true}`; emits WS `voice.state.updated {channel_id, participants}` to community members.
  - `ready` snapshot extended with `voice_states` (non-empty voice channels of the caller's communities).
  - Deleting a voice channel best-effort deletes the LiveKit room via `livekit-api 0.12.3` `RoomClient::delete_room` behind a mockable `MediaAdmin` trait; failures logged, never fail REST.
  - Env: `LIVEKIT_URL`, `LIVEKIT_API_KEY`, `LIVEKIT_API_SECRET` (≥32 chars) required; dev reference values in `.env.example`.
- **Desktop UI** (`apps/desktop/src/features/voice/*`, `src/lib/voice.ts`, `src/styles/voice.css`, `livekit-client` 2.26.3):
  - Explicit consent: microphone (and camera for calls) requested only after clicking **Join voice** / **Switch here** — verified 0 `getUserMedia` calls before Join.
  - State machine `idle → joining → connected ⇄ reconnecting` + error; full teardown on failure; disconnect on Leave, logout/unmount, channel deleted, community deleted, self removed, missing channel on reconnect `ready`.
  - Mute / Deafen (`aria-pressed`; Deafen mutes remote audio elements + own mic, restores previous mute state; verified both paths), Leave; remote audio only as hidden `<audio>` elements with cleanup.
  - UI: ON AIR voice pane (tally/Measure, participant tiles, empty copy, consent line), desktop sidebar ON AIR strip (persists across views, click name to navigate), compact fixed 44 px mini-bar + focus-trapped bottom sheet; voice channel rows show live participant count + speaking accent; roster merges LiveKit participants + server `voice.state.updated`/`ready.voice_states`.
- **Infrastructure**:
  - Dev: `docker-compose.yml` adds `livekit/livekit-server:v1.14.1` (`vimto-dev-livekit`) with `livekit/livekit.dev.yaml` (dev key/secret, ports 7880/7881/50000–50100/udp, **webhook enabled by default** → `http://host.docker.internal:8080/internal/livekit/webhook`, `extra_hosts` for Linux), healthcheck; `GET /` → `OK`; container reaches the host API.
  - Prod templates (NOT deployed): `docker-compose.prod.yml` (`api`, `postgres`, `livekit`, `caddy`, `backup`), `docker/api.Dockerfile` (rust:1.98.1-bookworm → debian:bookworm-slim, `docker build --check` passed, not fully built), `caddy/Caddyfile` (`api.<domain>` → api:8080, `livekit.<domain>` → livekit:7880; validated), `livekit/livekit.yaml` (placeholders for TURN domain, webhook URL, API key; schema checked in a disposable container), `scripts/backup-postgres.sh` + `restore-postgres.sh` (syntax-checked), `.dockerignore`.
  - Ports/firewall: public 80/443 (Caddy), 7880/tcp only via Caddy, direct 7881/tcp + **3478/udp** (built-in TURN/STUN over UDP) + 50000–50100/udp. TURN/TLS on 443 intentionally disabled (stock Caddy can't L4-route; `caddy-l4` path documented). No separate coturn, no Redis needed for single node.
  - Prod compose passes optional tuning envs through: access/refresh TTLs, ws ticket TTL, presence grace, voice token TTL, call ring timeout, `RUST_LOG`.

## Verification

- Backend: 181 tests at Phase 6 (18 voice-crate unit + 7 voice integration; run twice no flakes); fmt/clippy/build pass. Lead live smoke: token decode (`iss=devkey`, room `ch:…`, `microphone`, ttl 600), text channel 400, signed `participant_joined` webhook → participants list, bad signature 401.
- Frontend: typecheck/build pass; headless Edge + fake media flags against real API + real LiveKit: **39/39** voice checks (consent ordering, connect, mute/deafen both paths, switch, persistence, compact bar/sheet, two-user roster, remote disconnect, channel-deleted disconnect), **6/6** mic-permission checks (denied copy/Retry/no half-connected state), **18/18** real-API Friends E2E (search, request, accept, remove, re-add, block, Blocked tab via `GET /v1/blocks`, unblock).
- Infra: compose config both files, caddy validate, LiveKit dev container healthy, prod LiveKit config schema check, scripts syntax-checked.

## Not verified (needs a human / real deployment)

- Real microphone capture, audible speaker playback, acoustic speaking levels, physical Android device touch/mic.
- LiveKit webhook delivery from real room events (config enabled & host reachable; delivery not observed in infra check; frontend Phase 7 uses real LiveKit rooms).
- Real VPS deploy, DNS/ACME, firewall, UDP/TURN across NATs, TURN/TLS 443, full API image build/run, Caddy→LiveKit WS proxy, backup/restore run.
- Known limitation: API rate limits key by TCP peer → behind Caddy all clients share Caddy's IP until trusted-proxy support lands.

## Notes

- Labels follow the API contract (`Leave voice`) while design docs use "Disconnect"; desktop strip lives in the channel sidebar (docs describe a content-footer strip).
- `livekit-client` adds ~1 MB to the JS bundle (no code-splitting yet).
- Server-side voice state is in-memory (restart clears it; LiveKit webhooks repopulate as participants connect/disconnect).
