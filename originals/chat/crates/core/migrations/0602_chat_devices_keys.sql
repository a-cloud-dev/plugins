CREATE TABLE chat_devices (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    device_id TEXT NOT NULL,
    display_name TEXT NOT NULL DEFAULT '',
    token_hash BYTEA NOT NULL UNIQUE,
    created_at BIGINT NOT NULL,
    last_seen_at BIGINT NOT NULL,
    last_seen_ip TEXT NOT NULL DEFAULT '',
    PRIMARY KEY (user_id, device_id)
);

CREATE TABLE chat_device_keys (
    user_id BIGINT NOT NULL,
    device_id TEXT NOT NULL,
    keys JSONB NOT NULL,
    updated_at BIGINT NOT NULL,
    PRIMARY KEY (user_id, device_id),
    FOREIGN KEY (user_id, device_id) REFERENCES chat_devices ON DELETE CASCADE
);

CREATE TABLE chat_one_time_keys (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id BIGINT NOT NULL,
    device_id TEXT NOT NULL,
    algorithm TEXT NOT NULL,
    key_id TEXT NOT NULL,
    key JSONB NOT NULL,
    UNIQUE (user_id, device_id, algorithm, key_id),
    FOREIGN KEY (user_id, device_id) REFERENCES chat_devices ON DELETE CASCADE
);

CREATE TABLE chat_fallback_keys (
    user_id BIGINT NOT NULL,
    device_id TEXT NOT NULL,
    algorithm TEXT NOT NULL,
    key_id TEXT NOT NULL,
    key JSONB NOT NULL,
    is_used BOOLEAN NOT NULL DEFAULT FALSE,
    PRIMARY KEY (user_id, device_id, algorithm),
    FOREIGN KEY (user_id, device_id) REFERENCES chat_devices ON DELETE CASCADE
);

CREATE TABLE chat_to_device (
    stream_id BIGINT PRIMARY KEY,
    user_id BIGINT NOT NULL,
    device_id TEXT NOT NULL,
    sender TEXT NOT NULL,
    event_type TEXT NOT NULL,
    content JSONB NOT NULL,
    FOREIGN KEY (user_id, device_id) REFERENCES chat_devices ON DELETE CASCADE
);
CREATE INDEX chat_to_device_queue ON chat_to_device (user_id, device_id, stream_id);

CREATE TABLE chat_cross_signing_keys (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    key_type TEXT NOT NULL CHECK (key_type IN ('master', 'self_signing', 'user_signing')),
    key JSONB NOT NULL,
    updated_at BIGINT NOT NULL,
    PRIMARY KEY (user_id, key_type)
);

CREATE TABLE chat_key_signatures (
    target_user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    target_key_id TEXT NOT NULL,
    signer_user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    signer_key_id TEXT NOT NULL,
    signature TEXT NOT NULL,
    PRIMARY KEY (target_user_id, target_key_id, signer_user_id, signer_key_id)
);
CREATE INDEX chat_key_signatures_signer ON chat_key_signatures (signer_user_id);

CREATE TABLE chat_key_backup_versions (
    version BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    algorithm TEXT NOT NULL,
    auth_data JSONB NOT NULL,
    etag BIGINT NOT NULL DEFAULT 0,
    created_at BIGINT NOT NULL
);
CREATE INDEX chat_key_backup_versions_user ON chat_key_backup_versions (user_id, version DESC);

CREATE TABLE chat_key_backup_keys (
    version BIGINT NOT NULL REFERENCES chat_key_backup_versions ON DELETE CASCADE,
    room_id TEXT NOT NULL,
    session_id TEXT NOT NULL,
    first_message_index BIGINT NOT NULL,
    forwarded_count BIGINT NOT NULL,
    is_verified BOOLEAN NOT NULL,
    session_data JSONB NOT NULL,
    PRIMARY KEY (version, room_id, session_id)
);

CREATE TABLE chat_device_list_changes (
    stream_pos BIGINT PRIMARY KEY,
    user_id BIGINT NOT NULL
);
CREATE INDEX chat_device_list_changes_user ON chat_device_list_changes (user_id, stream_pos);

CREATE FUNCTION chat_note_device_list_change() RETURNS TRIGGER LANGUAGE plpgsql AS $$
DECLARE
    changed BIGINT;
    next_pos BIGINT;
BEGIN
    IF TG_OP = 'DELETE' THEN
        changed := old.user_id;
    ELSE
        changed := new.user_id;
    END IF;
    INSERT INTO chat_streams (name, pos) VALUES ('device_lists', 1)
    ON CONFLICT (name) DO UPDATE SET pos = chat_streams.pos + 1 RETURNING pos INTO next_pos;
    INSERT INTO chat_device_list_changes (stream_pos, user_id) VALUES (next_pos, changed);
    PERFORM pg_notify('chat', 'device_list:' || changed);
    RETURN NULL;
END
$$;
CREATE TRIGGER chat_devices_changed AFTER INSERT OR DELETE ON chat_devices
    FOR EACH ROW EXECUTE FUNCTION chat_note_device_list_change();
CREATE TRIGGER chat_device_keys_changed AFTER INSERT OR UPDATE OR DELETE ON chat_device_keys
    FOR EACH ROW EXECUTE FUNCTION chat_note_device_list_change();
CREATE TRIGGER chat_cross_signing_changed AFTER INSERT OR UPDATE OR DELETE ON chat_cross_signing_keys
    FOR EACH ROW EXECUTE FUNCTION chat_note_device_list_change();
