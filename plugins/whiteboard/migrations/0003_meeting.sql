CREATE TABLE "ballot" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "file" text NOT NULL,
    "author" text NOT NULL,
    "question" text NOT NULL,
    "each" bigint NOT NULL,
    "things" jsonb NOT NULL,
    "started_at" timestamptz NOT NULL,
    "ended_at" timestamptz,
    PRIMARY KEY ("tenant", "id")
);

CREATE INDEX "ballot_file_started_at_idx" ON "ballot" ("tenant", "file", "started_at");

CREATE TABLE "clock" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "file" text NOT NULL,
    "ends_at" timestamptz,
    "left_seconds" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "clock_file_key" UNIQUE ("tenant", "file")
);

CREATE TABLE "vote" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "ballot" bigint NOT NULL,
    "person" text NOT NULL,
    "thing" text NOT NULL,
    "count" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "vote_ballot_fkey" FOREIGN KEY ("tenant", "ballot") REFERENCES "ballot" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "vote_ballot_person_thing_key" UNIQUE ("tenant", "ballot", "person", "thing")
);

CREATE INDEX "vote_person_idx" ON "vote" ("tenant", "person");
