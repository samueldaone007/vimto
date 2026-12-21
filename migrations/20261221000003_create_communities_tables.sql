-- Phase 2: communities, membership roles, and channels.

CREATE TABLE communities (
    id uuid PRIMARY KEY,
    name text NOT NULL,
    description text NULL,
    icon_url text NULL,
    owner_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    invite_code text NOT NULL UNIQUE,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE community_members (
    community_id uuid NOT NULL REFERENCES communities(id) ON DELETE CASCADE,
    user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role text NOT NULL CHECK (role IN ('owner', 'admin', 'member')),
    joined_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (community_id, user_id)
);

CREATE INDEX community_members_user_id_idx ON community_members (user_id);

-- At most one owner per community.
CREATE UNIQUE INDEX community_members_single_owner_idx
    ON community_members (community_id)
    WHERE role = 'owner';

CREATE TABLE channels (
    id uuid PRIMARY KEY,
    community_id uuid NOT NULL REFERENCES communities(id) ON DELETE CASCADE,
    name citext NOT NULL,
    topic text NULL,
    kind text NOT NULL CHECK (kind IN ('text', 'voice')),
    position integer NOT NULL DEFAULT 0 CHECK (position >= 0 AND position <= 1000),
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (community_id, name)
);

CREATE INDEX channels_community_kind_position_idx
    ON channels (community_id, kind, position);
