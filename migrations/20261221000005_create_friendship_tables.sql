-- Phase 5: friendships (canonical pair + request status) and user blocks.

CREATE TABLE friendships (
    id uuid PRIMARY KEY,
    user_a uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    user_b uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    requested_by uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    status text NOT NULL CHECK (status IN ('pending', 'accepted', 'declined')),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CHECK (user_a < user_b),
    CHECK (requested_by IN (user_a, user_b)),
    UNIQUE (user_a, user_b)
);

CREATE INDEX friendships_user_b_idx ON friendships (user_b);

CREATE TABLE user_blocks (
    blocker_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    blocked_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (blocker_id, blocked_id),
    CHECK (blocker_id <> blocked_id)
);

CREATE INDEX user_blocks_blocked_id_idx ON user_blocks (blocked_id);
