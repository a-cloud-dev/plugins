CREATE TABLE chat_push_queue (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    app_id TEXT NOT NULL,
    pushkey TEXT NOT NULL,
    url TEXT NOT NULL,
    pushkey_ts BIGINT NOT NULL,
    pusher_data JSONB NOT NULL,
    room_id TEXT NOT NULL REFERENCES chat_rooms ON DELETE CASCADE,
    event_id TEXT NOT NULL,
    highlight BOOLEAN NOT NULL,
    attempts INTEGER NOT NULL DEFAULT 0,
    next_at BIGINT NOT NULL,
    created_at BIGINT NOT NULL
);
CREATE INDEX chat_push_queue_due ON chat_push_queue (next_at);
CREATE INDEX chat_push_queue_pusher ON chat_push_queue (user_id, app_id, pushkey);
