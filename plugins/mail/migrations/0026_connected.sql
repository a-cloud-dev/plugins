CREATE TABLE "connected" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "address" text NOT NULL,
    "made_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "connected_person_address_key" UNIQUE ("tenant", "person", "address")
);
