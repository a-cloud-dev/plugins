CREATE TABLE mail_rules (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    position BIGINT NOT NULL,
    field TEXT NOT NULL CHECK (field IN ('from', 'to', 'subject')),
    contains TEXT NOT NULL CHECK (length(contains) BETWEEN 1 AND 200),
    action TEXT NOT NULL CHECK (action IN ('move', 'read', 'star')),
    target_id BIGINT REFERENCES mail_mailboxes ON DELETE CASCADE,
    is_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    CHECK ((action = 'move') = (target_id IS NOT NULL))
);
CREATE INDEX mail_rules_user ON mail_rules (user_id, position);

CREATE TABLE mail_vacation (
    user_id BIGINT PRIMARY KEY REFERENCES users ON DELETE CASCADE,
    is_enabled BOOLEAN NOT NULL DEFAULT FALSE,
    subject TEXT NOT NULL DEFAULT '' CHECK (length(subject) <= 200),
    body TEXT NOT NULL DEFAULT '' CHECK (length(body) <= 4000),
    starts_at BIGINT,
    ends_at BIGINT
);

CREATE TABLE mail_vacation_sent (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    sender TEXT NOT NULL CHECK (length(sender) <= 320),
    sent_at BIGINT NOT NULL,
    PRIMARY KEY (user_id, sender)
);
