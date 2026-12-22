CREATE TABLE sprints (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    project_id BIGINT NOT NULL REFERENCES projects ON DELETE CASCADE,
    name TEXT NOT NULL,
    goal TEXT NOT NULL DEFAULT '',
    state TEXT NOT NULL DEFAULT 'planned' CHECK (state IN ('planned', 'active', 'closed')),
    starts_at BIGINT,
    ends_at BIGINT,
    completed_at BIGINT,
    committed_points DOUBLE PRECISION,
    completed_points DOUBLE PRECISION,
    created_at BIGINT NOT NULL
);
CREATE UNIQUE INDEX sprints_one_active ON sprints (project_id) WHERE state = 'active';
CREATE INDEX sprints_project ON sprints (project_id, id);

CREATE TABLE issues (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    project_id BIGINT NOT NULL REFERENCES projects ON DELETE CASCADE,
    number BIGINT NOT NULL,
    type_id BIGINT NOT NULL REFERENCES issue_types,
    summary TEXT NOT NULL CHECK (char_length(summary) BETWEEN 1 AND 255),
    description JSONB,
    description_text TEXT NOT NULL DEFAULT '',
    status_id BIGINT NOT NULL REFERENCES statuses,
    resolution TEXT,
    priority INTEGER NOT NULL DEFAULT 3 CHECK (priority BETWEEN 1 AND 5),
    assignee_id BIGINT REFERENCES users ON DELETE SET NULL,
    reporter_id BIGINT REFERENCES users ON DELETE SET NULL,
    start_date TEXT,
    due_date TEXT,
    points DOUBLE PRECISION CHECK (points >= 0),
    original_estimate INTEGER CHECK (original_estimate >= 0),
    remaining_estimate INTEGER CHECK (remaining_estimate >= 0),
    parent_id BIGINT REFERENCES issues ON DELETE SET NULL,
    sprint_id BIGINT REFERENCES sprints ON DELETE SET NULL,
    rank TEXT COLLATE "C" NOT NULL,
    labels TEXT[] NOT NULL DEFAULT '{}',
    created_at BIGINT NOT NULL,
    updated_at BIGINT NOT NULL,
    resolved_at BIGINT,
    UNIQUE (project_id, number)
);
CREATE INDEX issues_rank ON issues (project_id, rank, id);
CREATE INDEX issues_assignee ON issues (assignee_id) WHERE resolved_at IS NULL;
CREATE INDEX issues_sprint ON issues (sprint_id);
CREATE INDEX issues_parent ON issues (parent_id);
CREATE INDEX issues_status ON issues (status_id);
CREATE INDEX issues_updated ON issues (project_id, updated_at DESC);
CREATE INDEX issues_summary ON issues USING gin (summary gin_trgm_ops);
CREATE INDEX issues_labels ON issues USING gin (labels);

CREATE TABLE issue_components (
    issue_id BIGINT NOT NULL REFERENCES issues ON DELETE CASCADE,
    component_id BIGINT NOT NULL REFERENCES components ON DELETE CASCADE,
    PRIMARY KEY (issue_id, component_id)
);

CREATE TABLE issue_versions (
    issue_id BIGINT NOT NULL REFERENCES issues ON DELETE CASCADE,
    version_id BIGINT NOT NULL REFERENCES fix_versions ON DELETE CASCADE,
    PRIMARY KEY (issue_id, version_id)
);

CREATE TABLE issue_values (
    issue_id BIGINT NOT NULL REFERENCES issues ON DELETE CASCADE,
    field_id BIGINT NOT NULL REFERENCES custom_fields ON DELETE CASCADE,
    value JSONB NOT NULL,
    PRIMARY KEY (issue_id, field_id)
);

CREATE TABLE issue_links (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    from_id BIGINT NOT NULL REFERENCES issues ON DELETE CASCADE,
    to_id BIGINT NOT NULL REFERENCES issues ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('blocks', 'relates', 'duplicates', 'clones')),
    CHECK (from_id <> to_id),
    UNIQUE (from_id, to_id, kind)
);
CREATE INDEX issue_links_to ON issue_links (to_id);

CREATE TABLE issue_watchers (
    issue_id BIGINT NOT NULL REFERENCES issues ON DELETE CASCADE,
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    PRIMARY KEY (issue_id, user_id)
);
CREATE INDEX issue_watchers_user ON issue_watchers (user_id);

CREATE TABLE issue_attachments (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    issue_id BIGINT NOT NULL REFERENCES issues ON DELETE CASCADE,
    node_id BIGINT NOT NULL REFERENCES nodes ON DELETE CASCADE,
    added_by BIGINT REFERENCES users ON DELETE SET NULL,
    created_at BIGINT NOT NULL,
    UNIQUE (issue_id, node_id)
);

CREATE TABLE issue_comments (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    issue_id BIGINT NOT NULL REFERENCES issues ON DELETE CASCADE,
    author_id BIGINT REFERENCES users ON DELETE SET NULL,
    body JSONB NOT NULL,
    body_text TEXT NOT NULL,
    created_at BIGINT NOT NULL,
    edited_at BIGINT
);
CREATE INDEX issue_comments_issue ON issue_comments (issue_id, id);

CREATE TABLE issue_activity (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    issue_id BIGINT NOT NULL REFERENCES issues ON DELETE CASCADE,
    actor_id BIGINT REFERENCES users ON DELETE SET NULL,
    at BIGINT NOT NULL,
    field TEXT NOT NULL,
    old_value TEXT,
    new_value TEXT
);
CREATE INDEX issue_activity_issue ON issue_activity (issue_id, id);

CREATE TABLE issue_status_log (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    issue_id BIGINT NOT NULL REFERENCES issues ON DELETE CASCADE,
    status_id BIGINT NOT NULL REFERENCES statuses ON DELETE CASCADE,
    category TEXT NOT NULL,
    at BIGINT NOT NULL
);
CREATE INDEX issue_status_log_issue ON issue_status_log (issue_id, at);
