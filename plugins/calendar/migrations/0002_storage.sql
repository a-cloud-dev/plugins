CREATE TABLE "calendar" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "owner" text NOT NULL,
    "name" text NOT NULL,
    "title" text NOT NULL,
    "description" text NOT NULL,
    "color" text NOT NULL,
    "timezone" text NOT NULL,
    "components" jsonb NOT NULL,
    "seq" bigint NOT NULL,
    "forgotten" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "calendar_owner_name_key" UNIQUE ("tenant", "owner", "name")
);

CREATE TABLE "event" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "calendar" bigint NOT NULL,
    "name" text NOT NULL,
    "uid" text NOT NULL,
    "kind" text NOT NULL,
    "class" text NOT NULL,
    "title" text NOT NULL,
    "starts" bigint NOT NULL,
    "ends" bigint NOT NULL,
    "repeats" boolean NOT NULL,
    "size" integer NOT NULL,
    "seq" bigint NOT NULL,
    "changed" bigint NOT NULL,
    "rings" bigint NOT NULL,
    "data" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "event_calendar_fkey" FOREIGN KEY ("tenant", "calendar") REFERENCES "calendar" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "event_calendar_name_key" UNIQUE ("tenant", "calendar", "name"),
    CONSTRAINT "event_calendar_uid_key" UNIQUE ("tenant", "calendar", "uid")
);

CREATE INDEX "event_rings_idx" ON "event" ("tenant", "rings");

CREATE INDEX "event_calendar_ends_starts_idx" ON "event" ("tenant", "calendar", "ends", "starts");

CREATE INDEX "event_calendar_seq_idx" ON "event" ("tenant", "calendar", "seq");

CREATE TABLE "gone" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "calendar" bigint NOT NULL,
    "name" text NOT NULL,
    "seq" bigint NOT NULL,
    "at" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "gone_calendar_fkey" FOREIGN KEY ("tenant", "calendar") REFERENCES "calendar" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "gone_calendar_name_key" UNIQUE ("tenant", "calendar", "name")
);

CREATE INDEX "gone_calendar_seq_idx" ON "gone" ("tenant", "calendar", "seq");

CREATE TABLE "message" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "name" text NOT NULL,
    "method" text NOT NULL,
    "uid" text NOT NULL,
    "data" text NOT NULL,
    "at" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "message_person_name_key" UNIQUE ("tenant", "person", "name")
);

CREATE TABLE "plan" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "app" text NOT NULL,
    "key" text NOT NULL,
    "event" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "plan_event_fkey" FOREIGN KEY ("tenant", "event") REFERENCES "event" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "plan_person_app_key_key" UNIQUE ("tenant", "person", "app", "key")
);
