CREATE TABLE "rule" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "sender" bigint,
    "words" text NOT NULL,
    "kind" bigint,
    "tag" bigint,
    PRIMARY KEY ("tenant", "id")
);

CREATE INDEX "rule_person_idx" ON "rule" ("tenant", "person");

ALTER TABLE "document" ADD COLUMN "amount" bigint;

ALTER TABLE "document" ADD COLUMN "currency" text;

ALTER TABLE "document" ADD COLUMN "number" text;

ALTER TABLE "document" ADD COLUMN "settled" text NOT NULL DEFAULT '';

ALTER TABLE "document" ADD COLUMN "guessed_sender" bigint;

ALTER TABLE "document" ADD COLUMN "guessed_kind" bigint;

ALTER TABLE "document" ADD COLUMN "guessed_tags" jsonb;

ALTER TABLE "document" ADD COLUMN "ruled" jsonb;

ALTER TABLE "document" ADD COLUMN "taught" timestamptz;

CREATE INDEX "document_taught_idx" ON "document" ("tenant", "taught");

ALTER TABLE "document" ADD COLUMN "is_stale" boolean NOT NULL DEFAULT false;

UPDATE "document" SET "settled" = concat(CASE WHEN "date" IS NOT NULL THEN 'd' END,
    CASE WHEN "sender" IS NOT NULL THEN 's' END, CASE WHEN "kind" IS NOT NULL THEN 'k' END);

CREATE INDEX "document_is_stale_idx" ON "document" ("tenant", "is_stale");

ALTER TABLE "paper" ADD COLUMN "day" text;

ALTER TABLE "paper" ADD COLUMN "facts" jsonb;

ALTER TABLE "paper" ADD COLUMN "traits" jsonb;

ALTER TABLE "paper" ADD COLUMN "told" bigint NOT NULL DEFAULT 0;

CREATE INDEX "paper_told_idx" ON "paper" ("tenant", "told");
