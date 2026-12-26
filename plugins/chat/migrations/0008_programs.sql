CREATE TABLE "brought" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "blob" text NOT NULL,
    "person" text NOT NULL,
    "at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "brought_blob_key" UNIQUE ("tenant", "blob")
);

CREATE TABLE "keepsake" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "room" text NOT NULL,
    "kind" text NOT NULL,
    "value" jsonb NOT NULL,
    "revision" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "keepsake_person_room_kind_key" UNIQUE ("tenant", "person", "room", "kind")
);

CREATE INDEX "keepsake_person_revision_idx" ON "keepsake" ("tenant", "person", "revision");

CREATE TABLE "reader" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "revision" bigint NOT NULL,
    "note" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "reader_person_key" UNIQUE ("tenant", "person")
);

CREATE TABLE "waypoint" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "device" text NOT NULL,
    "number" bigint NOT NULL,
    "marks" jsonb NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "waypoint_person_device_number_key" UNIQUE ("tenant", "person", "device", "number")
);
