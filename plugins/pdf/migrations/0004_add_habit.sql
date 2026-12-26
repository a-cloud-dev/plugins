CREATE TABLE "habit" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "kind" text NOT NULL,
    "settings" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "habit_person_kind_key" UNIQUE ("tenant", "person", "kind")
);
