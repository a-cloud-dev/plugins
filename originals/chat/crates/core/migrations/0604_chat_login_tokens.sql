CREATE TABLE chat_login_tokens (
    token_hash BYTEA PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    expires_at BIGINT NOT NULL
);

CREATE INDEX chat_login_tokens_expiry ON chat_login_tokens (expires_at);
