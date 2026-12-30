CREATE TABLE "filing" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "folder" text NOT NULL,
    "name" text NOT NULL,
    "pattern" text NOT NULL,
    "language" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "filing_person_key" UNIQUE ("tenant", "person")
);
