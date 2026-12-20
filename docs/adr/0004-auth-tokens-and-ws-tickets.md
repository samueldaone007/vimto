# ADR-0004: Auth Tokens and Single-Use WebSocket Tickets

- **Status:** Accepted
- **Date:** 2026-12-20

## Context

Vimto clients (Tauri desktop and Android WebView) need resilient sessions without requiring users to log in repeatedly, while keeping credential theft and token leakage expensive for an attacker. Constraints:

- Browsers/WebViews cannot use `Authorization` headers on WebSocket upgrades, so the usual workaround is putting the access token in the WebSocket URL — where it leaks into proxy logs, history, and error reports.
- Long-lived JWTs cannot be revoked, and long-lived bearer tokens in client storage are a high-value target.
- The platform is private and invite-only; abandoned or shared registration links must not allow open sign-ups.
- Passwords must be resistant to offline cracking if the database is ever leaked.
- The system is single-instance with in-process state (see [ADR-0006](0006-single-instance-presence-event-bus.md)) but should not need a rewrite when Redis is introduced.

## Decision

**Passwords**
- Hash with **Argon2id**; store only the hash. Never log or return passwords or hashes.

**Sessions**
- **Access token:** short-lived JWT, **~15 minutes**, sent as `Authorization: Bearer <token>`.
- **Refresh token:** opaque **32 random bytes**, lifetime **~30 days**. Only its **SHA-256 hash** is stored (`refresh_tokens.token_hash`), never the plaintext. Rotated on every use: the old row is marked revoked and linked via `replaced_by`; the replacement is issued in the same `family_id`. **Reuse** of any rotated or revoked token triggers revocation of the **entire family**, forcing re-authentication.
- **Client storage:** desktop/mobile clients keep the refresh token in OS secure storage — **never** `localStorage`. Refresh tokens are never placed in URLs.
- **Logout** revokes the refresh token so the session can no longer refresh.

**Registration**
- **Invite-code only.** The platform registration code is configured server-side via `VIMTO_REGISTRATION_CODE` (Phase 1) and required by `POST /v1/auth/register`. This is separate from per-community `invite_code` values.

**WebSocket authentication**
- `POST /v1/auth/ws-ticket` (authenticated with the access token) mints a **single-use ticket** with a **60-second TTL**, held in memory via the `TicketStore` trait.
- `GET /v1/ws?ticket=...` consumes the ticket atomically; invalid, expired, or already-used tickets are rejected with `401 UNAUTHORIZED` (error code `UNAUTHORIZED`, see [../PROTOCOL.md](../PROTOCOL.md#21-error-codes)) before upgrade.
- Access tokens are **never** placed in URLs or query strings.

**Rate limiting**
- An in-process, trait-abstracted rate limiter is applied to auth endpoints, WS ticket issuance, message send, and LiveKit token issuance (429 with `Retry-After`).

## Consequences

### Positive

- Short access-token lifetime limits the damage of a leaked JWT; refresh tokens are useless without the server-side hash mapping, and only the hash is at risk in a database leak.
- Rotation with family revocation detects refresh-token replay and shuts down the whole compromised session chain.
- WebSocket auth no longer puts long-lived credentials in URLs, logs, or browser history.
- Single-use, 60-second tickets are cheap to verify and cannot be replayed.
- Invite-only registration keeps the platform private without building a full invitation management system in v1.

### Negative

- Refresh adds a round-trip roughly every 15 minutes; clients must serialize refresh calls to avoid a race where two concurrent refreshes present the same token and trigger family revocation (a client-side single-flight refresh is required).
- Tickets and rate-limit counters live in one process: an API restart invalidates outstanding tickets, and multiple API replicas would not share ticket state until Redis adapters exist.
- The shared `VIMTO_REGISTRATION_CODE` is a single secret; if leaked, it must be rotated and the service redeployed.
- Password hashing (Argon2id) and refresh rotation add CPU and a database write per refresh — acceptable at 5–10 users.

### Follow-ups

- Phase 1: add `VIMTO_REGISTRATION_CODE` to `.env.example` as a placeholder, implement Argon2id hashing, rotation/family revocation, and rate limits; test that no plaintext tokens are stored.
- Phase 3: implement `TicketStore` + WS gateway and test invalid/reused/expired ticket rejection.
- Clients: implement single-flight refresh and secure-storage adapters; never persist refresh tokens in `localStorage`.
- If the API is ever scaled horizontally, provide Redis-backed `TicketStore` and rate-limiter adapters before running more than one replica.
- Consider per-user/session revocation lists or shorter refresh lifetimes only if a real need appears.
