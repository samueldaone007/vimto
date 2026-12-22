-- Direct messages: canonical 1:1 conversations, messages, and read markers.

CREATE TABLE direct_conversations (
    id uuid PRIMARY KEY,
    user_a uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    user_b uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at timestamptz NOT NULL DEFAULT now(),
    last_message_at timestamptz NULL,
    UNIQUE (user_a, user_b),
    CHECK (user_a < user_b)
);

CREATE INDEX direct_conversations_user_a_idx ON direct_conversations (user_a);
CREATE INDEX direct_conversations_user_b_idx ON direct_conversations (user_b);

CREATE TABLE direct_messages (
    id uuid PRIMARY KEY,
    conversation_id uuid NOT NULL REFERENCES direct_conversations(id) ON DELETE CASCADE,
    author_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    content text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    edited_at timestamptz NULL,
    deleted_at timestamptz NULL
);

CREATE INDEX direct_messages_conversation_id_id_idx
    ON direct_messages (conversation_id, id DESC);
CREATE INDEX direct_messages_author_id_idx ON direct_messages (author_id);

CREATE TABLE direct_reads (
    user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    conversation_id uuid NOT NULL REFERENCES direct_conversations(id) ON DELETE CASCADE,
    last_read_message_id uuid NOT NULL REFERENCES direct_messages(id) ON DELETE CASCADE,
    updated_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, conversation_id)
);

CREATE INDEX direct_reads_conversation_id_idx ON direct_reads (conversation_id);
