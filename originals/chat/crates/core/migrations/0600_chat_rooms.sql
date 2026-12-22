CREATE TABLE chat_streams (
    name TEXT PRIMARY KEY,
    pos BIGINT NOT NULL
);

CREATE TABLE chat_server (
    id SMALLINT PRIMARY KEY CHECK (id = 1),
    server_name TEXT NOT NULL,
    is_custom BOOLEAN NOT NULL DEFAULT FALSE,
    locked_at BIGINT
);

CREATE FUNCTION chat_server_write_once() RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    IF old.locked_at IS NOT NULL THEN
        IF TG_OP = 'DELETE' OR new.server_name <> old.server_name OR new.locked_at IS DISTINCT FROM old.locked_at THEN
            RAISE EXCEPTION 'the chat server name is locked' USING ERRCODE = '55006';
        END IF;
    END IF;
    IF TG_OP = 'DELETE' THEN
        RETURN old;
    END IF;
    RETURN new;
END
$$;
CREATE TRIGGER chat_server_write_once BEFORE UPDATE OR DELETE ON chat_server
    FOR EACH ROW EXECUTE FUNCTION chat_server_write_once();

CREATE TABLE chat_signing_key (
    id SMALLINT PRIMARY KEY CHECK (id = 1),
    key_id TEXT NOT NULL,
    seed BYTEA NOT NULL CHECK (octet_length(seed) = 32),
    created_at BIGINT NOT NULL
);

CREATE TABLE chat_rooms (
    room_id TEXT PRIMARY KEY,
    room_version TEXT NOT NULL,
    creator_id BIGINT REFERENCES users ON DELETE SET NULL,
    kind TEXT NOT NULL CHECK (kind IN ('dm', 'group', 'space', 'team_folder')),
    group_id BIGINT REFERENCES groups ON DELETE SET NULL,
    team_folder_id BIGINT REFERENCES team_folders ON DELETE SET NULL,
    encryption_policy TEXT NOT NULL DEFAULT 'allowed' CHECK (encryption_policy IN ('required', 'allowed', 'forbidden')),
    head_event_id TEXT,
    head_depth BIGINT NOT NULL DEFAULT 0,
    last_stream_pos BIGINT NOT NULL DEFAULT 0,
    created_at BIGINT NOT NULL,
    CHECK (group_id IS NULL OR kind IN ('group', 'space')),
    CHECK (team_folder_id IS NULL OR kind = 'team_folder')
);
CREATE UNIQUE INDEX chat_rooms_group ON chat_rooms (group_id) WHERE group_id IS NOT NULL;
CREATE UNIQUE INDEX chat_rooms_team_folder ON chat_rooms (team_folder_id) WHERE team_folder_id IS NOT NULL;

CREATE TABLE chat_events (
    stream_pos BIGINT PRIMARY KEY,
    event_id TEXT NOT NULL UNIQUE,
    room_id TEXT NOT NULL REFERENCES chat_rooms ON DELETE CASCADE,
    depth BIGINT NOT NULL,
    event_type TEXT NOT NULL,
    state_key TEXT,
    sender TEXT NOT NULL,
    origin_server_ts BIGINT NOT NULL,
    content JSONB NOT NULL,
    canonical TEXT NOT NULL CHECK (octet_length(canonical) <= 65536),
    prev_event TEXT,
    auth_events TEXT[] NOT NULL DEFAULT '{}',
    redacts TEXT,
    redacted_by TEXT,
    txn_user_id BIGINT,
    txn_device_id TEXT,
    txn_id TEXT,
    UNIQUE (room_id, depth)
);
CREATE INDEX chat_events_room_pos ON chat_events (room_id, stream_pos);
CREATE INDEX chat_events_state ON chat_events (room_id, event_type, state_key, stream_pos DESC) WHERE state_key IS NOT NULL;
CREATE UNIQUE INDEX chat_events_txn ON chat_events (txn_user_id, txn_device_id, room_id, txn_id) WHERE txn_id IS NOT NULL;

CREATE TABLE chat_current_state (
    room_id TEXT NOT NULL REFERENCES chat_rooms ON DELETE CASCADE,
    event_type TEXT NOT NULL,
    state_key TEXT NOT NULL,
    event_id TEXT NOT NULL REFERENCES chat_events (event_id),
    PRIMARY KEY (room_id, event_type, state_key)
);

CREATE TABLE chat_memberships (
    room_id TEXT NOT NULL REFERENCES chat_rooms ON DELETE CASCADE,
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    membership TEXT NOT NULL CHECK (membership IN ('join', 'invite', 'leave', 'ban', 'knock')),
    event_id TEXT NOT NULL REFERENCES chat_events (event_id),
    stream_pos BIGINT NOT NULL,
    PRIMARY KEY (room_id, user_id)
);
CREATE INDEX chat_memberships_user ON chat_memberships (user_id, membership);
CREATE INDEX chat_memberships_room ON chat_memberships (room_id, membership);

CREATE TABLE chat_visibility_spans (
    room_id TEXT NOT NULL REFERENCES chat_rooms ON DELETE CASCADE,
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    from_pos BIGINT NOT NULL,
    to_pos BIGINT,
    PRIMARY KEY (room_id, user_id, from_pos),
    CHECK (to_pos IS NULL OR to_pos >= from_pos)
);
CREATE UNIQUE INDEX chat_visibility_spans_open ON chat_visibility_spans (room_id, user_id) WHERE to_pos IS NULL;
CREATE INDEX chat_visibility_spans_user ON chat_visibility_spans (user_id, room_id, from_pos);
