CREATE TABLE mail_queue (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id BIGINT REFERENCES users ON DELETE CASCADE,
    blob TEXT NOT NULL CHECK (blob ~ '^[0-9a-f]{64}$'),
    size BIGINT NOT NULL CHECK (size >= 0),
    envelope_from TEXT NOT NULL CHECK (length(envelope_from) <= 320),
    created_at BIGINT NOT NULL,
    expires_at BIGINT NOT NULL,
    next_attempt_at BIGINT NOT NULL,
    attempts INTEGER NOT NULL DEFAULT 0,
    last_error TEXT NOT NULL DEFAULT '' CHECK (length(last_error) <= 1000),
    dsn_needed BOOLEAN NOT NULL DEFAULT FALSE,
    dsn_sent_at BIGINT,
    finished_at BIGINT
);
CREATE INDEX mail_queue_due ON mail_queue (next_attempt_at) WHERE finished_at IS NULL;
CREATE INDEX mail_queue_user ON mail_queue (user_id);
CREATE INDEX mail_queue_blob ON mail_queue (blob);
CREATE INDEX mail_queue_dsn ON mail_queue (finished_at) WHERE dsn_needed AND dsn_sent_at IS NULL AND finished_at IS NOT NULL;

CREATE TABLE mail_queue_recipients (
    queue_id BIGINT NOT NULL REFERENCES mail_queue ON DELETE CASCADE,
    address TEXT NOT NULL CHECK (length(address) BETWEEN 3 AND 320),
    status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'delivered', 'deferred', 'failed')),
    attempts INTEGER NOT NULL DEFAULT 0,
    last_error TEXT NOT NULL DEFAULT '' CHECK (length(last_error) <= 1000),
    updated_at BIGINT NOT NULL,
    PRIMARY KEY (queue_id, address)
);

CREATE TRIGGER mail_queue_dead_blob AFTER DELETE ON mail_queue
    FOR EACH ROW EXECUTE FUNCTION mark_dead_blob();
CREATE TRIGGER dead_blobs_keep_mail BEFORE DELETE ON dead_blobs
    FOR EACH ROW EXECUTE FUNCTION mail_guard_live_blob();
