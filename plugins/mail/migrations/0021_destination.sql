CREATE TABLE "destination" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "address" text NOT NULL,
    "code" text NOT NULL,
    "tries" integer NOT NULL,
    "asked_at" timestamptz NOT NULL,
    "confirmed" boolean NOT NULL,
    "everything" boolean NOT NULL,
    "german" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "destination_person_address_key" UNIQUE ("tenant", "person", "address")
);
