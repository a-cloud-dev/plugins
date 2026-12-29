CREATE TABLE "claimed" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "device" text NOT NULL,
    "claimer" text NOT NULL,
    "count" bigint NOT NULL,
    "at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "claimed_person_device_claimer_key" UNIQUE ("tenant", "person", "device", "claimer")
);

CREATE INDEX "claimed_at_idx" ON "claimed" ("tenant", "at");
