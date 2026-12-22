CREATE TABLE chat_blocks (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    blocked_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    created_at BIGINT NOT NULL,
    PRIMARY KEY (user_id, blocked_id),
    CHECK (user_id <> blocked_id)
);

CREATE INDEX chat_blocks_blocked ON chat_blocks (blocked_id);
