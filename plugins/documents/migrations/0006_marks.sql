CREATE TABLE "marks" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "last" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "marks_person_key" UNIQUE ("tenant", "person")
);

ALTER TABLE "document" ADD COLUMN "mark" bigint;

CREATE INDEX "document_mark_idx" ON "document" ("tenant", "mark");

ALTER TABLE "label" ADD COLUMN "mark" bigint;

CREATE INDEX "label_mark_idx" ON "label" ("tenant", "mark");

ALTER TABLE "view" ADD COLUMN "mark" bigint;

CREATE INDEX "view_mark_idx" ON "view" ("tenant", "mark");
