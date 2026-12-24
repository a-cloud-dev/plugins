CREATE TABLE "listed" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "calendar" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "listed_calendar_fkey" FOREIGN KEY ("tenant", "calendar") REFERENCES "calendar" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "listed_person_calendar_key" UNIQUE ("tenant", "person", "calendar")
);

ALTER TABLE "calendar" ADD COLUMN "offered" boolean NOT NULL DEFAULT false;
