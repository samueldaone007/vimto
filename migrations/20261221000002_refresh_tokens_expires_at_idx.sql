-- Index supporting future refresh-token expiry pruning/sweeps.
-- Pruning itself is deferred (no background workers in Phase 1).

CREATE INDEX refresh_tokens_expires_at_idx ON refresh_tokens (expires_at);
