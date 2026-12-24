CREATE TABLE "heard" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "address" text NOT NULL,
    "numbers" jsonb NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "heard_person_address_key" UNIQUE ("tenant", "person", "address")
);

CREATE TABLE "reached" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "address" text NOT NULL,
    "name" text NOT NULL,
    "count" bigint NOT NULL,
    "last" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "reached_person_address_key" UNIQUE ("tenant", "person", "address")
);
