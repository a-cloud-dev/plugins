CREATE TABLE calendar_subscriptions (
    collection_id BIGINT PRIMARY KEY REFERENCES dav_collections ON DELETE CASCADE,
    url TEXT NOT NULL,
    refresh_seconds INTEGER NOT NULL DEFAULT 21600 CHECK (refresh_seconds BETWEEN 900 AND 604800),
    last_fetched_at BIGINT,
    next_fetch_at BIGINT NOT NULL,
    last_error TEXT NOT NULL DEFAULT ''
);
CREATE INDEX calendar_subscriptions_due ON calendar_subscriptions (next_fetch_at);
