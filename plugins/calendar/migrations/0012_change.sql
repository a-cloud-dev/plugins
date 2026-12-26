CREATE TABLE "trash" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "calendar" bigint NOT NULL,
    "uid" text NOT NULL,
    "class" text NOT NULL,
    "size" integer NOT NULL,
    "data" text NOT NULL,
    "at" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "trash_calendar_fkey" FOREIGN KEY ("tenant", "calendar") REFERENCES "calendar" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "trash_at_idx" ON "trash" ("tenant", "at");

CREATE INDEX "trash_calendar_uid_idx" ON "trash" ("tenant", "calendar", "uid");
