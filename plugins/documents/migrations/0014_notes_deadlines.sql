CREATE TABLE "bundle" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "blob" text NOT NULL,
    "pieces" jsonb NOT NULL,
    "made" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE INDEX "bundle_person_idx" ON "bundle" ("tenant", "person");

CREATE TABLE "deadline" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "document" bigint NOT NULL,
    "day" text NOT NULL,
    "ahead" bigint,
    "zone" text NOT NULL,
    "is_done" boolean NOT NULL,
    "at" timestamptz,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "deadline_document_key" UNIQUE ("tenant", "document"),
    CONSTRAINT "deadline_document_fkey" FOREIGN KEY ("tenant", "document") REFERENCES "document" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "deadline_at_idx" ON "deadline" ("tenant", "at");

CREATE TABLE "note" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "document" bigint NOT NULL,
    "made" timestamptz NOT NULL,
    "text" text NOT NULL,
    "folded" text NOT NULL,
    "past" bigint,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "note_document_fkey" FOREIGN KEY ("tenant", "document") REFERENCES "document" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "note_document_idx" ON "note" ("tenant", "document");

CREATE INDEX "note_past_idx" ON "note" ("tenant", "past");

CREATE TABLE "story" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "document" bigint NOT NULL,
    "made" timestamptz NOT NULL,
    "by" text NOT NULL,
    "steps" jsonb NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "story_document_fkey" FOREIGN KEY ("tenant", "document") REFERENCES "document" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "story_document_idx" ON "story" ("tenant", "document");

ALTER TABLE "document" ADD COLUMN "away" timestamptz;
