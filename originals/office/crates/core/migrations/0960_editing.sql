CREATE TABLE editing_docs (
    file_id BIGINT PRIMARY KEY REFERENCES nodes(id) ON DELETE CASCADE,
    epoch BIGINT NOT NULL DEFAULT 1,
    head BIGINT NOT NULL DEFAULT 0,
    base_seq BIGINT NOT NULL DEFAULT 0,
    base_etag TEXT NOT NULL,
    checkpointing_until BIGINT NOT NULL DEFAULT 0,
    last_op_at BIGINT NOT NULL DEFAULT 0,
    last_op_connection TEXT,
    log_bytes BIGINT NOT NULL DEFAULT 0,
    updated_at BIGINT NOT NULL
);

CREATE TABLE editing_ops (
    file_id BIGINT NOT NULL REFERENCES editing_docs(file_id) ON DELETE CASCADE,
    epoch BIGINT NOT NULL,
    seq BIGINT NOT NULL,
    user_id BIGINT NOT NULL,
    connection TEXT NOT NULL,
    client_op_id TEXT NOT NULL,
    base_seq BIGINT NOT NULL,
    command TEXT NOT NULL,
    params JSONB NOT NULL,
    bytes INTEGER NOT NULL,
    created_at BIGINT NOT NULL,
    PRIMARY KEY (file_id, epoch, seq)
);

CREATE UNIQUE INDEX editing_ops_client_op ON editing_ops (file_id, epoch, user_id, client_op_id);
CREATE INDEX editing_ops_age ON editing_ops (created_at);

CREATE SEQUENCE editing_presence_rev;

CREATE UNLOGGED TABLE editing_presence (
    file_id BIGINT NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,
    connection TEXT NOT NULL,
    user_id BIGINT NOT NULL,
    name TEXT NOT NULL,
    color TEXT NOT NULL,
    avatar TEXT,
    can_edit BOOLEAN NOT NULL,
    focus JSONB,
    rev BIGINT NOT NULL DEFAULT nextval('editing_presence_rev'),
    joined_at BIGINT NOT NULL,
    seen_at BIGINT NOT NULL,
    PRIMARY KEY (file_id, connection)
);

CREATE INDEX editing_presence_seen ON editing_presence (seen_at);
