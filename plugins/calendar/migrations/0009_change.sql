CREATE TABLE "reached" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "addresses" jsonb NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "reached_person_key" UNIQUE ("tenant", "person")
);
