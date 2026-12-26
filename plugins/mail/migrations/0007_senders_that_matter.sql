CREATE TABLE "weight" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "address" text NOT NULL,
    "important" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "weight_person_address_key" UNIQUE ("tenant", "person", "address")
);
