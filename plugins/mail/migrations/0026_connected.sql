CREATE TABLE "connected" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "address" text NOT NULL,
    "server" text NOT NULL,
    "login" text NOT NULL,
    "state" text NOT NULL,
    "trouble" text NOT NULL,
    "round" bigint NOT NULL,
    "tries" integer NOT NULL,
    "due_at" timestamptz NOT NULL,
    "fetched_at" timestamptz,
    "copied" boolean NOT NULL,
    "resting_since" timestamptz,
    "made_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "connected_person_address_key" UNIQUE ("tenant", "person", "address")
);

CREATE INDEX "connected_due_at_idx" ON "connected" ("tenant", "due_at");
