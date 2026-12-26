CREATE TABLE "deposit" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "version" bigint NOT NULL,
    "room" text NOT NULL,
    "session" text NOT NULL,
    "first" bigint NOT NULL,
    "forwarded" bigint NOT NULL,
    "verified" boolean NOT NULL,
    "value" jsonb NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "deposit_person_version_room_session_key" UNIQUE ("tenant", "person", "version", "room", "session")
);

CREATE TABLE "lock" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "device" text NOT NULL,
    "keys" jsonb NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "lock_person_device_key" UNIQUE ("tenant", "person", "device")
);

CREATE TABLE "posted" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "device" text NOT NULL,
    "number" bigint NOT NULL,
    "sender" text NOT NULL,
    "kind" text NOT NULL,
    "value" jsonb NOT NULL,
    "at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "posted_person_device_number_key" UNIQUE ("tenant", "person", "device", "number")
);

CREATE INDEX "posted_at_idx" ON "posted" ("tenant", "at");

CREATE TABLE "signed" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "target" text NOT NULL,
    "signer" text NOT NULL,
    "key" text NOT NULL,
    "value" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "signed_person_target_signer_key_key" UNIQUE ("tenant", "person", "target", "signer", "key")
);

CREATE TABLE "signet" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "kind" text NOT NULL,
    "keys" jsonb NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "signet_person_kind_key" UNIQUE ("tenant", "person", "kind")
);

CREATE TABLE "spare" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "device" text NOT NULL,
    "algorithm" text NOT NULL,
    "name" text NOT NULL,
    "value" jsonb NOT NULL,
    "lasting" boolean NOT NULL,
    "used" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "spare_person_device_algorithm_name_key" UNIQUE ("tenant", "person", "device", "algorithm", "name")
);

CREATE TABLE "vault" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "version" bigint NOT NULL,
    "algorithm" text NOT NULL,
    "auth" jsonb NOT NULL,
    "etag" bigint NOT NULL,
    "gone" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "vault_person_version_key" UNIQUE ("tenant", "person", "version")
);

ALTER TABLE "brought" ADD COLUMN "event" text;

CREATE INDEX "brought_event_idx" ON "brought" ("tenant", "event");

ALTER TABLE "reader" ADD COLUMN "ring" bigint NOT NULL DEFAULT 0;

ALTER TABLE "reader" ADD COLUMN "post" bigint NOT NULL DEFAULT 0;
