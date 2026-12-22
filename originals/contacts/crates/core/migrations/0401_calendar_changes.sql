CREATE TABLE calendar_changes (
    id BIGSERIAL PRIMARY KEY,
    token TEXT NOT NULL UNIQUE,
    user_id BIGINT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    created_at BIGINT NOT NULL
);

CREATE INDEX calendar_changes_user_idx ON calendar_changes (user_id, id DESC);
CREATE INDEX calendar_changes_age_idx ON calendar_changes (created_at);

CREATE TABLE calendar_change_items (
    change_id BIGINT NOT NULL REFERENCES calendar_changes (id) ON DELETE CASCADE,
    collection_id BIGINT NOT NULL REFERENCES dav_collections (id) ON DELETE CASCADE,
    uri TEXT COLLATE "C" NOT NULL,
    before_data TEXT,
    after_etag TEXT,
    PRIMARY KEY (change_id, collection_id, uri)
);
