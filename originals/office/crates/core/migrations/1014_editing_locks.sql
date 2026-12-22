CREATE TABLE editing_locks (
    file_id BIGINT PRIMARY KEY REFERENCES editing_docs(file_id) ON DELETE CASCADE,
    connection TEXT NOT NULL,
    user_id BIGINT NOT NULL,
    expires_at BIGINT NOT NULL
);
