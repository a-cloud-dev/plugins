CREATE TABLE issue_worklogs (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    issue_id BIGINT NOT NULL REFERENCES issues ON DELETE CASCADE,
    user_id BIGINT REFERENCES users ON DELETE SET NULL,
    minutes INTEGER NOT NULL CHECK (minutes > 0),
    worked_on TEXT NOT NULL,
    note TEXT NOT NULL DEFAULT '',
    created_at BIGINT NOT NULL
);
CREATE INDEX issue_worklogs_issue ON issue_worklogs (issue_id, worked_on);
