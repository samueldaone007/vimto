# Phase 8 Report — Production hardening templates & deployment readiness

**Status:** Templates + validation complete. **Not deployed, not verified on a real VPS.** Remaining items require you (server, domain, secrets, firewall, human media checks).

## Delivered (all validated locally)

- `infrastructure/docker-compose.prod.yml` (`name: vimto`): `api` (built from `infrastructure/docker/api.Dockerfile`, rust:1.98.1-bookworm → debian:bookworm-slim, non-root, internal :8080 only), `postgres` (17-alpine, persistent volume, no published ports), `livekit` (`livekit/livekit-server:v1.14.1`, built-in TURN, webhook → `https://api.<domain>/internal/livekit/webhook`), `caddy` (`caddy:2.11.9-alpine`; 80/443), `backup` (pg_dump sidecar). All optional tuning envs pass through to `api` with defaults (access 900 s, refresh 30 d, WS ticket 60 s, presence grace 30 s, voice token 600 s, call ring 30 s, `RUST_LOG`).
- `infrastructure/caddy/Caddyfile`: `api.<domain>` → `api:8080`, `livekit.<domain>` → `livekit:7880` (WebSockets pass through); env placeholders `API_DOMAIN`, `LIVEKIT_DOMAIN`, `ACME_EMAIL`.
- `infrastructure/livekit/livekit.yaml` production template: `LIVEKIT_KEYS` from env, `use_external_ip: true`, TCP 7881, UDP 50000–50100, built-in TURN (`turn.example.com` placeholder); TURN/TLS on 443 intentionally disabled (stock Caddy cannot L4-route; `caddy-l4` approach documented).
- `scripts/backup-postgres.sh`, `scripts/restore-postgres.sh` (syntax-checked, not executed), retention + optional offsite hook placeholders, restore drill documented in `infrastructure/README.md`.
- `.dockerignore`; `.gitignore` adds `infrastructure/backups/`, `infrastructure/livekit/certs/`.
- Dev stack (`infrastructure/docker-compose.yml` + `livekit.dev.yaml`): LiveKit included, **webhook enabled by default** → `http://host.docker.internal:8080/internal/livekit/webhook` (`extra_hosts: host.docker.internal:host-gateway`).
- Docs: `infrastructure/README.md` deployment runbook/ports/firewall/TURN/backup-restore/unverified list; project docs/ADRs updated across phases.

## Validated locally

- `docker compose config` for dev and prod (prod with temp placeholder env outside repo) — exit 0; services/ports/volumes/healthchecks checked.
- `caddy validate` exit 0; LiveKit prod config schema accepted in a disposable container; dev LiveKit container started/healthy (`GET :7880/` 200 `OK`) and reaches host API `/healthz` via `host.docker.internal`.
- `docker build --check -f infrastructure/docker/api.Dockerfile .` passed (image not fully built).
- Shell scripts: `bash -n` / `sh -n` pass.
- App CI (`.github/workflows/ci.yml`): rust job (fmt, clippy, test, build with Postgres service) + frontend job (pnpm frozen, typecheck, build) — unchanged, still matches the repo commands.

## Go-live checklist (needs you)

1. Provision a Linux VPS; point DNS A records for `api.<domain>` and `livekit.<domain>` (plus the TURN domain if enabling TURN/TLS via caddy-l4).
2. Open firewall: TCP 80, 443, 7881; UDP 3478, 50000–50100. Never publish Postgres or 7880 directly.
3. Fill the production root `.env` (fresh `POSTGRES_PASSWORD`, strong `DATABASE_URL`, `VIMTO_JWT_SECRET`, `VIMTO_REGISTRATION_CODE`, explicit `VIMTO_CORS_ORIGINS` with your client origin(s), LiveKit URL/key/secret ≥32 chars, domains, ACME email). Fill `infrastructure/livekit/livekit.yaml` placeholders (`turn` domain, API key, webhook URL, optional `node_ip`).
4. `docker compose --env-file .env -f infrastructure/docker-compose.prod.yml up -d --build` (Dockerfile release build not yet exercised end-to-end).
5. Configure and run the backup sidecar; **perform the restore drill** from `infrastructure/README.md` against a scratch volume.
6. Run a two-network voice/video check with real mics/cameras; verify LiveKit webhooks reach the API; check Caddy WS proxying; confirm TURN/relay behaviour on restrictive NATs.
7. Decide on TURN/TLS 443 (`caddy-l4` path) if 3478/udp is blocked on your networks.
8. Rotate the dev LiveKit key/secret and registration code; keep `.env` out of Git.

## Deferred hardening (not blocking go-live for 5–10 users)

- Trusted-proxy client IP (`X-Forwarded-For` only from configured proxies) + IPv6 `/64` rate-limit keying — today rate limits behind Caddy key on Caddy's IP; document/implement before exposing to untrusted users.
- Refresh-token pruning job; post-logout access-token residual window (≤ access TTL); oversized bodies stay 400 (not 413).
- Optional: code-splitting for the ~1 MB LiveKit client bundle; trusted-proxy config in Caddy; native Tauri release build + Windows Credential Manager E2E; Android `tauri android init` + WebRTC/WebView spike.

## Not verified locally

Real VPS deploy/DNS/ACME/TLS, firewall/UDP/TURN paths across NATs, full API production image build/run, Caddy→API/LiveKit WebSocket proxying, backup loop + restore execution, webhook delivery from a real LiveKit room to the public API.
