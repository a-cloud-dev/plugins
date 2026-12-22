CREATE TABLE project_rules (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    project_id BIGINT NOT NULL REFERENCES projects ON DELETE CASCADE,
    name TEXT NOT NULL,
    event TEXT NOT NULL CHECK (event IN ('created', 'moved')),
    to_status_id BIGINT REFERENCES statuses ON DELETE CASCADE,
    action TEXT NOT NULL CHECK (action IN ('assign', 'priority', 'label', 'comment')),
    argument TEXT NOT NULL,
    created_by BIGINT REFERENCES users ON DELETE SET NULL,
    created_at BIGINT NOT NULL
);
CREATE INDEX project_rules_project ON project_rules (project_id, event);
