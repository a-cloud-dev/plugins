CREATE TABLE "slot" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "name" text NOT NULL,
    "folded" text NOT NULL,
    "sort" text NOT NULL,
    "choices" jsonb NOT NULL,
    "is_column" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "slot_person_folded_key" UNIQUE ("tenant", "person", "folded")
);

CREATE TABLE "link" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "field" bigint NOT NULL,
    "document" bigint NOT NULL,
    "other" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "link_field_fkey" FOREIGN KEY ("tenant", "field") REFERENCES "slot" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "link_document_fkey" FOREIGN KEY ("tenant", "document") REFERENCES "document" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "link_other_fkey" FOREIGN KEY ("tenant", "other") REFERENCES "document" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "link_field_document_other_key" UNIQUE ("tenant", "field", "document", "other")
);

CREATE INDEX "link_document_idx" ON "link" ("tenant", "document");

CREATE INDEX "link_other_idx" ON "link" ("tenant", "other");

CREATE TABLE "value" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "document" bigint NOT NULL,
    "field" bigint NOT NULL,
    "text" text NOT NULL,
    "folded" text NOT NULL,
    "amount" bigint,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "value_document_fkey" FOREIGN KEY ("tenant", "document") REFERENCES "document" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "value_field_fkey" FOREIGN KEY ("tenant", "field") REFERENCES "slot" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "value_document_field_key" UNIQUE ("tenant", "document", "field")
);

CREATE INDEX "value_field_amount_idx" ON "value" ("tenant", "field", "amount");

ALTER TABLE "label" ADD COLUMN "parent" bigint;

CREATE INDEX "label_parent_idx" ON "label" ("tenant", "parent");

ALTER TABLE "label" ADD COLUMN "colour" text;

ALTER TABLE "label" ADD COLUMN "is_inbox" boolean NOT NULL DEFAULT false;

ALTER TABLE "rule" ADD COLUMN "if_field" bigint;

ALTER TABLE "rule" ADD COLUMN "if_holds" text;

ALTER TABLE "rule" ADD COLUMN "if_least" text;

ALTER TABLE "rule" ADD COLUMN "if_most" text;

ALTER TABLE "rule" ADD COLUMN "own" bigint;

ALTER TABLE "rule" ADD COLUMN "own_text" text;

ALTER TABLE "rule" ADD COLUMN "day_field" bigint;
