CREATE TABLE saved_filters (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    owner_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    name TEXT NOT NULL,
    query TEXT NOT NULL,
    created_at BIGINT NOT NULL
);
CREATE INDEX saved_filters_owner ON saved_filters (owner_id);

CREATE TABLE saved_filter_shares (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    filter_id BIGINT NOT NULL REFERENCES saved_filters ON DELETE CASCADE,
    user_id BIGINT REFERENCES users ON DELETE CASCADE,
    group_id BIGINT REFERENCES groups ON DELETE CASCADE,
    CHECK ((user_id IS NULL) <> (group_id IS NULL))
);
CREATE UNIQUE INDEX saved_filter_shares_user ON saved_filter_shares (filter_id, user_id) WHERE user_id IS NOT NULL;
CREATE UNIQUE INDEX saved_filter_shares_group ON saved_filter_shares (filter_id, group_id) WHERE group_id IS NOT NULL;

CREATE TABLE issue_notifications (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    issue_id BIGINT NOT NULL REFERENCES issues ON DELETE CASCADE,
    actor_id BIGINT REFERENCES users ON DELETE SET NULL,
    kind TEXT NOT NULL CHECK (kind IN ('assigned', 'mentioned', 'commented', 'changed')),
    created_at BIGINT NOT NULL,
    read_at BIGINT
);
CREATE INDEX issue_notifications_user ON issue_notifications (user_id, id DESC);

CREATE TABLE issue_views (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    issue_id BIGINT NOT NULL REFERENCES issues ON DELETE CASCADE,
    viewed_at BIGINT NOT NULL,
    PRIMARY KEY (user_id, issue_id)
);
CREATE INDEX issue_views_recent ON issue_views (user_id, viewed_at DESC);
