CREATE TABLE dashboard_gadgets (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    title TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('list', 'count')),
    query TEXT NOT NULL DEFAULT '',
    group_by TEXT CHECK (group_by IN ('status', 'priority', 'assignee', 'type')),
    position INTEGER NOT NULL,
    created_at BIGINT NOT NULL
);
CREATE INDEX dashboard_gadgets_user ON dashboard_gadgets (user_id, position);
