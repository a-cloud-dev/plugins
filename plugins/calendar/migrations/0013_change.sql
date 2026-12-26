CREATE TABLE "feed" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "calendar" bigint NOT NULL,
    "address" text NOT NULL,
    "language" text NOT NULL,
    "body" text NOT NULL,
    "place" integer NOT NULL,
    "failed" text NOT NULL,
    "read" bigint NOT NULL,
    "due" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "feed_calendar_key" UNIQUE ("tenant", "calendar"),
    CONSTRAINT "feed_calendar_fkey" FOREIGN KEY ("tenant", "calendar") REFERENCES "calendar" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "feed_due_idx" ON "feed" ("tenant", "due");

ALTER TABLE "calendar" ADD COLUMN "fed" boolean NOT NULL DEFAULT false;
