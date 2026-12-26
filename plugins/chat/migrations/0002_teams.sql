CREATE TABLE "call" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "room" text NOT NULL,
    "video" boolean NOT NULL,
    "person" text NOT NULL,
    "name" text NOT NULL,
    "title" text NOT NULL,
    "started_at" timestamptz NOT NULL,
    "touched_at" timestamptz NOT NULL,
    "ended_at" timestamptz,
    PRIMARY KEY ("tenant", "id")
);

CREATE INDEX "call_room_idx" ON "call" ("tenant", "room");

CREATE TABLE "meeting" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "code" text NOT NULL,
    "room" text NOT NULL,
    "uid" text NOT NULL,
    "title" text NOT NULL,
    "person" text NOT NULL,
    "starts_at" timestamptz,
    "ends_at" timestamptz,
    "created_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "meeting_code_key" UNIQUE ("tenant", "code"),
    CONSTRAINT "meeting_room_key" UNIQUE ("tenant", "room"),
    CONSTRAINT "meeting_uid_key" UNIQUE ("tenant", "uid")
);

CREATE TABLE "notice" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "room" text NOT NULL,
    "event" text NOT NULL,
    "root" text,
    "kind" text NOT NULL,
    "by" text NOT NULL,
    "name" text NOT NULL,
    "sign" text NOT NULL,
    "words" text NOT NULL,
    "at" timestamptz NOT NULL,
    "seen" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "notice_person_event_kind_by_sign_key" UNIQUE ("tenant", "person", "event", "kind", "by", "sign")
);

CREATE INDEX "notice_person_at_idx" ON "notice" ("tenant", "person", "at");

CREATE TABLE "seat" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "call" bigint NOT NULL,
    "person" text NOT NULL,
    "name" text NOT NULL,
    "state" text NOT NULL,
    "here" boolean NOT NULL,
    "touched_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "seat_call_fkey" FOREIGN KEY ("tenant", "call") REFERENCES "call" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "seat_call_person_key" UNIQUE ("tenant", "call", "person")
);

CREATE INDEX "seat_person_idx" ON "seat" ("tenant", "person");

CREATE TABLE "team" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "name" text NOT NULL,
    "about" text NOT NULL,
    "created_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE TABLE "teammate" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "team" bigint NOT NULL,
    "person" text NOT NULL,
    "name" text NOT NULL,
    "owner" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "teammate_team_fkey" FOREIGN KEY ("tenant", "team") REFERENCES "team" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "teammate_team_person_key" UNIQUE ("tenant", "team", "person")
);

CREATE INDEX "teammate_person_idx" ON "teammate" ("tenant", "person");

ALTER TABLE "channel" ADD COLUMN "team" bigint;

CREATE INDEX "channel_team_idx" ON "channel" ("tenant", "team");

ALTER TABLE "channel" ADD COLUMN "general" boolean NOT NULL DEFAULT false;

ALTER TABLE "channel" ADD COLUMN "posts" boolean NOT NULL DEFAULT false;

CREATE INDEX "follow_event_idx" ON "follow" ("tenant", "event");

ALTER TABLE "profile" ADD COLUMN "presence" text NOT NULL DEFAULT '';

UPDATE "profile" SET "presence" = CASE WHEN "away" THEN 'away' ELSE 'available' END;

ALTER TABLE "profile" DROP COLUMN "away";
