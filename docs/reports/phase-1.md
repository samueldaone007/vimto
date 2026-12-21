# Phase 1 Report — Auth & users (+ Cordial Press UI)

**Status:** Complete. All acceptance criteria met at the API and component level; the real Windows Tauri window (keyring round-trip) is still unverified.

## Delivered

- **Backend (`crates/auth`, `server/api`, `migrations`, `crates/common`):**
  - Migrations `20261221000001_create_auth_tables.sql` (`users`, `refresh_tokens`, `citext`) and `20261221000002_refresh_tokens_expires_at_idx.sql`; embedded migrator auto-runs at startup.
  - Env: required `VIMTO_REGISTRATION_CODE` (constant-time, trimmed + uppercased comparison) and `VIMTO_JWT_SECRET` (≥32 bytes); optional `VIMTO_ACCESS_TOKEN_TTL_SECS` (900; 1–3600) and `VIMTO_REFRESH_TOKEN_TTL_DAYS` (30; 1–365).
  - `POST /v1/auth/register` (201 `{user}`; 403 invalid code, 409 taken), `/login` (200 token bundle; 401 generic), `/refresh` (rotation, family revocation on reuse), `/logout` (204, idempotent, own token only); `GET/PATCH /v1/users/me`, `GET /v1/users/{id}`.
  - Argon2id (spawn_blocking, dummy verify for unknown users), HS256 access JWT (~15 min, `iss=vimto`, `typ=access`), opaque 32-byte refresh tokens stored as SHA-256, refresh rotation + family revocation serialized with `pg_advisory_xact_lock`.
  - In-process sliding-window rate limiter behind a trait: register 5/h/IP; login 10/5 min/IP + 5/5 min/username (failures counted only); refresh 60/5 min/IP; community join 10/5 min/IP. 429 + CORS-exposed `Retry-After`.
  - Hardening: `Cache-Control: no-store` on `/v1/*`, redacted `Debug` for secret-bearing types, production requires explicit `VIMTO_CORS_ORIGINS`, early login input bounds, reuse-detection `warn!` log (ids only).
- **Frontend (`apps/desktop`):** login, register (invite code), splash/restore-failed states, Phase 1 authenticated shell with profile editor + sign out + health colophon; access token in memory, refresh token in OS keychain via Tauri `keyring` commands (`com.vimto.desktop` / `vimto-refresh-token`), browser-dev in-memory fallback; single-flight refresh; register auto-signs-in (fallback to prefilled login). Zero `localStorage`.
- **Design:** `Cordial Press` identity (`docs/design/BRAND.md` + rewritten tokens/UX/components/wireframes): Drop-as-tittle wordmark, stamp mechanics (hard offset print shadows, 90 ms press), numbered ledger structure, invitation-slip auth, Azeret Mono accent (26 KB, OFL) + Fraunces (OFL), new Cordial Press app icon. 112 contrast pairs verified, 0 failures.
- **Docs/env:** `.env.example`, `README.md`, `docs/{ARCHITECTURE,PROTOCOL,DEVELOPMENT,ROADMAP}.md`, `infrastructure/README.md`, `context.md`.

## Verification

- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --workspace` — pass.
- `cargo test --workspace` — **78 passed** at Phase 1 scope (25 API unit, 24 auth integration, 5 health, 20 auth-crate unit, 4 common); later Phase 2 backend raised the workspace total to 100.
- `pnpm --dir apps/desktop typecheck` and `build` — pass (Azeret 26.16 kB + Fraunces 121.01 kB bundled; CSS 67.43 kB, JS 264.8 kB).
- Lead live smoke (API + dev Postgres): register/login/refresh rotation/reuse-revokes-family/logout/me/patch/get-user/401s/429 behavior with `Retry-After` + CORS expose + `no-store` — all passed.
- Independent read-only security review: **no MUST issues**; SHOULD findings fixed (failure-only login limiter, refresh-family race serialization, etc.).
- Frontend visually checked by the frontend agent via headless Edge against the production build (dark/light, 1280/1024/900/360 widths, error states, stubbed Tauri restore).

## Deferred / not verified (needs a human or a later phase)

- Real Tauri desktop window E2E: `pnpm --dir apps/desktop tauri dev` + Windows Credential Manager round-trip + real rendering of Segoe UI Variable / splash animation.
- Trusted-proxy client IP (`X-Forwarded-For` only from configured proxies) + IPv6 `/64` rate-limit keying behind Caddy — Phase 8.
- Refresh-token pruning job; post-logout access-token residual window (≤ access TTL); oversized body stays `400 BAD_REQUEST` (not 413) — documented, deferred.
- Android build / screen-reader manual pass.
