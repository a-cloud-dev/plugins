CREATE TABLE "watch" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "calendar" bigint NOT NULL,
    "added" boolean NOT NULL,
    "changed" boolean NOT NULL,
    "removed" boolean NOT NULL,
    "answered" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "watch_calendar_fkey" FOREIGN KEY ("tenant", "calendar") REFERENCES "calendar" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "watch_person_calendar_key" UNIQUE ("tenant", "person", "calendar")
);

CREATE INDEX "watch_calendar_idx" ON "watch" ("tenant", "calendar");
