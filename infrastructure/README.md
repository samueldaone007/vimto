# Vimto Infrastructure

This directory contains:

- **Dev stack** (`docker-compose.yml`): PostgreSQL 17 and LiveKit, for local development only.
- **Production stack template** (`docker-compose.prod.yml`): API, PostgreSQL, LiveKit, Caddy, and a PostgreSQL backup sidecar for a single Linux VPS.
- **Deployment assets**: `caddy/Caddyfile`, `livekit/livekit.yaml`, `docker/api.Dockerfile`, and `scripts/{backup,restore}-postgres.sh`.

> **Status: the Caddy-based production template in this directory has NOT been deployed to a VPS** (validated with `docker compose config` and local syntax/config checks only). The first real hosted deployment is live on `38.86.78.92` using a **host-nginx variant** instead of Caddy — see [Live deployment (host-nginx variant)](#live-deployment-host-nginx-variant) below. DNS, firewall rules, real ACME certificate issuance, UDP media/TURN paths, and a backup restore drill for the clean-VPS template all remain to be done. See [Not verified locally](#not-verified-locally) and [Manual follow-ups](#manual-follow-ups--known-limitations).

## Live deployment (host-nginx variant)

The live deployment runs at `https://vimto.duckdns.org` (API `https://api.vimto.duckdns.org`, LiveKit `wss://livekit.vimto.duckdns.org`) on `38.86.78.92` (Ubuntu 24.04). It does **not** use the Caddy template documented below:

- **Reverse proxy / TLS:** host nginx (pre-existing on the server) + Let's Encrypt certificates. `vimto.duckdns.org` serves the static web build from `/srv/vimto/web`; `api.vimto.duckdns.org` proxies to `127.0.0.1:8080`; `livekit.vimto.duckdns.org` proxies to `127.0.0.1:7880`. No Caddy container.
- **API image:** `ghcr.io/samueldaone007/vimto-api:latest`, built and pushed by GitHub Actions (`.github/workflows/docker-publish.yml`) and pulled on the host (it is not built on the 1-vCPU / ~1.9 GB VPS); `docker/api.Dockerfile` is not used by the current host.
- **Compose on the host:** `/srv/vimto/infrastructure/docker-compose.yml` runs `api`, `postgres`, `livekit`, and `backup` (no Caddy). `/srv/vimto/.env` (chmod 600) holds generated secrets, `VIMTO_CORS_ORIGINS` = Tauri origins + `https://vimto.duckdns.org`, `VIMTO_WEB_SESSION_COOKIES=true`, and the registration code (never reproduced here).
- **LiveKit:** node IP `38.86.78.92`; public media ports `7881/tcp`, **`3479/udp`** for built-in TURN (the default `3478/udp` belongs to the co-hosted NetBird service), and `50000–50100/udp`; webhook → internal `http://api:8080/internal/livekit/webhook`. Co-hosted NetBird (`netbird-server`, `netbird-dashboard`, volume `root_netbird_data`) runs alongside Vimto.
- **Backups:** the backup sidecar writes daily `pg_dump` files to `/srv/vimto/infrastructure/backups/` (first dump verified; a restore drill has not been executed yet).
- **1:1 Direct Messages + DM push (deployed 2026-12-22):** friends-only DMs live. Backend commit `379b640`, frontend `a51d642`; migration `20261222000007_create_direct_messages.sql` (`direct_conversations`, `direct_messages`, `direct_reads`) applied; API image rebuilt via GH Actions run `51021174475` ✓, pulled/recreated healthy; **live API smoke passed** with two temp users cleaned (pre-friend open 403 → friend accept → open 201/reverse 200 same id → send 201 → unread=1 → read→0 → edit author 200/non-author 403 → delete tombstone + idempotent → history tombstone; tokenless 401; DM tables empty afterwards). No server env/compose changes; DM Web Push reuses existing VAPID config (`dm.message` payload no content, TTL 3600/Urgency normal, peer-only, SW suppresses when visible, tap `/?dm=<id>`). Backend **240 tests** (227 + 10 DM integration `dms.rs` + 2 messaging unit + 1 common unit); frontend typecheck/build pass; SW sandbox **17/17**; headless Edge mocked UI/CDP **111/111**. Hosted web redeployed: `index-DRYavxuf.js` (1,169,618 B) / `index-DiEwLHDH.css` (123,245 B) / `sw.js` 8,673 B build `73bf3068276b` (call.ring + dm.message; old bundles 404); live checks index/JS/CSS 200 matching sizes, SW build/current JS. Desktop installers rebuilt with screen sharing + DMs (hosted API, no cookie flag): MSI `Vimto_0.1.0_x64_en-US.msi` **3.06 MiB** / NSIS `Vimto_0.1.0_x64-setup.exe` **2.17 MiB** (12/22 11:28 local). **Real-device DM push delivery/tap, live backend DM UI/WS E2E, audible DM tone, and live call/voice overlay while switching to DMs remain unverified** (headless used mocked API/WS/AudioContext; SW sandbox mocked). Limits: friends-only (history read-only after unfriend/block), 1:1 only (no group DMs/attachments), push has no content + OS notification sound, `ready` snapshot unchanged (REST + reconnect refetch). See [`docs/ARCHITECTURE.md`](../docs/ARCHITECTURE.md) 7.8, [`apps/desktop/README.md`](../apps/desktop/README.md), and `docs/reports/` for related deployment reports.
- **Single-sharer screen sharing (deployed 2026-12-22):** backend commit `00e38aa` only adds `"screen_share"` to LiveKit token `canPublishSources` (voice/audio `["microphone","screen_share"]`, video `["microphone","camera","screen_share"]`; all other grants unchanged; backend remains **240 tests**); **no endpoints/DTOs/WS events/migration/env/compose changes** (latest migration `0007`). API image rebuilt via GH Actions run `51029682846`, pulled/recreated healthy 10:10 UTC. Frontend commit `d130677`: Share/Stop controls in 1:1 calls + voice channels, remote/local stages, roster/On Air indicators, client-side single-sharer identity tie-break, cleanup; video-only, mobile/iOS view-only. `pnpm typecheck`/build/`node --check dist/sw.js` pass; headless mocked LiveKit/CDP **131/131** across 9 flows (temp harness removed). Hosted web `index-DRYavxuf.js` (1,169,618 B) / `index-DiEwLHDH.css` (123,245 B) / `sw.js` 8,673 B build `73bf3068276b` (call.ring + dm.message intact; old bundles 404); live checks index/JS/CSS 200 matching sizes, SW build/current JS. Desktop installers rebuilt 2026-12-22 11:28 local with screen sharing + DMs + Cordial Tones + audio devices: MSI 3.06 MiB / NSIS 2.17 MiB. **Real browser picker/capture, real SFU publish/subscribe/viewing, multi-client race timing, WebView2/Tauri `getDisplayMedia`, iOS Safari remote playback, and live backend grant capture remain unverified**; single-sharer is a client-side soft lock; no system/tab audio. See [`docs/ARCHITECTURE.md`](../docs/ARCHITECTURE.md) 7.9 and [`apps/desktop/README.md`](../apps/desktop/README.md).
- **Cordial Tones signature sounds (frontend-only, hosted web deployed 2026-12-22):** no server env/compose/API/DB changes; no audio assets, no new dependencies, zero browser storage. The hosted web bundle was redeployed to `/srv/vimto/web` with `index-DRYavxuf.js` (1,169,618 B) / `index-DiEwLHDH.css` (123,245 B) / `sw.js` build `73bf3068276b` (push/notificationclick intact; old bundle 404); live checks confirmed index/JS/CSS 200 matching sizes and SW build/current JS. Synthesized Web Audio cues cover messages/mentions/friends/calls/voice/ui with Profile → **Sounds** (session-only in-memory prefs, master/volume/categories/Test sound), first-gesture AudioContext unlock, incoming/outgoing call-tone loops, and call-active suppression; closed-app push uses the OS notification sound. **Final desktop installers were rebuilt 2026-12-22 11:28 local with screen sharing + DMs + Cordial Tones + audio devices (hosted API, no cookie flag; release exe launched for local verification)** — MSI 3.06 MiB / NSIS 2.17 MiB. **Real audible quality/loudness and real LiveKit voice/active-call cues remain unverified** (engine 53/53 + headless CDP 28/28 used mocked AudioContext).
- **Audio device selection (frontend-only, deployed 2026-12-22):** no server env/compose/API/DB changes; no new dependencies. The hosted web bundle was redeployed to `/srv/vimto/web` with `index-DRYavxuf.js` (1,169,618 B) / `index-DiEwLHDH.css` (123,245 B) / `sw.js` build `73bf3068276b` (push/notificationclick intact); desktop installers were later rebuilt 2026-12-22 11:28 local with screen sharing + DMs + Cordial Tones + audio devices (MSI 3.06 MiB / NSIS 2.17 MiB). Live checks: index 200, JS/CSS 200 matching sizes, SW build/current JS, old bundle 404, manifest 200 `application/manifest+json`. Microphone/speaker selection lives entirely in the client (`Profile → Voice & video devices`, in-call **Audio devices** popover; in-memory prefs; LiveKit `switchActiveDevice`; speaker gated by `supportsAudioOutputSelection()`). Real-device routing/echo/Bluetooth and integrated live-call mid-call switching are still to verify.
- **Web Push call-ring notifications (applied 2026-12-21; DM push added 2026-12-22 - see the DM bullet above):** API image rebuilt (GH Actions run `50881473134`) and recreated on `38.86.78.92`; migration `20261221000006_create_web_push_subscriptions.sql` applied. Optional `VAPID_PUBLIC_KEY` / `VAPID_PRIVATE_KEY` / `VAPID_SUBJECT` pass through `infrastructure/docker-compose.prod.yml` (`${VAPID_*:-}`) to `api`; the hosted server's generated keypair lives only in `/srv/vimto/.env` (never commit the private key); `.env.example` documents the commented triple. Live API checks (temp user cleaned): `GET /v1/push/config` → 200 `enabled=true` 87-char key; subscribe/upsert/validation/delete; `web_push_subscriptions` empty afterwards. The live service worker includes `push`/`notificationclick`; real-device call-ring/DM push delivery (iPhone iOS 16.4+ installed PWA / Android / desktop Chrome) is still to verify. See [docs/reports/web-push.md](../docs/reports/web-push.md).
- **Nginx hardening + PWA hosting (applied 2026-12-21):** query-stripped `vimto_masked` log format with per-site logs `/var/log/nginx/vimto-{api,web,livekit}.access.log` (0 tickets/access tokens in the new logs); SPA catch-all removed (unknown paths 404; only `/`, `/index.html`, and real assets), dotfiles/sourcemaps blocked, real `/favicon.ico`, `/robots.txt` with `Disallow`, and security headers on web responses. PWA hosting on `vimto-web`: `/etc/nginx/mime.types` gained `application/manifest+json webmanifest`; explicit `location = /sw.js` (`Cache-Control: no-cache, no-store, must-revalidate`, `Service-Worker-Allowed: /`, security headers, access_log off) and `location = /manifest.webmanifest` (no-cache, security headers); icons served as real files; no SPA catch-all needed (offline fallback is the cached `/index.html`). Backups are in `/root/nginx-backups-vimto-20261221/` (`mime.types`, `vimto-web.pre-pwa`). The hosted web build is currently the **Modern Cordial + PWA + Web Push (call-ring + DM) + audio devices + Cordial Tones + 1:1 DMs + screen sharing** bundle (`index-DRYavxuf.js` 1,169,618 B, `index-DiEwLHDH.css` 123,245 B, Instrument Sans + JetBrains Mono, `sw.js` 8,673 B / `BUILD_ID = 73bf3068276b` with push/notificationclick + dm.message handlers, `manifest.webmanifest` 716 B, Meet V icons + `favicon.ico`; old bundles 404). Host-nginx configs still live only on the server — a repo template remains a follow-up.
- **Not in the repo:** the host-nginx site configs and the server-side compose exist only on the server today; committing them as a repo template is a follow-up. The Caddy-based sections below remain the documented path for a clean VPS.
- **Known limitation (hosted):** the API rate limiter keys on the TCP peer address, which behind host nginx is the proxy's loopback address, so per-IP buckets are shared by all clients until trusted-proxy handling lands (the same applies behind Caddy on the template).
- **Verified on the hosted stack:** browser reload E2E of the cookie sessions (headless Edge clean profile against `https://vimto.duckdns.org`: reload stays signed in via a silent refresh, second tab signed in, logout clears, WS `ready`; `document.cookie` empty), hosted PWA live HTTPS E2E 22/22 (manifest, SW scope `/`, cache only shell entries, CDP offline reload + fresh navigation cached shell with fonts, online recovery, iOS hint/standalone-hidden), the **live DM API smoke** (API run `51021174475`, migration `0007`, with two temp DM users cleaned), the screen-sharing token-grant API deploy (run `51029682846`, no migration/env change), and the **owner + friend live test on the hosted deployment (real devices/networks)**, which completed end-to-end (real media over the hosted LiveKit; no separate quality metrics or webhook diagnostics were recorded).
- **Still unverified on the hosted stack:** real-device PWA install checks (iPhone Safari Add to Home Screen/standalone/airplane relaunch/sign-in persistence, Android/desktop Chrome genuine install prompt) and **real-device Web Push delivery** for call-ring + DM (iPhone iOS 16.4+ installed PWA / Android / desktop Chrome background or closed → notification → tap → ring → Accept; active iOS calls still drop when backgrounded/locked), a backup restore drill (+ offsite copy), a 20-virtual-user load test, trusted-proxy client-IP handling (per-IP buckets are shared behind nginx), committing the host-nginx deployment files as a repo template, TURN/TLS on 443, and physical Android/Tauri device checks. Web Push beyond call-ring/DM (friend-request pushes, notification action buttons) is a follow-up; **real-device listening / audible Cordial Tones quality, real LiveKit voice/active-call cue integration, real-device DM push delivery/click, live backend DM UI/WS E2E, audible DM tone, live voice/call-overlay switching to DMs, real-device screen capture/viewing (browser picker/capture, real SFU publish/subscribe/remote viewing, multi-client race timing, WebView2/Tauri `getDisplayMedia`, iOS Safari remote screen playback), and Tauri installer runtime** are still unverified (frontend DM/CDP harnesses mocked; engine 53/53 + CDP 28/28 mocked); desktop installers were rebuilt 2026-12-22 11:28 local with screen sharing + DMs + Cordial Tones + audio devices (MSI 3.06 MiB / NSIS 2.17 MiB); screen sharing is video-only and single-sharer (client-side soft lock) with mobile/iOS view-only. `docker-compose.prod.yml` passes `VIMTO_WEB_SESSION_COOKIES` through to `api` (default `false`) for cookie sessions on clean installs and `${VAPID_*:-}` for optional call-ring + DM push.

## Pinned images

| Component | Image | Notes |
| --- | --- | --- |
| PostgreSQL (dev + prod + backup) | `postgres:17-alpine` | Backup sidecar uses the same major so `pg_dump`/`pg_restore` match the server. |
| LiveKit server | `livekit/livekit-server:v1.14.1` | Current stable release when checked; used in dev and prod. |
| Caddy | `caddy:2.11.9-alpine` | Current stable release when checked; stock official image (no layer-4 plugin). |
| API builder | `rust:1.98.1-bookworm` | Multi-stage builder for `vimto-api`. |
| API runtime | `debian:bookworm-slim` | Includes `ca-certificates` and `curl` (healthcheck), runs as non-root UID/GID `10001`. |

No `latest` tags are used.

---

## Development stack

The dev stack lives in `infrastructure/docker-compose.yml` with Compose project `vimto-dev` and containers `vimto-dev-postgres` and `vimto-dev-livekit`. The API and Vite dev server run on the Windows host, not in Docker.

Because the compose file is under `infrastructure/`, Compose does **not** auto-load the root `.env`. Run commands from the repository root and pass `--env-file .env` explicitly.

### First-time setup

```powershell
Copy-Item .env.example .env
# Edit .env. POSTGRES_PASSWORD must match the password in DATABASE_URL.
```

The root `.env.example` carries these Phase 6 dev values (matching `infrastructure/livekit/livekit.dev.yaml`) and the API requires them since Phase 6:

```dotenv
LIVEKIT_URL=ws://127.0.0.1:7880
LIVEKIT_API_KEY=devkey
LIVEKIT_API_SECRET=vimto_dev_livekit_secret_0123456789abcdef
```

### Commands (PowerShell, from repo root)

```powershell
# Start both PostgreSQL and LiveKit and wait for health
docker compose --env-file .env -f infrastructure/docker-compose.yml up -d

# Or start/update only LiveKit (leave a running dev Postgres alone)
docker compose --env-file .env -f infrastructure/docker-compose.yml up -d --no-deps livekit

# Status: look for "healthy" on both containers
docker compose --env-file .env -f infrastructure/docker-compose.yml ps

# Logs
docker compose --env-file .env -f infrastructure/docker-compose.yml logs -f postgres
docker compose --env-file .env -f infrastructure/docker-compose.yml logs -f livekit

# Stop/remove only LiveKit (keeps dev Postgres/data)
docker compose --env-file .env -f infrastructure/docker-compose.yml rm -sf livekit

# Stop and remove both containers (keeps named data volumes)
docker compose --env-file .env -f infrastructure/docker-compose.yml down

# DESTRUCTIVE: remove containers, volumes, and local database data
docker compose --env-file .env -f infrastructure/docker-compose.yml down -v
```

PowerShell note: the `docker compose ...` commands also accept `--env-file .env.example` for pure config rendering (`config`), but starting the stack uses the real root `.env`.

### Development services and ports

| Service | Host binding | Container port(s) | Notes |
| --- | --- | --- | --- |
| PostgreSQL | `127.0.0.1:5432` | `5432/tcp` | Loopback only. Container `vimto-dev-postgres`, named data volume key `vimto-postgres` (Docker volume `vimto-dev_vimto-postgres`). |
| LiveKit | `127.0.0.1:7880` | `7880/tcp` | Signaling/HTTP/WebSocket for the host-run API and browser/Tauri dev. |
| LiveKit | `127.0.0.1:7881` | `7881/tcp` | ICE/TCP fallback. |
| LiveKit | `127.0.0.1:50000-50100` | `50000-50100/udp` | WebRTC media. |

All dev LiveKit ports bind loopback only. Dev reference values:

```dotenv
LIVEKIT_URL=ws://127.0.0.1:7880
LIVEKIT_API_KEY=devkey
LIVEKIT_API_SECRET=vimto_dev_livekit_secret_0123456789abcdef
```

Dev LiveKit config is `infrastructure/livekit/livekit.dev.yaml` (committed **dev-only** credentials — never reuse them in production):

- `port: 7880`, `bind_addresses: ["0.0.0.0"]`
- `rtc.use_external_ip: false`, `rtc.node_ip: 127.0.0.1`, `rtc.tcp_port: 7881`, media range `50000-50100/udp`. The explicit loopback `node_ip` makes ICE candidates match the host-published ports; without it a container bridge IP would be advertised.
- No TURN in dev (`turn.enabled` defaults to false).
- Rooms: `empty_timeout: 60`, `departure_timeout: 20` seconds (an empty voice room closes after roughly 60 s; aligns with token/room TTL docs).
- Healthcheck uses the image's `wget` against `http://127.0.0.1:7880/`, which returns `OK` when LiveKit is ready.
- **Webhook enabled by default** so server-side voice participants populate locally: `webhook.api_key: devkey` and `webhook.urls: ["http://host.docker.internal:8080/internal/livekit/webhook"]` in `livekit.dev.yaml`. LiveKit POSTs room/participant events to the host-run API at `/internal/livekit/webhook`, signed with the dev API secret. Docker Desktop (Windows/macOS) resolves `host.docker.internal` to the host automatically; the dev `livekit` service also declares `extra_hosts: ["host.docker.internal:host-gateway"]`, which is harmless on Docker Desktop and makes the same name resolve on Linux Docker Engine. To disable webhook delivery, remove or comment the `webhook:` block in `livekit.dev.yaml` and recreate LiveKit (`docker compose ... up -d --force-recreate livekit`); to target a different API, change `urls` (and `api_key` if using another key pair).

### Development database and migrations

The dev database is not empty. When the API starts (`cargo run -p vimto-api`), it applies its embedded SQLx migrations automatically. Migrations live in `migrations/`; nothing in `infrastructure/` defines the schema. Seven migrations exist: `20261221000001_create_auth_tables.sql`, `20261221000002_refresh_tokens_expires_at_idx.sql`, `20261221000003_create_communities_tables.sql`, `20261221000004_create_messages_tables.sql`, `20261221000005_create_friendship_tables.sql`, `20261221000006_create_web_push_subscriptions.sql`, and `20261222000007_create_direct_messages.sql` (Phase 6 added none — voice state is in memory). The DB-backed integration tests apply the same migrations against `DATABASE_URL`. Use `down -v` only when you deliberately want to wipe local data.

---

## Production stack template (Phase 8)

> **Not deployed / not verified on a real VPS.** Read the entire checklist before starting the stack.

`infrastructure/docker-compose.prod.yml` uses top-level Compose project name `vimto` and bridge network `vimto`. All services share that private Docker network; only explicitly published ports are reachable from outside the VPS.

```text
Internet / clients
  |-- 80/tcp, 443/tcp ---------------------------> caddy (TLS, ACME)
  |                                                   |-- api:8080 (REST, /v1/ws, webhooks)
  |                                                   `-- livekit:7880 (signaling/WS/API)
  |-- 7881/tcp, 3478/udp, 50000-50100/udp --------> livekit (direct host ports)
  postgres / backup / caddy cert volumes stay on the private Docker network only
```

| Service | Container | Host exposure | Internal ports | Notes |
| --- | --- | --- | --- | --- |
| `api` | `vimto-api` | **None** | `8080/tcp` | Built from repo root with `infrastructure/docker/api.Dockerfile`. Only Caddy reaches it. Applies migrations at startup. Read-only rootfs, non-root UID `10001`, all caps dropped. Healthcheck `curl -fsS http://127.0.0.1:8080/healthz`. |
| `postgres` | `vimto-postgres` | **None** | `5432/tcp` | `postgres:17-alpine`, persistent volume `postgres-data`, `shm_size: 256mb`, internal only. Never published. |
| `livekit` | `vimto-livekit` | `7881/tcp`, `3478/udp`, `50000-50100/udp` | `7880/tcp` | `7880` is internal only and reached via Caddy at `livekit.<domain>`. Media and TURN ports are direct on the host and never proxied by Caddy. `LIVEKIT_KEYS` is passed from root `.env`. |
| `caddy` | `vimto-caddy` | `80/tcp`, `443/tcp` | — | HTTP→HTTPS redirect + automatic TLS for `API_DOMAIN` and `LIVEKIT_DOMAIN`; reverse-proxies to `api:8080` and `livekit:7880`. WebSocket upgrades work by default. Certificates persist in named volume `caddy-data`. |
| `backup` | Compose-managed name | **None** | — | `postgres:17-alpine` running `scripts/backup-postgres.sh --loop`; writes dumps to host bind `infrastructure/backups/`. Depends on PostgreSQL health. |

All services use `restart: unless-stopped`, JSON-file logging with `max-size: 10m` / `max-file: 5`, and healthchecks where practical. Caddy waits for the API to be healthy and LiveKit to be started; the API waits for PostgreSQL to be healthy. Caddy itself has no healthcheck.

### Manual production setup (on the VPS)

These steps are **not automated** in this repository.

1. **Provision the VPS**: Linux (e.g. Ubuntu/Debian), Docker Engine + Compose v2, SSH hardening, and a firewall (ufw/nftables/provider firewall). Nothing here installs Docker or configures the host firewall.
2. **DNS**: point A records (and AAAA if using IPv6) at the VPS public IP:
   - `api.<domain>` — required (`API_DOMAIN`)
   - `livekit.<domain>` — required (`LIVEKIT_DOMAIN`)
   - `turn.<domain>` — reserved for built-in TURN/TLS (`turn.domain` in `livekit.yaml`); not needed for TURN/UDP-only operation, but required if TURN/TLS is enabled later.
3. **Firewall**: allow only these inbound ports (plus SSH from an admin address):

   | Port/protocol | Purpose |
   | --- | --- |
   | `80/tcp` | Caddy ACME HTTP-01 challenge and HTTP→HTTPS redirect |
   | `443/tcp` | Caddy HTTPS/WSS for `api.<domain>` and `livekit.<domain>` |
   | `7881/tcp` | LiveKit ICE/TCP fallback (direct) |
   | `3478/udp` | Built-in LiveKit TURN over UDP and STUN (direct) |
   | `50000-50100/udp` | LiveKit WebRTC media (direct) |
   | `443/udp` (optional) | Caddy HTTP/3 only if you also publish `443:443/udp` in Compose (not enabled by default) |
   | `22/tcp` | SSH, restricted to admin IPs/keys |

   Do **not** expose `5432` (PostgreSQL), `7880` (LiveKit signaling), or `8080` (API). Port `5349/tcp` is not published in this template; TURN/TLS on 443 later needs a layer-4 front, see [TURN](#turn-built-in-livekit-server).
4. **Create a production root `.env` on the VPS** (never commit it; do not copy dev secrets). `VIMTO_HOST=0.0.0.0` and `VIMTO_PORT=8080` are set by Compose, not needed in `.env`:

   ```dotenv
   # Core API / database
   POSTGRES_PASSWORD=<strong-url-safe-db-password>
   DATABASE_URL=postgres://vimto:<same-strong-url-safe-db-password>@postgres:5432/vimto
   VIMTO_ENV=production
   VIMTO_JWT_SECRET=<at-least-32-random-characters>
   VIMTO_REGISTRATION_CODE=<private-invite-code>
   VIMTO_CORS_ORIGINS=http://tauri.localhost,https://tauri.localhost,tauri://localhost

   # LiveKit
   LIVEKIT_URL=wss://livekit.<domain>
   LIVEKIT_API_KEY=<livekit-api-key>
   LIVEKIT_API_SECRET=<at-least-32-random-characters>

   # Caddy / domains
   API_DOMAIN=api.<domain>
   LIVEKIT_DOMAIN=livekit.<domain>
   ACME_EMAIL=<ops-email-for-acme>

   # Optional
   # BACKUP_RETENTION_DAYS=14
   # BACKUP_INTERVAL_SECONDS=86400
   # BACKUP_REMOTE=
   # VIMTO_ACCESS_TOKEN_TTL_SECS=900
   # VIMTO_REFRESH_TOKEN_TTL_DAYS=30
   # VIMTO_WS_TICKET_TTL_SECS=60
   # VIMTO_PRESENCE_GRACE_SECS=30
   # VIMTO_VOICE_TOKEN_TTL_SECS=600
   # VIMTO_CALL_RING_TIMEOUT_SECS=30
   # RUST_LOG=vimto_api=info,tower_http=info
   ```

   Notes:
   - Inside Compose, the database hostname is `postgres`, not `127.0.0.1` (dev uses `127.0.0.1`). `POSTGRES_PASSWORD` and the password inside `DATABASE_URL` must match; use URL-safe characters for the DB password (or percent-encode it in `DATABASE_URL`).
   - `VIMTO_ENV=production` requires `VIMTO_CORS_ORIGINS` explicitly; do not leave the dev localhost origins as the only allowlist.
   - Generate secrets with a password manager or e.g. `openssl rand -hex 32`. `LIVEKIT_API_SECRET` and `VIMTO_JWT_SECRET` must be at least 32 characters.
   - `API_DOMAIN`, `LIVEKIT_DOMAIN`, and `ACME_EMAIL` are **production-only** variables consumed by Caddy; `LIVEKIT_URL` should use `wss://livekit.<domain>` in production.
5. **Edit `infrastructure/livekit/livekit.yaml` placeholders**:
   - `webhook.api_key`: replace `REPLACE_WITH_LIVEKIT_API_KEY` with the real `LIVEKIT_API_KEY` from root `.env`. The webhook signer uses the matching API secret.
   - `webhook.urls[0]`: replace `https://api.example.com/internal/livekit/webhook` with `https://<API_DOMAIN>/internal/livekit/webhook`.
   - `turn.domain`: replace `turn.example.com` with `turn.<domain>` (reserve the DNS record now if TURN/TLS may be enabled later).
   - Optional: if STUN discovers the wrong public IP, set `rtc.node_ip: <VPS public IPv4>` and/or investigate `use_external_ip`.
   - Do **not** add a `keys:` block: Compose supplies keys through `LIVEKIT_KEYS` as `"<LIVEKIT_API_KEY>: <LIVEKIT_API_SECRET>"`. The space after `:` is required by LiveKit. If the webhook API key does not match a configured key, LiveKit logs an `api_key is required to use webhooks` error.
6. **Render the Compose config, then start** (from repo root; root `.env` is not auto-loaded):

   ```bash
   docker compose --env-file .env -f infrastructure/docker-compose.prod.yml config --quiet
   docker compose --env-file .env -f infrastructure/docker-compose.prod.yml up -d --build
   docker compose --env-file .env -f infrastructure/docker-compose.prod.yml ps
   docker compose --env-file .env -f infrastructure/docker-compose.prod.yml logs -f api caddy livekit backup
   ```

   - The first build compiles `vimto-api` in release mode (slow). `Cargo.lock` must be current; the Dockerfile builds with `--locked -p vimto-api`.
   - The API applies embedded SQLx migrations automatically at startup; aborting on migration failure is intentional. There are no down migrations.
   - Caddy obtains TLS certificates on first start; DNS for `api.<domain>` and `livekit.<domain>` must already resolve and ports 80/443 must be reachable, or ACME will fail/retry.
   - Check containers with `ps` (API, Postgres, and LiveKit should be healthy).
7. **Stop/update**:

   ```bash
   docker compose --env-file .env -f infrastructure/docker-compose.prod.yml down
   docker compose --env-file .env -f infrastructure/docker-compose.prod.yml up -d --build
   ```

### API image (`docker/api.Dockerfile`)

- Multi-stage: `rust:1.98.1-bookworm` compiles the workspace binary with `cargo build --release --locked -p vimto-api`; `debian:bookworm-slim` is the runtime.
- Build context is the repository root (`context: ..` in `docker-compose.prod.yml`) and `.dockerignore` excludes `apps/`, `docs/`, `.git`, target/node_modules/dist, backups, and env files. The Dockerfile copies only `Cargo.toml`, `Cargo.lock`, `crates/`, `server/api/`, and `migrations/` (migrations are embedded by `sqlx::migrate!("../../migrations")`).
- Runtime image has `ca-certificates` (outbound TLS) and `curl` (healthcheck), runs as non-root UID/GID `10001`, exposes `8080`, and starts `/usr/local/bin/vimto-api`.
- Compose runs it with no published ports, read-only root filesystem with `/tmp` tmpfs, `cap_drop: ALL`, and `no-new-privileges`.
- Plain Docker layer caching is used (no cargo-chef): dependency compilation reruns when copied sources change. If a future workspace member lives outside `crates/`, `server/api/`, or `migrations/`, update the `COPY` lines.
- The full `docker build` was **not** run locally (slow release build); only `docker build --check` was run. See [Not verified locally](#not-verified-locally).

---

## TURN (built-in LiveKit server)

Decision: use LiveKit's built-in TURN capability; there is **no separate coturn service**.

Current configuration in `infrastructure/livekit/livekit.yaml`:

```yaml
turn:
  enabled: true
  domain: turn.example.com   # replace with turn.<domain>
  udp_port: 3478
  tls_port: 0                # TURN/TLS intentionally disabled
```

- **TURN over UDP + STUN is enabled** on `udp_port: 3478`, published as `3478:3478/udp` in `docker-compose.prod.yml`. Open `3478/udp` on the VPS firewall. This provides relay over UDP and STUN on the same port; clients still need UDP access.
- **TURN/TLS is not enabled in this template.** LiveKit v1.14.1 always advertises TURN/TLS to clients as `turns:<turn.domain>:443` whenever `turn.tls_port > 0`, regardless of the configured listener port (`pkg/service/roommanager.go`). Stock Caddy (`caddy:2.11.9-alpine`) in this repository owns TCP 443 for HTTPS/WSS and does not include a layer-4 SNI router, so setting `tls_port: 5349` here would advertise port 443 that nothing serves for TURN. That is why `tls_port` is `0` and port `5349` is not published.

### Enabling TURN/TLS later (recommended path)

Users behind networks that block UDP need TURN/TLS on TCP 443. The current upstream LiveKit VM deployment docs (checked Dec 2026) recommend terminating/proxying TURN/TLS on 443 via Caddy built with layer-4/SNI support; LiveKit's official generator uses a custom `livekit/caddyl4` Caddy image with `caddy-l4` and a Caddy YAML config. It can also issue the TURN domain certificate automatically. The trade-off is that stock `caddy:2.11.9-alpine` and the `Caddyfile` in this repo cannot do SNI routing on 443.

If you need TURN/TLS, the manual steps are:

1. Create DNS `turn.<domain>` pointing at the VPS; keep TCP 443 open (already required) and `3478/udp`.
2. Replace/augment the stock Caddy front with a layer-4 SNI router on TCP 443 that sends `turn.<domain>` to LiveKit's TURN/TLS listener while still serving `api.<domain>` and `livekit.<domain>` HTTPS/WSS. LiveKit's generated `livekit/caddyl4` deployment is the reference; certificate issuance for the TURN domain must work there.
3. In `livekit.yaml`, set `turn.tls_port: 5349` and either:
   - mount a certificate/key for `turn.<domain>` at `/etc/livekit/certs/fullchain.pem` and `/etc/livekit/certs/privkey.pem` (add a `./livekit/certs:/etc/livekit/certs:ro` volume in Compose) and set `turn.cert_file` / `turn.key_file`; or
   - set `turn.external_tls: true` if the layer-4 proxy terminates TLS and forwards plaintext TURN to port 5349. When a proxy hides client addresses, review LiveKit's `turn.proxy_protocol` / `turn.proxy_protocol_trusted_cidrs` settings in its sample config.
4. Use a certificate that matches the TURN domain; LiveKit's TURN/TLS listener requires valid cert/key files (or external TLS) when `tls_port > 0`.
5. Verify from a network that blocks UDP; do not assume it works from the same LAN.

No certs are committed to the repo; `infrastructure/livekit/certs/` is gitignored and not created until needed.

### Host-networking alternative

LiveKit's Docker guidance often recommends `network_mode: host` to avoid Docker bridge/NAT issues with WebRTC candidates. Host networking simplifies port exposure (7880, 7881, 50000-50100/udp, 3478/udp bind directly on the host), but on a single public IP it **still cannot share TCP 443** between Caddy HTTPS/WSS and LiveKit TURN/TLS without a layer-4 SNI router. This stack keeps bridge networking with explicit port mappings (per project architecture); if switching to host networking later, update all service addresses in Caddyfile/Compose (e.g. `127.0.0.1:7880`) and re-check the firewall.

LiveKit does not need Redis for a single node (current template has none). Redis becomes necessary only when running multiple LiveKit nodes; no Redis service is planned for single-VPS v1.

---

## Backups and restore

### Backup sidecar

Service `backup` in `docker-compose.prod.yml`:

- Image `postgres:17-alpine`, entrypoint `["/bin/sh", "/usr/local/bin/backup-postgres.sh"]`, command `["--loop"]`.
- Runs a backup immediately on startup, then sleeps `BACKUP_INTERVAL_SECONDS` (default `86400`) between runs. It retries after a failed run and logs failures.
- Connection uses libpq env vars `PGHOST=postgres`, `PGPORT=5432`, `PGDATABASE=vimto`, `PGUSER=vimto`, `PGPASSWORD` from `POSTGRES_PASSWORD` (no credentials on the command line and none stored in the script).
- Each dump is a compressed custom-format `pg_dump` (`--format=custom --compress=6 --no-owner --no-privileges`), written atomically to `/backups/vimto-YYYYMMDDTHHMMSSZ.dump`. The host bind mount is `infrastructure/backups/` (gitignored). Files are created with `umask 077` (mode `0600`).
- Retention removes `vimto-*.dump` files older than `BACKUP_RETENTION_DAYS` days after each successful backup (default `14`; approximate calendar-day `find -mtime` semantics). `BACKUP_RETENTION_DAYS` must be a positive integer.
- No public ports; it only talks to `postgres` over the private Compose network.
- **Offsite copy hook (optional):** set `BACKUP_REMOTE` (e.g. `s3:my-bucket/vimto-backups`) and the script will run `rclone copy <dump> <BACKUP_REMOTE>` after a successful local dump. The stock `postgres:17-alpine` image does **not** include `rclone`; if `BACKUP_REMOTE` is set without `rclone`, the script logs a warning and still keeps the local dump. To use the hook automatically, build a custom backup image adding `rclone` plus a mounted `rclone.conf`; alternatively, copy from the host with a separate cron/systemd timer:

  ```bash
  rclone copy infrastructure/backups "$BACKUP_REMOTE" --include 'vimto-*.dump'
  ```

  Offsite copying is not automated in this repository, and backups are unencrypted at the dump level (rely on host/remote encryption or `age`/GPG as a future hardening step).

### Manual backup

```bash
# from repo root on the VPS (or WSL/Git Bash with Docker); stack must be running
sh scripts/backup-postgres.sh
```

The host wrapper runs `docker compose ... run --rm --no-deps backup --once` using `COMPOSE_FILE` (default `infrastructure/docker-compose.prod.yml`) and `ENV_FILE` (default `.env`). You can also trigger a backup inside the running sidecar:

```bash
docker compose --env-file .env -f infrastructure/docker-compose.prod.yml exec -T backup /bin/sh /usr/local/bin/backup-postgres.sh --once
```

### Restore drill (run after deployment and before relying on backups)

`scripts/restore-postgres.sh` restores a custom-format dump through the Compose `postgres` service using `pg_restore --clean --if-exists --no-owner --no-privileges --exit-on-error --single-transaction`. It uses the container's `POSTGRES_PASSWORD`; no DB password is passed on the host command line.

1. **Take a fresh backup** and note the filename:

   ```bash
   sh scripts/backup-postgres.sh
   ls -lh infrastructure/backups/
   ```

2. **Restore into a scratch database** (never overwrite `vimto` for a drill). `RESTORE_CREATE_DB=1` creates the target database if missing:

   ```bash
   RESTORE_DB=vimto_restore RESTORE_CREATE_DB=1 \
     sh scripts/restore-postgres.sh infrastructure/backups/vimto-<timestamp>.dump --yes
   ```

3. **Verify schema, migrations, and row counts** in the scratch DB:

   ```bash
   docker compose --env-file .env -f infrastructure/docker-compose.prod.yml exec -T postgres \
     sh -c 'PGPASSWORD="$POSTGRES_PASSWORD" psql -h 127.0.0.1 -U "$POSTGRES_USER" -d vimto_restore \
       -c "\dt" \
       -c "SELECT version, description, success FROM _sqlx_migrations ORDER BY version;" \
       -c "SELECT count(*) AS users FROM users;"'
   ```

   Confirm the expected tables exist (for example `users`, `communities`, `channels`, `messages`, and call/voice tables once Phase 6 migrations exist), all `_sqlx_migrations` rows have `success = t`, and row counts look sane. Record the drill date/result in ops notes.

4. **Drop the scratch database**:

   ```bash
   docker compose --env-file .env -f infrastructure/docker-compose.prod.yml exec -T postgres \
     sh -c 'PGPASSWORD="$POSTGRES_PASSWORD" dropdb -h 127.0.0.1 -U "$POSTGRES_USER" --if-exists vimto_restore'
   ```

### Full production recovery from a backup (disaster only)

Stop writers first. The example drops and recreates the `vimto` database so objects added after the dump do not linger; this is destructive, so confirm the dump file first.

```bash
docker compose --env-file .env -f infrastructure/docker-compose.prod.yml stop caddy api backup

# Recreate an empty database owned by vimto (API is stopped, --force closes stragglers)
docker compose --env-file .env -f infrastructure/docker-compose.prod.yml exec -T postgres \
  sh -c 'PGPASSWORD="$POSTGRES_PASSWORD" dropdb -h 127.0.0.1 -U "$POSTGRES_USER" --if-exists --force vimto && PGPASSWORD="$POSTGRES_PASSWORD" createdb -h 127.0.0.1 -U "$POSTGRES_USER" vimto'

sh scripts/restore-postgres.sh infrastructure/backups/vimto-<timestamp>.dump --yes

docker compose --env-file .env -f infrastructure/docker-compose.prod.yml up -d --build
docker compose --env-file .env -f infrastructure/docker-compose.prod.yml ps
docker compose --env-file .env -f infrastructure/docker-compose.prod.yml logs --tail 100 api backup
```

The restored dump already contains `_sqlx_migrations`, so API startup should find no pending migrations; check API logs and `/healthz`/`/readyz` through the public API domain.

If the PostgreSQL **volume itself** is lost/corrupt, after confirming a backup exists: stop the stack (`down`), remove the Compose volume (`vimto_postgres-data`), start `postgres` fresh with the same env, run the restore above, then start the remaining services. Removing a volume is irreversible.

---

## Environment variable notes (for `docs/` and `.env.example`)

Owned by the lead/docs teammate; listed here for coordination.

- **Dev `.env.example` additions (Phase 6):**
  - `LIVEKIT_URL=ws://127.0.0.1:7880`
  - `LIVEKIT_API_KEY=devkey`
  - `LIVEKIT_API_SECRET=vimto_dev_livekit_secret_0123456789abcdef`
  These match `infrastructure/livekit/livekit.dev.yaml` and the dev API's reference values. Prod compose already expects `LIVEKIT_URL`, `LIVEKIT_API_KEY`, `LIVEKIT_API_SECRET` from root `.env`.
- **Production-only root `.env` additions (do not bake into dev `.env.example` values):**
  - Required by prod Compose/Caddy: `API_DOMAIN`, `LIVEKIT_DOMAIN`, `ACME_EMAIL`
  - Required by prod API/LiveKit (already named above): `VIMTO_JWT_SECRET`, `VIMTO_REGISTRATION_CODE`, `VIMTO_CORS_ORIGINS` (explicit in production), `LIVEKIT_URL=wss://livekit.<domain>`, `LIVEKIT_API_KEY`, `LIVEKIT_API_SECRET`
  - Optional prod: `BACKUP_RETENTION_DAYS`, `BACKUP_INTERVAL_SECONDS`, `BACKUP_REMOTE`, `RUST_LOG`, TTL overrides (`VIMTO_ACCESS_TOKEN_TTL_SECS`, `VIMTO_REFRESH_TOKEN_TTL_DAYS`, `VIMTO_WS_TICKET_TTL_SECS`, `VIMTO_PRESENCE_GRACE_SECS`, `VIMTO_VOICE_TOKEN_TTL_SECS`, `VIMTO_CALL_RING_TIMEOUT_SECS`). All optional API vars are passed through with documented defaults in `docker-compose.prod.yml` (900, 30, 60, 30, 600, 30; `RUST_LOG` defaults to `vimto_api=info,tower_http=info`).
  - Script-only: `COMPOSE_FILE`, `ENV_FILE`, `RESTORE_DB`, `RESTORE_CREATE_DB`
- `VIMTO_HOST=0.0.0.0` and `VIMTO_PORT=8080` are set by `docker-compose.prod.yml` for the API container.
- `POSTGRES_PASSWORD` in prod must match the password in `DATABASE_URL`, whose host must be `postgres` inside Compose. Dev uses `127.0.0.1`.

---

## Manual follow-ups & known limitations

- **Not deployed / not verified on a real VPS** (see next section).
- **Client IP behind Caddy:** the API rate limiter currently keys by TCP peer address. Behind Caddy, every client appears as the Caddy container IP, so per-IP limits become shared/global until the backend trusts `X-Forwarded-For`/`Forwarded` from known proxies. Caddy sends forwarding headers by default; Caddy's global `servers { trusted_proxies ... / client_ip_headers ... }` options are future hooks, and the backend does not consume them yet. Do not treat current rate limiting as per-client in production until Phase 8 hardening addresses this.
- **TURN/TLS is disabled** (`turn.tls_port: 0`): only TURN/UDP + STUN on `3478/udp` is enabled. UDP-blocked networks need the layer-4 setup described under [TURN](#turn-built-in-livekit-server).
- **Database maintenance/pruning job:** expired refresh tokens (and any other retention cleanup) are not pruned automatically; `refresh_tokens_expires_at_idx` exists, but no scheduled SQL pruning job is configured. Backup dump retention **is** handled by the backup sidecar.
- **Offsite backups** are not automated by default; the rclone hook needs a custom image or a host-side timer. Test the restore drill before relying on any backup.
- **No host provisioning/IaC:** OS hardening, Docker installation, firewall rules, DNS, and TLS/ACME issuance are manual. There is no Terraform/Ansible, no Caddy admin hardening beyond defaults, and no log shipping/monitoring stack.
- **Single-node assumptions:** no Redis, no multi-node LiveKit clustering, no horizontal scaling. In-memory rate limits/presence/tickets require Redis/backing services when scaling.
- **Postgres tuning is minimal:** `shm_size: 256mb` and default `postgres:17-alpine` settings; tune for the VPS RAM if needed. No automatic major-version upgrades. Named volumes (`vimto_postgres-data`, `vimto_caddy-data`) are not automatically backed up (only logical DB dumps).
- **Caddy has no healthcheck** and waits for API health on start. If the API fails to become healthy, Caddy stays down with it; check API logs first.
- **STUN external-IP detection** can fail or select the wrong address on unusual NAT setups; use `rtc.node_ip` override if needed. Logs from a local Docker check showed STUN discovering a public IP while self-ping validation timed out (normal on some networks); on a real VPS with a routable public IP this must be verified with actual clients.
- **No static frontend hosting** in Caddy; clients are the Tauri desktop app/Android build talking to `api.<domain>` and `wss://livekit.<domain>`.

---

## Validation performed locally (Dec 2026)

These checks were run on the Windows dev host (Docker 29.7.2 / Compose v5.5.0) without deploying to a VPS:

- `docker compose --env-file .env.example -f infrastructure/docker-compose.yml config --quiet` — **passed** (exit 0); dev project `vimto-dev` renders Postgres + LiveKit (`v1.14.1`) with expected ports, mounts, healthchecks, `extra_hosts` (`host.docker.internal:host-gateway`), and the enabled dev webhook config from `livekit.dev.yaml`.
- `docker compose --env-file <temporary placeholder env> -f infrastructure/docker-compose.prod.yml config --format json` — **passed** (exit 0); rendered `vimto` project with all five services, internal-only API/Postgres, published Caddy/LiveKit ports, volumes, healthchecks, logging options, `LIVEKIT_KEYS` as a quoted `"key: secret"` string, and all optional API tuning pass-throughs. With optional vars unset, the API renders defaults `900`, `30`, `60`, `30`, `600`, `30` for the six TTL/timeout variables and `RUST_LOG=vimto_api=info,tower_http=info`; explicit overrides pass through. The temporary env file lived outside the repository and was deleted. Running prod `config` with the current `.env.example` alone is expected to fail fast because it does not yet contain production-only `LIVEKIT_*`, `API_DOMAIN`, `LIVEKIT_DOMAIN`, `ACME_EMAIL`, `VIMTO_JWT_SECRET`, or `VIMTO_REGISTRATION_CODE`.
- **Dev LiveKit container test (webhook enabled):** recreated only `vimto-dev-livekit` with `docker compose --env-file .env -f infrastructure/docker-compose.yml up -d --force-recreate livekit`. LiveKit `v1.14.1` started, logged `starting LiveKit server` / `rtc.portTCP: 7881` / `rtc.portICERange: [50000, 50100]` with no config errors or webhook warnings, served `200 OK` at `http://127.0.0.1:7880/`, and reported Docker health `healthy`. From inside the container, `http://host.docker.internal:8080/healthz` reached the host-run API and returned its healthy JSON. Dev Postgres, API, and Vite were left running. Actual webhook event delivery (LiveKit → API `/internal/livekit/webhook`) was not triggered or verified.
- **Production LiveKit template schema check:** started a temporary disposable `livekit/livekit-server:v1.14.1` container with the prod `livekit.yaml` copied to a temp file with the documented webhook `api_key`/URL placeholders replaced and a test `LIVEKIT_KEYS`. Logs reached `Starting TURN server ... turn.portUDP: 3478` and `starting LiveKit server` (`portHttp: 7880`, `rtc.portTCP: 7881`, range `[50000, 50100]`), then the container was force-removed. With the unedited placeholder webhook key, LiveKit logs `api_key is required to use webhooks`; edit the placeholder as documented.
- **Caddyfile:** `caddy fmt` and `caddy validate --config /etc/caddy/Caddyfile --adapter caddyfile` using `caddy:2.11.9-alpine` with placeholder env values — **valid configuration**, no formatting warnings.
- **Shell scripts:** `sh -n scripts/backup-postgres.sh` and `sh -n scripts/restore-postgres.sh` inside `postgres:17-alpine`, plus Git Bash `bash -n` — **passed**.
- **API Dockerfile:** `docker build --check -f infrastructure/docker/api.Dockerfile .` — **passed, no warnings**. The base image references resolved (`rust:1.98.1-bookworm`, `debian:bookworm-slim`). A full `docker build` / image run was **skipped** (slow release compile).

### Not verified locally

- Actual VPS provisioning, deployment, or uptime; no real VPS was touched.
- Real DNS, firewall rules, ACME/TLS certificate issuance/renewal, and real domain HTTPS/WSS.
- Real WebRTC audio, microphone permissions, Android/media devices, or media/UDP/TURN paths across real NATs/firewalls; only `/` health and config startup were checked.
- TURN/TLS on 443 (intentionally disabled) and the layer-4 SNI setup.
- Full `docker build` of the API image and running the built `vimto-api` container (read-only rootfs, non-root, healthcheck, LiveKit client env wiring).
- Production Compose stack startup, container-to-container connectivity, Caddy→API/LiveKit WebSocket proxying, and LiveKit webhook delivery/signature verification.
- Backup sidecar daily loop, retention, offsite `rclone` hook, `scripts/backup-postgres.sh` one-off host wrapper, and `scripts/restore-postgres.sh` end-to-end restore (scripts were syntax-checked only; no production restore drill has been run).
- STUN external-IP detection on a real public-IP VPS.
