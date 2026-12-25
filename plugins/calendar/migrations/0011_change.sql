ALTER TABLE "event" ADD COLUMN "words" text NOT NULL DEFAULT '';

ALTER TABLE "event" ADD COLUMN "reading" integer NOT NULL DEFAULT 0;

CREATE INDEX "event_reading_idx" ON "event" ("tenant", "reading");
