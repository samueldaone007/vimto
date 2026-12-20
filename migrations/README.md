# Migrations

SQLx migrations for the Vimto PostgreSQL database live in this directory.

Phase 0 ships no schema yet. Later phases add `sqlx migrate` files here
(`YYYYMMDDHHMMSS_description.sql`) and embed them via
`sqlx::migrate!("./migrations")` from the API server.
