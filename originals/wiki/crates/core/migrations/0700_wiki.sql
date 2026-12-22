CREATE TABLE wiki_spaces (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    key TEXT NOT NULL UNIQUE CHECK (key ~ '^[A-Z0-9~][A-Z0-9_-]{0,31}$'),
    name TEXT NOT NULL CHECK (char_length(name) BETWEEN 1 AND 120),
    description TEXT NOT NULL DEFAULT '' CHECK (char_length(description) <= 2000),
    emoji TEXT NOT NULL DEFAULT '',
    color TEXT NOT NULL DEFAULT '#1a73e8',
    kind TEXT NOT NULL DEFAULT 'team' CHECK (kind IN ('team', 'personal')),
    owner_id BIGINT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    default_role SMALLINT CHECK (default_role BETWEEN 1 AND 3),
    home_page_id BIGINT,
    state TEXT NOT NULL DEFAULT 'current' CHECK (state IN ('current', 'archived')),
    created_at BIGINT NOT NULL,
    archived_at BIGINT
);
CREATE UNIQUE INDEX wiki_spaces_personal ON wiki_spaces (owner_id) WHERE kind = 'personal';

CREATE TABLE wiki_space_grants (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    space_id BIGINT NOT NULL REFERENCES wiki_spaces (id) ON DELETE CASCADE,
    user_id BIGINT REFERENCES users (id) ON DELETE CASCADE,
    group_id BIGINT REFERENCES groups (id) ON DELETE CASCADE,
    role SMALLINT NOT NULL CHECK (role BETWEEN 1 AND 4),
    CHECK ((user_id IS NULL) <> (group_id IS NULL))
);
CREATE UNIQUE INDEX wiki_grants_user ON wiki_space_grants (space_id, user_id) WHERE user_id IS NOT NULL;
CREATE UNIQUE INDEX wiki_grants_group ON wiki_space_grants (space_id, group_id) WHERE group_id IS NOT NULL;
CREATE INDEX wiki_grants_user_lookup ON wiki_space_grants (user_id) WHERE user_id IS NOT NULL;

CREATE TABLE wiki_pages (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    space_id BIGINT NOT NULL REFERENCES wiki_spaces (id) ON DELETE CASCADE,
    parent_id BIGINT REFERENCES wiki_pages (id) ON DELETE CASCADE,
    position BIGINT NOT NULL DEFAULT 0,
    title TEXT NOT NULL DEFAULT '' CHECK (char_length(title) <= 250),
    emoji TEXT NOT NULL DEFAULT '',
    cover TEXT NOT NULL DEFAULT '',
    owner_id BIGINT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    state TEXT NOT NULL DEFAULT 'current' CHECK (state IN ('current', 'archived', 'trashed')),
    state_at BIGINT,
    published_version BIGINT,
    search_text TEXT NOT NULL DEFAULT '',
    tsv TSVECTOR GENERATED ALWAYS AS (to_tsvector('simple', title || ' ' || search_text)) STORED,
    created_at BIGINT NOT NULL,
    updated_at BIGINT NOT NULL,
    last_editor_id BIGINT REFERENCES users (id) ON DELETE SET NULL,
    last_edited_at BIGINT
);
CREATE INDEX wiki_pages_tree ON wiki_pages (space_id, parent_id, position);
CREATE INDEX wiki_pages_tsv ON wiki_pages USING GIN (tsv);
CREATE INDEX wiki_pages_edited ON wiki_pages (last_edited_at DESC);
ALTER TABLE wiki_spaces ADD FOREIGN KEY (home_page_id) REFERENCES wiki_pages (id) ON DELETE SET NULL;

CREATE TABLE wiki_versions (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    page_id BIGINT NOT NULL REFERENCES wiki_pages (id) ON DELETE CASCADE,
    number INT NOT NULL,
    title TEXT NOT NULL,
    doc JSONB NOT NULL,
    author_id BIGINT REFERENCES users (id) ON DELETE SET NULL,
    created_at BIGINT NOT NULL,
    summary TEXT NOT NULL DEFAULT '',
    UNIQUE (page_id, number)
);
ALTER TABLE wiki_pages ADD FOREIGN KEY (published_version) REFERENCES wiki_versions (id) ON DELETE SET NULL;

CREATE TABLE wiki_drafts (
    page_id BIGINT NOT NULL REFERENCES wiki_pages (id) ON DELETE CASCADE,
    user_id BIGINT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    doc JSONB NOT NULL,
    base_number INT NOT NULL DEFAULT 0,
    updated_at BIGINT NOT NULL,
    PRIMARY KEY (page_id, user_id)
);

CREATE TABLE wiki_restrictions (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    page_id BIGINT NOT NULL REFERENCES wiki_pages (id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('view', 'edit')),
    user_id BIGINT REFERENCES users (id) ON DELETE CASCADE,
    group_id BIGINT REFERENCES groups (id) ON DELETE CASCADE,
    CHECK ((user_id IS NULL) <> (group_id IS NULL))
);
CREATE UNIQUE INDEX wiki_restrictions_user ON wiki_restrictions (page_id, kind, user_id) WHERE user_id IS NOT NULL;
CREATE UNIQUE INDEX wiki_restrictions_group ON wiki_restrictions (page_id, kind, group_id) WHERE group_id IS NOT NULL;

CREATE TABLE wiki_comments (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    page_id BIGINT NOT NULL REFERENCES wiki_pages (id) ON DELETE CASCADE,
    parent_id BIGINT REFERENCES wiki_comments (id) ON DELETE CASCADE,
    author_id BIGINT REFERENCES users (id) ON DELETE SET NULL,
    body TEXT NOT NULL CHECK (char_length(body) BETWEEN 1 AND 10000),
    anchor JSONB,
    resolved_at BIGINT,
    resolved_by BIGINT REFERENCES users (id) ON DELETE SET NULL,
    created_at BIGINT NOT NULL,
    edited_at BIGINT
);
CREATE INDEX wiki_comments_page ON wiki_comments (page_id, id);

CREATE TABLE wiki_labels (
    page_id BIGINT NOT NULL REFERENCES wiki_pages (id) ON DELETE CASCADE,
    label TEXT NOT NULL CHECK (label ~ '^[^\s,]{1,40}$'),
    PRIMARY KEY (page_id, label)
);
CREATE INDEX wiki_labels_label ON wiki_labels (label);

CREATE TABLE wiki_watchers (
    page_id BIGINT NOT NULL REFERENCES wiki_pages (id) ON DELETE CASCADE,
    user_id BIGINT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    PRIMARY KEY (page_id, user_id)
);

CREATE TABLE wiki_reactions (
    page_id BIGINT NOT NULL REFERENCES wiki_pages (id) ON DELETE CASCADE,
    user_id BIGINT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    emoji TEXT NOT NULL CHECK (char_length(emoji) BETWEEN 1 AND 16),
    PRIMARY KEY (page_id, user_id, emoji)
);

CREATE TABLE wiki_stars (
    user_id BIGINT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    space_id BIGINT REFERENCES wiki_spaces (id) ON DELETE CASCADE,
    page_id BIGINT REFERENCES wiki_pages (id) ON DELETE CASCADE,
    created_at BIGINT NOT NULL,
    CHECK ((space_id IS NULL) <> (page_id IS NULL))
);
CREATE UNIQUE INDEX wiki_stars_space ON wiki_stars (user_id, space_id) WHERE space_id IS NOT NULL;
CREATE UNIQUE INDEX wiki_stars_page ON wiki_stars (user_id, page_id) WHERE page_id IS NOT NULL;

CREATE TABLE wiki_visits (
    page_id BIGINT NOT NULL REFERENCES wiki_pages (id) ON DELETE CASCADE,
    user_id BIGINT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    visited_at BIGINT NOT NULL,
    visits INT NOT NULL DEFAULT 1,
    PRIMARY KEY (page_id, user_id)
);
CREATE INDEX wiki_visits_recent ON wiki_visits (user_id, visited_at DESC);

CREATE TABLE wiki_links (
    source_id BIGINT NOT NULL REFERENCES wiki_pages (id) ON DELETE CASCADE,
    target_id BIGINT NOT NULL REFERENCES wiki_pages (id) ON DELETE CASCADE,
    PRIMARY KEY (source_id, target_id)
);
CREATE INDEX wiki_links_target ON wiki_links (target_id);

CREATE TABLE wiki_templates (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    space_id BIGINT NOT NULL REFERENCES wiki_spaces (id) ON DELETE CASCADE,
    owner_id BIGINT REFERENCES users (id) ON DELETE SET NULL,
    title TEXT NOT NULL,
    emoji TEXT NOT NULL DEFAULT '',
    description TEXT NOT NULL DEFAULT '',
    doc JSONB NOT NULL,
    created_at BIGINT NOT NULL
);

CREATE FUNCTION wiki_space_role(sp BIGINT, usr BIGINT) RETURNS INT
LANGUAGE sql STABLE AS $$
    SELECT coalesce(max(rank), 0)::int FROM (
        SELECT g.role AS rank FROM wiki_space_grants g WHERE g.space_id = sp AND g.user_id = usr
        UNION ALL
        SELECT g.role FROM wiki_space_grants g JOIN group_members m ON m.group_id = g.group_id
            WHERE g.space_id = sp AND m.user_id = usr
        UNION ALL
        SELECT s.default_role FROM wiki_spaces s WHERE s.id = sp AND s.default_role IS NOT NULL
        UNION ALL
        SELECT 4 FROM wiki_spaces s WHERE s.id = sp AND s.owner_id = usr
    ) roles
$$;

CREATE FUNCTION wiki_page_role(pg BIGINT, usr BIGINT) RETURNS INT
LANGUAGE sql STABLE AS $$
    WITH RECURSIVE chain AS (
        SELECT id, parent_id, owner_id FROM wiki_pages WHERE id = pg
        UNION ALL
        SELECT p.id, p.parent_id, p.owner_id FROM wiki_pages p JOIN chain c ON p.id = c.parent_id
    ),
    base AS (
        SELECT wiki_space_role(space_id, usr) AS role, owner_id, published_version
        FROM wiki_pages WHERE id = pg
    ),
    blocked AS (
        SELECT
            bool_or(c.owner_id <> usr
                AND EXISTS (SELECT 1 FROM wiki_restrictions r WHERE r.page_id = c.id AND r.kind = 'view')
                AND NOT EXISTS (
                    SELECT 1 FROM wiki_restrictions r WHERE r.page_id = c.id
                    AND (r.user_id = usr OR r.group_id IN (SELECT group_id FROM group_members WHERE user_id = usr)))
            ) AS no_view,
            bool_or(c.owner_id <> usr
                AND EXISTS (SELECT 1 FROM wiki_restrictions r WHERE r.page_id = c.id AND r.kind = 'edit')
                AND NOT EXISTS (
                    SELECT 1 FROM wiki_restrictions r WHERE r.page_id = c.id AND r.kind = 'edit'
                    AND (r.user_id = usr OR r.group_id IN (SELECT group_id FROM group_members WHERE user_id = usr)))
            ) AS no_edit
        FROM chain c
    )
    SELECT CASE
        WHEN b.role = 0 THEN 0
        WHEN b.published_version IS NULL AND b.owner_id <> usr THEN 0
        WHEN b.role >= 4 THEN b.role
        WHEN coalesce(k.no_view, false) THEN 0
        WHEN coalesce(k.no_edit, false) THEN least(b.role, 2)
        ELSE b.role
    END::int
    FROM base b, blocked k
$$;
