CREATE TABLE "archive" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "prefix" text NOT NULL,
    "last" bigint NOT NULL,
    "printed" bigint NOT NULL,
    "is_on" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "archive_person_key" UNIQUE ("tenant", "person")
);

ALTER TABLE "document" ADD COLUMN "archived" bigint;

ALTER TABLE "document" ADD COLUMN "is_numbered" boolean NOT NULL DEFAULT false;

ALTER TABLE "document" ADD CONSTRAINT "document_person_archived_key" UNIQUE ("tenant", "person", "archived");

ALTER TABLE "sheet" ADD COLUMN "codes" text;
