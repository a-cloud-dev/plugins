CREATE TABLE "followed" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "document" bigint NOT NULL,
    "rule" bigint NOT NULL,
    "at" timestamptz NOT NULL,
    "is_open" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "followed_document_fkey" FOREIGN KEY ("tenant", "document") REFERENCES "document" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "followed_rule_fkey" FOREIGN KEY ("tenant", "rule") REFERENCES "rule" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "followed_document_rule_key" UNIQUE ("tenant", "document", "rule")
);

CREATE INDEX "followed_rule_idx" ON "followed" ("tenant", "rule");

CREATE TABLE "listener" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "rule" bigint NOT NULL,
    "person" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "listener_rule_fkey" FOREIGN KEY ("tenant", "rule") REFERENCES "rule" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "listener_rule_person_key" UNIQUE ("tenant", "rule", "person")
);

CREATE INDEX "listener_person_idx" ON "listener" ("tenant", "person");

CREATE TABLE "telling" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "rule" bigint NOT NULL,
    "document" bigint NOT NULL,
    "made" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "telling_rule_fkey" FOREIGN KEY ("tenant", "rule") REFERENCES "rule" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "telling_document_fkey" FOREIGN KEY ("tenant", "document") REFERENCES "document" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "telling_rule_document_key" UNIQUE ("tenant", "rule", "document")
);

CREATE INDEX "telling_document_idx" ON "telling" ("tenant", "document");

ALTER TABLE "document" ADD COLUMN "passed" timestamptz;

ALTER TABLE "document" ADD COLUMN "changed" timestamptz;

ALTER TABLE "rule" ADD COLUMN "moment" text NOT NULL DEFAULT '';

ALTER TABLE "rule" ADD COLUMN "base" text NOT NULL DEFAULT '';

ALTER TABLE "rule" ADD COLUMN "days" bigint NOT NULL DEFAULT 0;

ALTER TABLE "rule" ADD COLUMN "is_kind" bigint;

ALTER TABLE "rule" ADD COLUMN "has_tag" bigint;

ALTER TABLE "rule" ADD COLUMN "place" bigint;

ALTER TABLE "rule" ADD COLUMN "names" bigint;

ALTER TABLE "rule" ADD COLUMN "takes" bigint;

ALTER TABLE "rule" ADD COLUMN "tells_me" boolean NOT NULL DEFAULT false;

ALTER TABLE "rule" ADD COLUMN "note" text NOT NULL DEFAULT '';

ALTER TABLE "rule" ADD COLUMN "maker" text NOT NULL DEFAULT '';

ALTER TABLE "rule" ADD COLUMN "made" timestamptz NOT NULL DEFAULT '1970-01-01 00:00:00+00';

ALTER TABLE "rule" ADD COLUMN "zone" text NOT NULL DEFAULT '';

ALTER TABLE "rule" ADD COLUMN "looked" text;

ALTER TABLE "source" ADD COLUMN "since" timestamptz;

UPDATE "rule" SET "moment" = 'fits', "base" = 'date', "zone" = 'UTC', "made" = now();

UPDATE "source" SET "since" = "walked";

INSERT INTO "followed" ("tenant", "document", "rule", "at", "is_open")
SELECT d."tenant", d."id", r."id", now(), false FROM "document" d
JOIN "rule" r ON r."tenant" = d."tenant" AND r."person" = d."person"
WHERE d."ruled" @> to_jsonb(r."id");
