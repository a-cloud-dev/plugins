CREATE TABLE "options" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "kind" text NOT NULL,
    "content" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "options_person_kind_key" UNIQUE ("tenant", "person", "kind")
);
