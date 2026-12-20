# Vimto Infrastructure

This directory holds deployment and local infrastructure assets. **Only the development PostgreSQL stack exists today.** Production compose, Caddy config, LiveKit config, and backup jobs are planned for Phase 8 and are not built yet.

## Development PostgreSQL

Prerequisites: Docker with Compose v2, and a root `.env` created from `.env.example`. The password in `POSTGRES_PASSWORD` must match the password in `DATABASE_URL`.

Because the compose file is under `infrastructure/`, Compose does **not** auto-load the root `.env`. Run all commands from the repository root and pass `--env-file .env` explicitly.

```powershell
# First-time setup
Copy-Item .env.example .env
# Edit .env and set matching POSTGRES_PASSWORD / DATABASE_URL values

# Start PostgreSQL and wait for it to become healthy
docker compose --env-file .env -f infrastructure/docker-compose.yml up -d

# Show status (look for "healthy")
docker compose --env-file .env -f infrastructure/docker-compose.yml ps

# Follow PostgreSQL logs
docker compose --env-file .env -f infrastructure/docker-compose.yml logs -f postgres

# Stop and remove the container (keeps the named data volume)
docker compose --env-file .env -f infrastructure/docker-compose.yml down

# Stop and remove the container AND delete local database data (destructive)
docker compose --env-file .env -f infrastructure/docker-compose.yml down -v
```

The stack uses Compose project name `vimto-dev`, container `vimto-dev-postgres`, and named data volume key `vimto-postgres` (Docker volume `vimto-dev_vimto-postgres`).

### Development port map

| Service | Host binding | Container port | Notes |
| --- | --- | --- | --- |
| PostgreSQL | `127.0.0.1:5432` | `5432/tcp` | Loopback only; not reachable from other machines. |

## Planned production topology (Phase 8, not implemented)

Single Linux VPS running Docker Compose, with Caddy terminating TLS and reverse-proxying the API.

| Component | Public exposure | Port(s) | Notes |
| --- | --- | --- | --- |
| Caddy | Public | `80/tcp`, `443/tcp` | Reverse proxy and TLS termination. |
| API | Not public | `8080/tcp` | Rust/Axum API, reachable only by Caddy on the internal network. |
| LiveKit | Media ports public; signaling via Caddy | `7881/tcp`, `50000-50100/udp` direct on the VPS firewall | `7880/tcp` (signaling/WebSocket/API) is reached only through Caddy at `livekit.<domain>` and never published directly; `7881/tcp` is ICE/TCP fallback and the UDP range carries media. Media traffic must not be proxied through Caddy. |
| PostgreSQL | Never publicly exposed | `5432/tcp` (internal only) | No host port mapping in production; private Docker network only. |

**TURN decision:** use LiveKit's built-in TURN capability rather than a separate coturn service.

`infrastructure/caddy/` and `infrastructure/livekit/` are empty placeholders for Phase 8. No production compose file, Caddyfile, LiveKit config, or backup jobs exist yet.
