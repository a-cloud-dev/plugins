CREATE TABLE "origin" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "event" text NOT NULL,
    "room" text NOT NULL,
    "from_room" text NOT NULL,
    "from_event" text NOT NULL,
    "from_thread" text,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "origin_event_key" UNIQUE ("tenant", "event")
);

CREATE INDEX "origin_room_idx" ON "origin" ("tenant", "room");

CREATE TABLE "poll" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "event" text NOT NULL,
    "room" text NOT NULL,
    "person" text NOT NULL,
    "question" text NOT NULL,
    "options" jsonb NOT NULL,
    "many" boolean NOT NULL,
    "named" boolean NOT NULL,
    "closed" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "poll_event_key" UNIQUE ("tenant", "event")
);

CREATE INDEX "poll_room_idx" ON "poll" ("tenant", "room");

CREATE TABLE "vote" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "poll" bigint NOT NULL,
    "person" text NOT NULL,
    "choice" integer NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "vote_poll_person_choice_key" UNIQUE ("tenant", "poll", "person", "choice")
);
