CREATE TABLE "conversation" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "room" text NOT NULL,
    "kind" text NOT NULL,
    "name" text NOT NULL,
    "topic" text NOT NULL,
    "encrypted" boolean NOT NULL,
    "past" boolean NOT NULL,
    "last" bigint NOT NULL,
    "pair" text,
    "person" text NOT NULL,
    "key" text NOT NULL,
    "made_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "conversation_room_key" UNIQUE ("tenant", "room"),
    CONSTRAINT "conversation_pair_key" UNIQUE ("tenant", "pair"),
    CONSTRAINT "conversation_person_key_key" UNIQUE ("tenant", "person", "key")
);

CREATE TABLE "membership" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "room" text NOT NULL,
    "person" text NOT NULL,
    "name" text NOT NULL,
    "state" text NOT NULL,
    "power" integer NOT NULL,
    "position" bigint NOT NULL,
    "since" bigint NOT NULL,
    "read" bigint NOT NULL,
    "read_event" text,
    "notify" text NOT NULL,
    "changed" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "membership_room_person_key" UNIQUE ("tenant", "room", "person")
);

CREATE INDEX "membership_person_state_idx" ON "membership" ("tenant", "person", "state");

CREATE TABLE "mention" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "event" text NOT NULL,
    "room" text NOT NULL,
    "person" text NOT NULL,
    "position" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "mention_event_person_key" UNIQUE ("tenant", "event", "person")
);

CREATE INDEX "mention_person_room_position_idx" ON "mention" ("tenant", "person", "room", "position");

CREATE TABLE "said" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "position" bigint NOT NULL,
    "event" text NOT NULL,
    "room" text NOT NULL,
    "person" text NOT NULL,
    "kind" text NOT NULL,
    "emote" boolean NOT NULL,
    "whom" text,
    "text" text NOT NULL,
    "file" jsonb,
    "blob" text,
    "shown" boolean NOT NULL,
    "root" text,
    "quoted" text,
    "about" text,
    "replies" integer NOT NULL,
    "edited" boolean NOT NULL,
    "redacted" boolean NOT NULL,
    "key" text,
    "at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "said_position_key" UNIQUE ("tenant", "position"),
    CONSTRAINT "said_event_key" UNIQUE ("tenant", "event"),
    CONSTRAINT "said_person_key_key" UNIQUE ("tenant", "person", "key")
);

CREATE INDEX "said_blob_idx" ON "said" ("tenant", "blob");

CREATE INDEX "said_root_idx" ON "said" ("tenant", "root");

CREATE INDEX "said_about_idx" ON "said" ("tenant", "about");

CREATE INDEX "said_room_position_idx" ON "said" ("tenant", "room", "position");

CREATE TABLE "tally" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "name" text NOT NULL,
    "value" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "tally_name_key" UNIQUE ("tenant", "name")
);

CREATE TABLE "typing" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "room" text NOT NULL,
    "person" text NOT NULL,
    "until" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "typing_room_person_key" UNIQUE ("tenant", "room", "person")
);

DROP TABLE "media_copy";
