CREATE TABLE calendar_settings (
    user_id BIGINT PRIMARY KEY REFERENCES users ON DELETE CASCADE,
    week_start SMALLINT NOT NULL DEFAULT 1 CHECK (week_start BETWEEN 1 AND 7),
    show_weekends BOOLEAN NOT NULL DEFAULT TRUE,
    show_week_numbers BOOLEAN NOT NULL DEFAULT TRUE,
    work_start SMALLINT NOT NULL DEFAULT 540 CHECK (work_start BETWEEN 0 AND 1439),
    work_end SMALLINT NOT NULL DEFAULT 1020 CHECK (work_end BETWEEN 1 AND 1440),
    work_days SMALLINT NOT NULL DEFAULT 31 CHECK (work_days BETWEEN 0 AND 127),
    second_zone TEXT NOT NULL DEFAULT '',
    default_reminder INTEGER CHECK (default_reminder BETWEEN 0 AND 40320),
    default_view TEXT NOT NULL DEFAULT 'week',
    CHECK (work_start < work_end)
);
