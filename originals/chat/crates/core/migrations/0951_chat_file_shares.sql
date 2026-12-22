CREATE TABLE chat_file_shares (
    share_id BIGINT PRIMARY KEY REFERENCES shares ON DELETE CASCADE,
    room_id TEXT NOT NULL REFERENCES chat_rooms ON DELETE CASCADE,
    grantee_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    sharer_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE
);
CREATE INDEX chat_file_shares_member ON chat_file_shares (room_id, grantee_id);
