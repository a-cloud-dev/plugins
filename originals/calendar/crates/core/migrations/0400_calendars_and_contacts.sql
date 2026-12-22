CREATE TABLE dav_collections (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    owner_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('calendar', 'addressbook')),
    uri TEXT COLLATE "C" NOT NULL,
    display_name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    color TEXT NOT NULL DEFAULT '',
    timezone TEXT NOT NULL DEFAULT '',
    components TEXT[] NOT NULL DEFAULT '{}',
    sync_seq BIGINT NOT NULL DEFAULT 0,
    changes_floor BIGINT NOT NULL DEFAULT 0,
    is_default BOOLEAN NOT NULL DEFAULT FALSE,
    created_at BIGINT NOT NULL,
    UNIQUE (owner_id, kind, uri)
);
CREATE UNIQUE INDEX dav_collections_default ON dav_collections (owner_id, kind) WHERE is_default;

CREATE TABLE dav_objects (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    collection_id BIGINT NOT NULL REFERENCES dav_collections ON DELETE CASCADE,
    uri TEXT COLLATE "C" NOT NULL,
    uid TEXT NOT NULL,
    etag TEXT NOT NULL,
    data TEXT NOT NULL,
    size INTEGER NOT NULL,
    component TEXT NOT NULL,
    first_start BIGINT,
    last_end BIGINT,
    is_recurring BOOLEAN NOT NULL DEFAULT FALSE,
    search_text TEXT NOT NULL DEFAULT '',
    created_at BIGINT NOT NULL,
    modified_at BIGINT NOT NULL,
    UNIQUE (collection_id, uri),
    UNIQUE (collection_id, uid)
);
CREATE INDEX dav_objects_range ON dav_objects (collection_id, first_start, last_end);
CREATE INDEX dav_objects_search ON dav_objects USING gin (search_text gin_trgm_ops);

CREATE TABLE dav_changes (
    collection_id BIGINT NOT NULL REFERENCES dav_collections ON DELETE CASCADE,
    seq BIGINT NOT NULL,
    uri TEXT COLLATE "C" NOT NULL,
    is_deleted BOOLEAN NOT NULL,
    changed_at BIGINT NOT NULL,
    PRIMARY KEY (collection_id, seq)
);
CREATE INDEX dav_changes_uri ON dav_changes (collection_id, uri, seq DESC);
