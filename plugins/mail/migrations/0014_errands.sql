CREATE TABLE "errand" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "parcel" bigint,
    "sender" text NOT NULL,
    "domain" text NOT NULL,
    "people" jsonb NOT NULL,
    "blob" text NOT NULL,
    "size" bigint NOT NULL,
    "attempts" integer NOT NULL,
    "next_at" timestamptz NOT NULL,
    "until" timestamptz NOT NULL,
    "said" text NOT NULL,
    "german" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE INDEX "errand_person_idx" ON "errand" ("tenant", "person");

CREATE INDEX "errand_next_at_idx" ON "errand" ("tenant", "next_at");

CREATE TABLE "posted" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "day" bigint NOT NULL,
    "count" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "posted_person_day_key" UNIQUE ("tenant", "person", "day")
);

ALTER TABLE "parcel" ADD COLUMN "german" boolean NOT NULL DEFAULT false;
