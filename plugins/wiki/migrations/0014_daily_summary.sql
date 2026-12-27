CREATE TABLE "daily" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "daily_person_key" UNIQUE ("tenant", "person")
);
