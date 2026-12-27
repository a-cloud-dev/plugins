CREATE TABLE "colour" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "calendar" bigint NOT NULL,
    "color" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "colour_calendar_fkey" FOREIGN KEY ("tenant", "calendar") REFERENCES "calendar" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "colour_person_calendar_key" UNIQUE ("tenant", "person", "calendar")
);
