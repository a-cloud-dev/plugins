CREATE TABLE wiki_space_watchers (
    space_id BIGINT NOT NULL REFERENCES wiki_spaces (id) ON DELETE CASCADE,
    user_id BIGINT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    PRIMARY KEY (space_id, user_id)
);
CREATE INDEX wiki_space_watchers_user ON wiki_space_watchers (user_id);
