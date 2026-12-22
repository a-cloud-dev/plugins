CREATE TABLE mail_domains (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    name TEXT NOT NULL CHECK (name = lower(name) AND length(name) BETWEEN 1 AND 255 AND name ~ '^[a-z0-9.-]+$'),
    is_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    dkim_selector TEXT CHECK (length(dkim_selector) BETWEEN 1 AND 63),
    dkim_key_sealed TEXT CHECK (length(dkim_key_sealed) BETWEEN 1 AND 16384),
    created_at BIGINT NOT NULL,
    CHECK ((dkim_selector IS NULL) = (dkim_key_sealed IS NULL))
);
CREATE UNIQUE INDEX mail_domains_name ON mail_domains (name);

CREATE TABLE mail_addresses (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    domain_id BIGINT NOT NULL REFERENCES mail_domains ON DELETE CASCADE,
    local_part TEXT NOT NULL CHECK (length(local_part) BETWEEN 1 AND 64 AND local_part = lower(local_part)),
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('primary', 'alias')),
    is_catch_all BOOLEAN NOT NULL DEFAULT FALSE,
    created_at BIGINT NOT NULL,
    CHECK (NOT is_catch_all OR local_part = '*')
);
CREATE UNIQUE INDEX mail_addresses_local ON mail_addresses (domain_id, local_part);
CREATE UNIQUE INDEX mail_addresses_primary ON mail_addresses (user_id) WHERE kind = 'primary';
CREATE INDEX mail_addresses_user ON mail_addresses (user_id);

CREATE TABLE mail_mailboxes (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    name TEXT COLLATE "C" NOT NULL CHECK (length(name) BETWEEN 1 AND 1024),
    role TEXT CHECK (role IN ('inbox', 'drafts', 'sent', 'junk', 'trash', 'archive')),
    uidvalidity BIGINT NOT NULL CHECK (uidvalidity BETWEEN 1 AND 4294967295),
    uidnext BIGINT NOT NULL DEFAULT 1 CHECK (uidnext BETWEEN 1 AND 4294967296),
    highestmodseq BIGINT NOT NULL DEFAULT 1 CHECK (highestmodseq >= 1),
    is_subscribed BOOLEAN NOT NULL DEFAULT TRUE,
    created_at BIGINT NOT NULL
);
CREATE UNIQUE INDEX mail_mailboxes_name ON mail_mailboxes (user_id, name);
CREATE UNIQUE INDEX mail_mailboxes_role ON mail_mailboxes (user_id, role) WHERE role IS NOT NULL;

CREATE TABLE mail_threads (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE
);
CREATE INDEX mail_threads_user ON mail_threads (user_id);

CREATE TABLE mail_thread_ids (
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    rfc_id TEXT NOT NULL CHECK (length(rfc_id) BETWEEN 1 AND 255),
    thread_id BIGINT NOT NULL REFERENCES mail_threads ON DELETE CASCADE,
    PRIMARY KEY (user_id, rfc_id)
);
CREATE INDEX mail_thread_ids_thread ON mail_thread_ids (thread_id);

CREATE TABLE mail_messages (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users ON DELETE CASCADE,
    blob TEXT NOT NULL CHECK (blob ~ '^[0-9a-f]{64}$'),
    size BIGINT NOT NULL CHECK (size >= 0),
    internal_date BIGINT NOT NULL,
    received_at BIGINT NOT NULL,
    sent_at BIGINT NOT NULL,
    thread_id BIGINT NOT NULL REFERENCES mail_threads ON DELETE CASCADE,
    rfc_message_id TEXT CHECK (length(rfc_message_id) <= 255),
    in_reply_to TEXT CHECK (length(in_reply_to) <= 255),
    reference_ids TEXT[] NOT NULL DEFAULT '{}' CHECK (cardinality(reference_ids) <= 50),
    subject TEXT NOT NULL DEFAULT '' CHECK (length(subject) <= 1000),
    thread_subject TEXT NOT NULL DEFAULT '' CHECK (length(thread_subject) <= 1000),
    from_text TEXT NOT NULL DEFAULT '' CHECK (length(from_text) <= 2000),
    to_text TEXT NOT NULL DEFAULT '' CHECK (length(to_text) <= 4000),
    cc_text TEXT NOT NULL DEFAULT '' CHECK (length(cc_text) <= 4000),
    from_address TEXT NOT NULL DEFAULT '' CHECK (length(from_address) <= 320),
    has_attachment BOOLEAN NOT NULL DEFAULT FALSE,
    preview TEXT NOT NULL DEFAULT '' CHECK (length(preview) <= 256),
    delivery_key TEXT CHECK (length(delivery_key) BETWEEN 1 AND 200)
);
CREATE INDEX mail_messages_user ON mail_messages (user_id) INCLUDE (size);
CREATE INDEX mail_messages_thread ON mail_messages (thread_id);
CREATE INDEX mail_messages_thread_subject ON mail_messages (user_id, thread_subject, received_at DESC);
CREATE INDEX mail_messages_blob ON mail_messages (blob);
CREATE INDEX mail_messages_rfc_id ON mail_messages (user_id, rfc_message_id);
CREATE UNIQUE INDEX mail_messages_delivery_key ON mail_messages (user_id, delivery_key) WHERE delivery_key IS NOT NULL;
CREATE INDEX mail_messages_subject ON mail_messages USING gin (subject gin_trgm_ops);
CREATE INDEX mail_messages_from ON mail_messages USING gin (from_text gin_trgm_ops);
CREATE INDEX mail_messages_to ON mail_messages USING gin (to_text gin_trgm_ops);

CREATE TABLE mail_mailbox_messages (
    mailbox_id BIGINT NOT NULL REFERENCES mail_mailboxes ON DELETE CASCADE,
    uid BIGINT NOT NULL CHECK (uid BETWEEN 1 AND 4294967295),
    message_id BIGINT NOT NULL REFERENCES mail_messages ON DELETE CASCADE,
    modseq BIGINT NOT NULL,
    created_modseq BIGINT NOT NULL,
    is_seen BOOLEAN NOT NULL DEFAULT FALSE,
    is_answered BOOLEAN NOT NULL DEFAULT FALSE,
    is_flagged BOOLEAN NOT NULL DEFAULT FALSE,
    is_deleted BOOLEAN NOT NULL DEFAULT FALSE,
    is_draft BOOLEAN NOT NULL DEFAULT FALSE,
    keywords TEXT[] NOT NULL DEFAULT '{}' CHECK (cardinality(keywords) <= 64),
    PRIMARY KEY (mailbox_id, uid)
);
CREATE INDEX mail_mailbox_messages_modseq ON mail_mailbox_messages (mailbox_id, modseq);
CREATE INDEX mail_mailbox_messages_message ON mail_mailbox_messages (message_id);

CREATE TABLE mail_expunged (
    mailbox_id BIGINT NOT NULL REFERENCES mail_mailboxes ON DELETE CASCADE,
    uid BIGINT NOT NULL,
    modseq BIGINT NOT NULL,
    expunged_at BIGINT NOT NULL,
    PRIMARY KEY (mailbox_id, uid)
);
CREATE INDEX mail_expunged_modseq ON mail_expunged (mailbox_id, modseq);

CREATE FUNCTION mail_guard_live_blob() RETURNS TRIGGER
LANGUAGE plpgsql AS $$
BEGIN
    IF EXISTS (SELECT 1 FROM mail_messages WHERE blob = old.blob)
       OR EXISTS (SELECT 1 FROM mail_queue WHERE blob = old.blob) THEN
        RETURN NULL;
    END IF;
    RETURN old;
END
$$;

CREATE TRIGGER mail_messages_dead_blob AFTER DELETE ON mail_messages
    FOR EACH ROW EXECUTE FUNCTION mark_dead_blob();
