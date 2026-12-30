CREATE TABLE "opened" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "file" text NOT NULL,
    "name" text NOT NULL,
    "seen" timestamptz NOT NULL,
    "pinned" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "opened_person_file_key" UNIQUE ("tenant", "person", "file")
);

CREATE INDEX "opened_file_idx" ON "opened" ("tenant", "file");

CREATE INDEX "opened_person_pinned_seen_idx" ON "opened" ("tenant", "person", "pinned", "seen");

CREATE TABLE "picture" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "file" text NOT NULL,
    "key" text NOT NULL,
    "blob" text NOT NULL,
    "sent_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "picture_file_key_key" UNIQUE ("tenant", "file", "key")
);

CREATE INDEX "picture_sent_at_idx" ON "picture" ("tenant", "sent_at");

CREATE TABLE "place" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "folder" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "place_person_key" UNIQUE ("tenant", "person")
);
