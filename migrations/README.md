# Migrations

SQLx migrations for the Vimto PostgreSQL database live in this directory.

- Files use SQLx timestamp naming (`YYYYMMDDHHMMSS_description.sql`) and are
  forward-only in shared environments.
- Phase 1 adds the first real schema: `users` (with `citext` usernames) and
  `refresh_tokens` (rotation families, SHA-256 token hashes).
- Phase 2 adds `communities`, `community_members` (roles with at most one
  owner per community), and `channels` (`citext` names unique per community).
- The API embeds this directory at compile time with
  `sqlx::migrate!("../../migrations")` (declared in `server/api/src/lib.rs`)
  and applies pending migrations automatically at startup, right after the
  PostgreSQL pool connects. A failed migration aborts startup.
- `sqlx-cli` (`sqlx migrate add`, `sqlx migrate run`, `sqlx migrate info`) can
  still be used manually for local work; the migrator records applied versions
  in `_sqlx_migrations`.
