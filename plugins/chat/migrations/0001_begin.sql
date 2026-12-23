CREATE TABLE "bookmark" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "room" text NOT NULL,
    "title" text NOT NULL,
    "address" text NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE INDEX "bookmark_room_idx" ON "bookmark" ("tenant", "room");

CREATE TABLE "channel" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "room" text NOT NULL,
    "name" text NOT NULL,
    "topic" text NOT NULL,
    "listed" boolean NOT NULL,
    "gathering" boolean NOT NULL,
    "person" text NOT NULL,
    "changed_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "channel_room_key" UNIQUE ("tenant", "room")
);

CREATE TABLE "draft" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "room" text NOT NULL,
    "thread" text NOT NULL,
    "text" text NOT NULL,
    "changed_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "draft_person_room_thread_key" UNIQUE ("tenant", "person", "room", "thread")
);

CREATE TABLE "follow" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "room" text NOT NULL,
    "event" text NOT NULL,
    "following" boolean NOT NULL,
    "seen" bigint NOT NULL,
    "touched_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "follow_person_event_key" UNIQUE ("tenant", "person", "event")
);

CREATE INDEX "follow_person_following_idx" ON "follow" ("tenant", "person", "following");

CREATE TABLE "media_copy" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "address" text NOT NULL,
    "blob" jsonb NOT NULL,
    "made_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "media_copy_address_key" UNIQUE ("tenant", "address")
);

CREATE INDEX "media_copy_made_at_idx" ON "media_copy" ("tenant", "made_at");

CREATE TABLE "pin" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "room" text NOT NULL,
    "event" text NOT NULL,
    "person" text NOT NULL,
    "created_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "pin_room_event_key" UNIQUE ("tenant", "room", "event")
);

CREATE TABLE "profile" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "emoji" text NOT NULL,
    "words" text NOT NULL,
    "until" timestamptz,
    "away" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "profile_person_key" UNIQUE ("tenant", "person")
);

CREATE TABLE "saved" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "room" text NOT NULL,
    "event" text NOT NULL,
    "words" text NOT NULL,
    "state" text NOT NULL,
    "remind_at" timestamptz,
    "created_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "saved_person_event_key" UNIQUE ("tenant", "person", "event")
);

CREATE INDEX "saved_person_state_idx" ON "saved" ("tenant", "person", "state");

CREATE TABLE "shelf" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "name" text NOT NULL,
    "position" integer NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE INDEX "shelf_person_idx" ON "shelf" ("tenant", "person");

CREATE TABLE "placement" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "room" text NOT NULL,
    "starred" boolean NOT NULL,
    "shelf" bigint,
    "unread_from" text,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "placement_shelf_fkey" FOREIGN KEY ("tenant", "shelf") REFERENCES "shelf" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "placement_person_room_key" UNIQUE ("tenant", "person", "room")
);

CREATE TABLE "wish" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "room" text NOT NULL,
    "person" text NOT NULL,
    "name" text NOT NULL,
    "created_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "wish_room_person_key" UNIQUE ("tenant", "room", "person")
);
