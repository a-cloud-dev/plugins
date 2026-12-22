CREATE TABLE wiki_attachments (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    page_id BIGINT NOT NULL REFERENCES wiki_pages (id) ON DELETE CASCADE,
    owner_id BIGINT REFERENCES users (id) ON DELETE SET NULL,
    name TEXT NOT NULL CHECK (char_length(name) BETWEEN 1 AND 200),
    mime TEXT NOT NULL CHECK (char_length(mime) <= 100),
    size BIGINT NOT NULL CHECK (size >= 0),
    blob TEXT NOT NULL CHECK (blob ~ '^[0-9a-f]{64}$'),
    created_at BIGINT NOT NULL
);
CREATE INDEX wiki_attachments_page ON wiki_attachments (page_id, id);
CREATE INDEX wiki_attachments_blob ON wiki_attachments (blob);

CREATE FUNCTION wiki_attachments_keep_blob() RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    IF EXISTS (SELECT 1 FROM wiki_attachments WHERE blob = new.blob) THEN
        RETURN NULL;
    END IF;
    RETURN new;
END
$$;
CREATE TRIGGER wiki_attachments_keep_blob BEFORE INSERT ON dead_blobs
    FOR EACH ROW EXECUTE FUNCTION wiki_attachments_keep_blob();

CREATE FUNCTION wiki_attachments_claim_blob() RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    DELETE FROM dead_blobs WHERE blob = new.blob;
    RETURN NULL;
END
$$;
CREATE TRIGGER wiki_attachments_claim_blob AFTER INSERT ON wiki_attachments
    FOR EACH ROW EXECUTE FUNCTION wiki_attachments_claim_blob();

CREATE TRIGGER wiki_attachments_release_blob AFTER DELETE ON wiki_attachments
    FOR EACH ROW EXECUTE FUNCTION mark_dead_blob();
