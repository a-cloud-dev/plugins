CREATE TABLE "opened" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "file" text NOT NULL,
    "name" text NOT NULL,
    "kind" text NOT NULL,
    "seen" timestamptz NOT NULL,
    "pinned" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "opened_person_file_key" UNIQUE ("tenant", "person", "file")
);

CREATE INDEX "opened_file_idx" ON "opened" ("tenant", "file");

CREATE TABLE "place" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "folder" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "place_person_key" UNIQUE ("tenant", "person")
);
