CREATE TABLE "desk" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "folder" text NOT NULL,
    "name" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "desk_person_key" UNIQUE ("tenant", "person")
);

ALTER TABLE "document" ADD COLUMN "aside" boolean NOT NULL DEFAULT false;

ALTER TABLE "document" ADD COLUMN "before" jsonb;

ALTER TABLE "label" ADD COLUMN "code" text;

WITH "word" ("code", "folded") AS (VALUES
    ('invoice', 'invoice'), ('invoice', 'rechnung'), ('reminder', 'reminder'), ('reminder', 'mahnung'),
    ('contract', 'contract'), ('contract', 'vertrag'), ('notice', 'notice'), ('notice', 'bescheid'),
    ('offer', 'offer'), ('offer', 'angebot'), ('termination', 'termination'), ('termination', 'kundigung'),
    ('statement', 'statement'), ('statement', 'kontoauszug'), ('payslip', 'payslip'), ('payslip', 'gehaltsabrechnung'),
    ('policy', 'policy'), ('policy', 'versicherungsschein'), ('receipt', 'receipt'), ('receipt', 'quittung'),
    ('certificate', 'certificate'), ('certificate', 'bescheinigung'), ('letter', 'letter'), ('letter', 'brief')),
"first" AS (
    SELECT min(l."id") AS "id", l."tenant", w."code" FROM "label" l JOIN "word" w ON w."folded" = l."folded"
    WHERE l."sort" = 'kind' GROUP BY l."tenant", l."person", w."code")
UPDATE "label" SET "code" = f."code", "name" = '', "folded" = concat(':', f."code")
FROM "first" f WHERE f."id" = "label"."id" AND f."tenant" = "label"."tenant";
