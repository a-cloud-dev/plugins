CREATE TABLE projects (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    key TEXT NOT NULL CHECK (key ~ '^[A-Z][A-Z0-9]{1,9}$'),
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    lead_id BIGINT REFERENCES users ON DELETE SET NULL,
    color TEXT NOT NULL DEFAULT '#1a73e8',
    kind TEXT NOT NULL CHECK (kind IN ('scrum', 'kanban')),
    issue_counter BIGINT NOT NULL DEFAULT 0,
    created_by BIGINT REFERENCES users ON DELETE SET NULL,
    created_at BIGINT NOT NULL,
    archived_at BIGINT
);
CREATE UNIQUE INDEX projects_key ON projects (key);
CREATE INDEX projects_name ON projects USING gin (name gin_trgm_ops);

CREATE TABLE project_members (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    project_id BIGINT NOT NULL REFERENCES projects ON DELETE CASCADE,
    user_id BIGINT REFERENCES users ON DELETE CASCADE,
    group_id BIGINT REFERENCES groups ON DELETE CASCADE,
    role TEXT NOT NULL CHECK (role IN ('admin', 'member', 'viewer')),
    CHECK ((user_id IS NULL) <> (group_id IS NULL))
);
CREATE UNIQUE INDEX project_members_user ON project_members (project_id, user_id) WHERE user_id IS NOT NULL;
CREATE UNIQUE INDEX project_members_group ON project_members (project_id, group_id) WHERE group_id IS NOT NULL;
CREATE INDEX project_members_by_user ON project_members (user_id);
CREATE INDEX project_members_by_group ON project_members (group_id);

CREATE TABLE project_stars (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    project_id BIGINT NOT NULL REFERENCES projects ON DELETE CASCADE,
    PRIMARY KEY (user_id, project_id)
);

CREATE FUNCTION project_role(uid BIGINT, pid BIGINT) RETURNS INTEGER
LANGUAGE sql STABLE PARALLEL SAFE AS $$
    SELECT COALESCE(max(CASE role WHEN 'admin' THEN 3 WHEN 'member' THEN 2 ELSE 1 END), 0)
    FROM project_members
    WHERE project_id = pid
      AND (user_id = uid OR group_id IN (SELECT group_id FROM group_members WHERE user_id = uid))
$$;

CREATE FUNCTION visible_projects(uid BIGINT) RETURNS SETOF BIGINT
LANGUAGE sql STABLE PARALLEL SAFE AS $$
    SELECT project_id FROM project_members WHERE user_id = uid
    UNION
    SELECT pm.project_id FROM project_members pm JOIN group_members gm ON gm.group_id = pm.group_id WHERE gm.user_id = uid
$$;

CREATE TABLE issue_types (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    project_id BIGINT NOT NULL REFERENCES projects ON DELETE CASCADE,
    name TEXT NOT NULL,
    icon TEXT NOT NULL,
    color TEXT NOT NULL,
    level INTEGER NOT NULL CHECK (level IN (0, 1, 2)),
    position INTEGER NOT NULL
);
CREATE UNIQUE INDEX issue_types_name ON issue_types (project_id, lower(name));

CREATE TABLE statuses (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    project_id BIGINT NOT NULL REFERENCES projects ON DELETE CASCADE,
    name TEXT NOT NULL,
    category TEXT NOT NULL CHECK (category IN ('todo', 'progress', 'done')),
    position INTEGER NOT NULL
);
CREATE UNIQUE INDEX statuses_name ON statuses (project_id, lower(name));

CREATE TABLE transitions (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    project_id BIGINT NOT NULL REFERENCES projects ON DELETE CASCADE,
    name TEXT NOT NULL,
    from_status_id BIGINT REFERENCES statuses ON DELETE CASCADE,
    to_status_id BIGINT NOT NULL REFERENCES statuses ON DELETE CASCADE
);
CREATE UNIQUE INDEX transitions_pair ON transitions (project_id, COALESCE(from_status_id, 0), to_status_id);

CREATE TABLE board_columns (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    project_id BIGINT NOT NULL REFERENCES projects ON DELETE CASCADE,
    name TEXT NOT NULL,
    position INTEGER NOT NULL,
    wip_limit INTEGER CHECK (wip_limit > 0)
);

CREATE TABLE board_column_statuses (
    status_id BIGINT PRIMARY KEY REFERENCES statuses ON DELETE CASCADE,
    column_id BIGINT NOT NULL REFERENCES board_columns ON DELETE CASCADE
);

CREATE TABLE components (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    project_id BIGINT NOT NULL REFERENCES projects ON DELETE CASCADE,
    name TEXT NOT NULL
);
CREATE UNIQUE INDEX components_name ON components (project_id, lower(name));

CREATE TABLE fix_versions (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    project_id BIGINT NOT NULL REFERENCES projects ON DELETE CASCADE,
    name TEXT NOT NULL,
    release_date TEXT,
    released BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE UNIQUE INDEX fix_versions_name ON fix_versions (project_id, lower(name));

CREATE TABLE custom_fields (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    project_id BIGINT NOT NULL REFERENCES projects ON DELETE CASCADE,
    name TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('text', 'number', 'date', 'select', 'multiselect', 'user')),
    options JSONB NOT NULL DEFAULT '[]'
);
CREATE UNIQUE INDEX custom_fields_name ON custom_fields (project_id, lower(name));
