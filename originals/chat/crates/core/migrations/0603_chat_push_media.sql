CREATE TABLE chat_pushers (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    app_id TEXT NOT NULL,
    pushkey TEXT NOT NULL,
    kind TEXT NOT NULL,
    app_display_name TEXT NOT NULL,
    device_display_name TEXT NOT NULL,
    profile_tag TEXT,
    lang TEXT NOT NULL,
    data JSONB NOT NULL,
    device_id TEXT,
    created_at BIGINT NOT NULL,
    PRIMARY KEY (user_id, app_id, pushkey),
    FOREIGN KEY (user_id, device_id) REFERENCES chat_devices ON DELETE CASCADE
);

CREATE TABLE chat_push_rules (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('override', 'content', 'room', 'sender', 'underride')),
    rule_id TEXT NOT NULL,
    sort_order BIGINT NOT NULL,
    is_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    is_default BOOLEAN NOT NULL DEFAULT FALSE,
    conditions JSONB NOT NULL DEFAULT '[]',
    actions JSONB NOT NULL DEFAULT '[]',
    pattern TEXT,
    PRIMARY KEY (user_id, kind, rule_id)
);
CREATE INDEX chat_push_rules_order ON chat_push_rules (user_id, kind, sort_order);

CREATE TABLE chat_media (
    media_id TEXT PRIMARY KEY,
    blob TEXT NOT NULL,
    owner_id BIGINT REFERENCES users ON DELETE CASCADE,
    content_type TEXT NOT NULL,
    filename TEXT,
    size BIGINT NOT NULL CHECK (size >= 0),
    created_at BIGINT NOT NULL
);
CREATE INDEX chat_media_blob ON chat_media (blob);
CREATE INDEX chat_media_owner ON chat_media (owner_id);

CREATE FUNCTION chat_media_keeps_blob() RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    IF EXISTS (SELECT 1 FROM chat_media WHERE blob = new.blob) THEN
        RETURN NULL;
    END IF;
    RETURN new;
END
$$;
CREATE TRIGGER chat_media_keeps_blob BEFORE INSERT ON dead_blobs
    FOR EACH ROW EXECUTE FUNCTION chat_media_keeps_blob();

CREATE FUNCTION chat_media_claims_blob() RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    DELETE FROM dead_blobs WHERE blob = new.blob;
    RETURN NULL;
END
$$;
CREATE TRIGGER chat_media_claims_blob AFTER INSERT ON chat_media
    FOR EACH ROW EXECUTE FUNCTION chat_media_claims_blob();

CREATE FUNCTION chat_media_releases_blob() RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    INSERT INTO dead_blobs (blob, dead_since) VALUES (old.blob, extract(epoch FROM now())::bigint)
    ON CONFLICT (blob) DO NOTHING;
    RETURN NULL;
END
$$;
CREATE TRIGGER chat_media_releases_blob AFTER DELETE ON chat_media
    FOR EACH ROW EXECUTE FUNCTION chat_media_releases_blob();

CREATE FUNCTION chat_user_disabled() RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    DELETE FROM chat_devices WHERE user_id = new.id;
    DELETE FROM chat_pushers WHERE user_id = new.id;
    RETURN NULL;
END
$$;
CREATE TRIGGER chat_user_disabled AFTER UPDATE OF is_disabled ON users
    FOR EACH ROW WHEN (new.is_disabled AND NOT old.is_disabled)
    EXECUTE FUNCTION chat_user_disabled();
