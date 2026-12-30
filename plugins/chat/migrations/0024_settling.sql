CREATE TABLE "away" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "room" text NOT NULL,
    "person" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "away_room_person_key" UNIQUE ("tenant", "room", "person")
);

CREATE INDEX "away_person_idx" ON "away" ("tenant", "person");

CREATE TABLE "owed" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "kind" text NOT NULL,
    "thing" text NOT NULL,
    "step" text NOT NULL,
    "room" text NOT NULL,
    "person" text NOT NULL,
    "people" jsonb NOT NULL,
    "tried" timestamptz,
    "since" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE INDEX "owed_room_idx" ON "owed" ("tenant", "room");

CREATE INDEX "owed_person_idx" ON "owed" ("tenant", "person");

ALTER TABLE "searched" ADD COLUMN "takes" boolean NOT NULL DEFAULT false;

ALTER TABLE "searched" ADD COLUMN "stirred" text NOT NULL DEFAULT '';

CREATE INDEX "searched_stirred_idx" ON "searched" ("tenant", "stirred");

ALTER TABLE "searched" ADD COLUMN "tried" timestamptz;

ALTER TABLE "searched" ADD COLUMN "refused" timestamptz;
