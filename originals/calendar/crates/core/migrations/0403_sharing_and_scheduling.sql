ALTER TABLE dav_objects ADD COLUMN class TEXT NOT NULL DEFAULT 'PUBLIC';

UPDATE dav_objects SET class = 'PRIVATE'
WHERE data ~* E'(^|\\n)CLASS:PRIVATE\\r?(\\n|$)';

UPDATE dav_objects SET class = 'CONFIDENTIAL'
WHERE data ~* E'(^|\\n)CLASS:CONFIDENTIAL\\r?(\\n|$)';

CREATE TABLE dav_shares (
    id BIGSERIAL PRIMARY KEY,
    collection_id BIGINT NOT NULL REFERENCES dav_collections (id) ON DELETE CASCADE,
    user_id BIGINT REFERENCES users (id) ON DELETE CASCADE,
    group_id BIGINT REFERENCES groups (id) ON DELETE CASCADE,
    role TEXT NOT NULL CHECK (role IN ('busy', 'view', 'edit', 'manage')),
    created_at BIGINT NOT NULL,
    CHECK ((user_id IS NULL) <> (group_id IS NULL))
);

CREATE UNIQUE INDEX dav_shares_user ON dav_shares (collection_id, user_id) WHERE user_id IS NOT NULL;
CREATE UNIQUE INDEX dav_shares_group ON dav_shares (collection_id, group_id) WHERE group_id IS NOT NULL;
CREATE INDEX dav_shares_grantee_user ON dav_shares (user_id) WHERE user_id IS NOT NULL;
CREATE INDEX dav_shares_grantee_group ON dav_shares (group_id) WHERE group_id IS NOT NULL;

CREATE TABLE dav_inbox (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    uri TEXT COLLATE "C" NOT NULL,
    method TEXT NOT NULL,
    uid TEXT NOT NULL,
    data TEXT NOT NULL,
    created_at BIGINT NOT NULL,
    UNIQUE (user_id, uri)
);
CREATE INDEX dav_inbox_user ON dav_inbox (user_id, id DESC);
CREATE INDEX dav_objects_class ON dav_objects (collection_id, class) WHERE class <> 'PUBLIC';
