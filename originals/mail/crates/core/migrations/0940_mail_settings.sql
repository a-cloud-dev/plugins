CREATE TABLE mail_settings (
    user_id BIGINT PRIMARY KEY REFERENCES users ON DELETE CASCADE,
    signature TEXT NOT NULL DEFAULT '' CHECK (length(signature) <= 4000)
);
