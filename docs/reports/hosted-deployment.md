# Hosted Deployment & Web Session Persistence Report (addendum to Phase 8)

**Status:** v1 is live on `38.86.78.92` — web, API, and LiveKit — with web session persistence verified end-to-end in a real browser (headless Edge against the hosted HTTPS site). Owner + friend live test on the hosted deployment passed with real devices/networks.

## Live endpoints

| Service | URL | Notes |
|---|---|---|
| Web app | `https://vimto.duckdns.org` | Static build of `apps/desktop` served by host nginx from `/srv/vimto/web`; Let's Encrypt cert `vimto-web`; built with `VITE_API_URL=https://api.vimto.duckdns.org` and `VITE_WEB_COOKIE_SESSIONS=true` |
| API | `https://api.vimto.duckdns.org` → `127.0.0.1:8080` | Container `vimto-api` (image `ghcr.io/samueldaone007/vimto-api:latest` built by GH Actions `docker-publish.yml`), production env, read-only rootfs, embedded migrations auto-run; Let's Encrypt cert `vimto` |
| LiveKit | `wss://livekit.vimto.duckdns.org` → `127.0.0.1:7880` | `livekit/livekit-server:v1.14.1`; media `7881/tcp`, built-in TURN **`3479/udp`** (3478/udp belongs to co-hosted NetBird), `50000–50100/udp`; `node_ip 38.86.78.92`; webhook → `http://api:8080/internal/livekit/webhook` |
| Postgres | internal only (`vimto_postgres-data`) | healthcheck; daily backup sidecar → `/srv/vimto/infrastructure/backups/` (first dump written) |
| NetBird | `netbird-samuel.duckdns.org` | Restored and co-hosted (`netbird-server`, `netbird-dashboard`, volume `root_netbird_data`) |

- Public repo: `https://github.com/samueldaone007/vimto` (main). Host-nginx deployment files live on the server under `/srv/vimto/infrastructure/`; the repo keeps the clean-VPS Caddy template. **Follow-up:** commit a sanitized `host-nginx` variant.
- VPS: Ubuntu 24.04, 1 CPU, ~1.9 GB RAM, ~2 GB free disk. API image is built in GitHub Actions (never on the VPS). Compose services on the host: `api`, `postgres`, `livekit`, `backup` (no Caddy; host nginx owns 80/443). UFW: 22, 80, 443, 7881/tcp, 3479/udp, 50000–50100/udp (+ 3478/udp for NetBird).
- Registration is invite-only; the production registration code and all secrets exist only in the server `.env` (chmod 600) and were not committed.

## Web session persistence (HttpOnly refresh cookie)

- **Backend:** optional `VIMTO_WEB_SESSION_COOKIES` (bool, default false; `true` on the hosted server). Login sets `vimto_refresh=<token>; HttpOnly; Secure; SameSite=Lax; Path=/v1/auth; Max-Age=2592000`. `POST /v1/auth/refresh` and `/logout` accept `{}` (body `refresh_token` is optional); a non-empty body token keeps the native path, otherwise the cookie is used and the request must carry an `Origin` in the CORS allowlist (else `401`, no state change). Rotation sets the new cookie; any refresh `401` returns the clearing cookie (`Max-Age=0`); every successful logout `204` clears the cookie. CORS uses `allow_credentials(true)` with the explicit origin allowlist. Disabled mode preserves prior 400/401 semantics; native body-token flows are unaffected.
- **Web frontend:** build flag `VITE_WEB_COOKIE_SESSIONS=true` (ignored inside Tauri, which always uses the OS keyring + body tokens). In cookie mode all API fetches use `credentials: 'include'`, no refresh token is kept in JS, startup restore calls `refresh` with `{}`, 401s share a single-flight cookie refresh, logout sends `{}` and clears local state, and the UI note reads "This session is kept by a secure HttpOnly cookie in this browser."
- **Tests:** `cargo test --workspace` → **212 passed** (10 new: cookie/config unit + 6 `web_sessions` integration). Hosted HTTPS curl checks 7/7.

## Hosted live verification (headless Edge, clean profile, `https://vimto.duckdns.org`)

- First visit: quiet Login, startup `POST /v1/auth/refresh {}` with `credentials: include` → `401`, no browser-preview/memory-only copy, 0 console errors.
- Register with invite code → auto login; cookie `vimto_refresh` `HttpOnly; Secure; SameSite=Lax; Path=/v1/auth; Max-Age=2592000`; `document.cookie` empty; cookie note shown.
- **Reload stays signed in** (silent `{}` refresh → 200, no Login flash); second tab also signed in; create community + send message after reload work; synthetic 401 → one cookie refresh → retry succeeds.
- **Logout** → `204` + clearing cookie; reload stays signed out.
- WebSocket: `/v1/auth/ws-ticket` 200, `wss://api.vimto.duckdns.org/v1/ws` 101, `ready` frames received, status Live.
- Test accounts/communities removed afterwards (real users untouched).

## Live human test

- The owner tested the hosted deployment with a friend on real devices/networks and confirmed it works end-to-end (completed after the headless checks above; the hosted media path is no longer fake-device-only).

## Still unverified / follow-ups

- Backup restore drill on the server; 20-VU load test.
- Rate-limit IP buckets are shared behind nginx until trusted-proxy client-IP support lands.
- Host-nginx deployment files as a repo template; TURN/TLS 443 (`caddy-l4`) intentionally disabled.
