CREATE TABLE "pulse" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "seen_at" timestamptz NOT NULL,
    "active_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "pulse_person_key" UNIQUE ("tenant", "person")
);
