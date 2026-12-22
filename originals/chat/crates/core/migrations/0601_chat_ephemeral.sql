CREATE TABLE chat_receipts (
    room_id TEXT NOT NULL REFERENCES chat_rooms ON DELETE CASCADE,
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    receipt_type TEXT NOT NULL,
    thread_id TEXT NOT NULL DEFAULT '',
    event_id TEXT NOT NULL,
    event_pos BIGINT NOT NULL,
    ts BIGINT NOT NULL,
    stream_pos BIGINT NOT NULL,
    PRIMARY KEY (room_id, user_id, receipt_type, thread_id)
);
CREATE INDEX chat_receipts_stream ON chat_receipts (room_id, stream_pos);

CREATE TABLE chat_account_data (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    room_id TEXT NOT NULL DEFAULT '',
    data_type TEXT NOT NULL,
    content JSONB NOT NULL,
    stream_pos BIGINT NOT NULL,
    PRIMARY KEY (user_id, room_id, data_type)
);
CREATE INDEX chat_account_data_stream ON chat_account_data (user_id, stream_pos);

CREATE TABLE chat_notifications (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    room_id TEXT NOT NULL REFERENCES chat_rooms ON DELETE CASCADE,
    stream_pos BIGINT NOT NULL,
    event_id TEXT NOT NULL,
    thread_id TEXT NOT NULL DEFAULT '',
    highlight BOOLEAN NOT NULL DEFAULT FALSE,
    created_at BIGINT NOT NULL,
    PRIMARY KEY (user_id, room_id, stream_pos)
);
CREATE INDEX chat_notifications_user ON chat_notifications (user_id, stream_pos DESC);
