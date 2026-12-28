CREATE TABLE "station" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "device" text NOT NULL,
    "label" text NOT NULL,
    "since" timestamptz NOT NULL,
    "seen_at" timestamptz NOT NULL,
    "ended" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "station_person_device_key" UNIQUE ("tenant", "person", "device")
);

CREATE INDEX "station_seen_at_idx" ON "station" ("tenant", "seen_at");
