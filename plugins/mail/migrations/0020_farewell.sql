CREATE TABLE "farewell" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "address" text NOT NULL,
    "link" text NOT NULL,
    "state" text NOT NULL,
    "attempts" integer NOT NULL,
    "asked_at" timestamptz NOT NULL,
    "next_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "farewell_person_address_key" UNIQUE ("tenant", "person", "address")
);

CREATE INDEX "farewell_state_next_at_idx" ON "farewell" ("tenant", "state", "next_at");

ALTER TABLE "subscription" ADD COLUMN "at_once" boolean;
