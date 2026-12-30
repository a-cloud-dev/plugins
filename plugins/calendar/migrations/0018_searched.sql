CREATE TABLE "searched" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "calendar" bigint NOT NULL,
    "seq" bigint NOT NULL,
    "event" bigint NOT NULL,
    "gone" bigint NOT NULL,
    "gone_name" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "searched_calendar_key" UNIQUE ("tenant", "calendar"),
    CONSTRAINT "searched_calendar_fkey" FOREIGN KEY ("tenant", "calendar") REFERENCES "calendar" ("tenant", "id") ON DELETE CASCADE
);
