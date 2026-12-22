CREATE TABLE calendar_reminders_sent (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    uid TEXT NOT NULL,
    starts_at BIGINT NOT NULL,
    minutes INTEGER NOT NULL,
    PRIMARY KEY (user_id, uid, starts_at, minutes)
);
CREATE INDEX calendar_reminders_sent_age ON calendar_reminders_sent (starts_at);
