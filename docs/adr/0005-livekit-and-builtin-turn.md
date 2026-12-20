# ADR-0005: LiveKit SFU with Built-in TURN

- **Status:** Accepted
- **Date:** 2026-12-20

## Context

Vimto needs group voice channels (v1, Phase 6) and 1:1 video calls (Phase 7), with screen sharing anticipated later. A mesh of peer connections does not scale well beyond a few participants and pushes NAT traversal complexity into every client. Building an SFU and TURN service in Rust is far outside the scope of a friend-group project.

Requirements and constraints:

- Self-hosted on a single Linux VPS behind Caddy, alongside the API and Postgres.
- Small team must be able to configure and operate it.
- Users are on varied home/mobile networks, so NAT traversal (TURN) is required.
- The Rust backend must stay the authority for authorization: who may join which room, and with which publish sources.
- Voice participant state must be trustworthy without adding new persistent tables.

## Decision

- Use **LiveKit**, self-hosted, as the SFU for voice, video, and future screen sharing.
- The Rust backend mints **short-lived LiveKit tokens** using the `livekit-api` crate:
  - TTL **~10 minutes**.
  - Claims: `iss` = LiveKit API key, `sub` = user UUID, `name`, `metadata`, and `video` grants `roomJoin`, `canPublish`, `canSubscribe`, `canPublishData`.
  - `canPublishSources`: `microphone` for voice channels; `microphone` + `camera` for video calls.
- **Rooms:**
  - Voice channels: `ch:{channel_id}`.
  - 1:1 calls: `call:{call_id}`.
  - Empty timeout ~60 seconds, so abandoned rooms close automatically.
- **Webhooks:** LiveKit calls `POST /internal/livekit/webhook`. The API verifies the JWT signature, updates an **in-memory voice participant map** (LiveKit is the source of truth; nothing is persisted to Postgres), and broadcasts `voice.state.updated`.
- **TURN:** use **LiveKit's built-in TURN**. Do not deploy a separate coturn initially. Revisit only if a real user's network fails with the built-in implementation.
- **Ports and exposure:**
  - `7880/tcp` — LiveKit HTTP/WS signaling, reached via Caddy at `livekit.<domain>`.
  - `7881/tcp` — ICE/TCP, exposed directly on the VPS firewall.
  - `50000–50100/udp` — WebRTC media, exposed directly on the VPS firewall.
  - Media ports are **never** proxied through Caddy.
- **Authorization and UX:**
  - Joining a voice channel requires community membership; call rooms require accepted friendship with no block and a non-busy callee.
  - The callee receives a token only after accepting a call.
  - Microphone capture starts only after an explicit "Join" (or call accept) — never on app open. Mute/deafen are client-side state only and do not alter grants.
  - Deleting a voice channel ends its room.
  - Call signaling runs over WebSocket; ring timeout ~30 seconds; decline/cancel/timeout emit `call.ended`.

## Consequences

### Positive

- Media routing, simulcast, codec negotiation, and TURN are handled by a maintained SFU instead of custom Rust code.
- Authorization stays in the API: every join/accept goes through domain permission checks before a token is minted.
- Short-lived, narrowly scoped tokens limit the blast radius if a token leaks; the callee never gets a token before accepting.
- No persistence for live room membership: no stale "in a call" rows after a crash, and one less thing to migrate.
- Built-in TURN avoids running and securing a second network service.

### Negative

- LiveKit is an additional stateful service to deploy, monitor, upgrade, and configure (API keys, webhook settings, TURN, ports).
- The public UDP port range and `7881/tcp` must be reachable directly; cloud firewalls, NAT, or accidentally routing media through Caddy will cause "connects but no audio/video" failures.
- The in-memory voice map is lost on API restart; it is rebuilt from subsequent LiveKit webhooks and participant queries. A brief inconsistency window exists after restart.
- ~10-minute tokens mean long calls require token renewal/re-join handling in the client.
- Built-in TURN may not traverse every restrictive network; a separate coturn may eventually be needed.

### Follow-ups

- Phase 6: deploy LiveKit in dev/staging early enough to run the client WebRTC spike against something real; write a test that forged webhook JWTs are rejected; verify channel deletion empties the room.
- Phase 8: document firewall/NAT requirements and verify two clients on different networks; monitor room/webhook errors; record LiveKit version/config in the runbook.
- Revisit coturn only when a real user reports connectivity failure that LiveKit's built-in TURN cannot solve.
- When screen sharing lands, add the appropriate publish source to token grants and UI.
