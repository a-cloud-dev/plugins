CREATE TABLE "template_file" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "template" bigint NOT NULL,
    "owner" text NOT NULL,
    "name" text NOT NULL,
    "media_type" text NOT NULL,
    "size" bigint NOT NULL,
    "blob" text NOT NULL,
    "created_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "template_file_template_fkey" FOREIGN KEY ("tenant", "template") REFERENCES "template" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "template_file_template_idx" ON "template_file" ("tenant", "template");

CREATE INDEX "template_file_blob_idx" ON "template_file" ("tenant", "blob");

INSERT INTO "template_file" ("tenant", "template", "owner", "name", "media_type", "size", "blob", "created_at")
SELECT DISTINCT ON (t."tenant", t."id", a."blob") t."tenant", t."id", a."owner", a."name", a."media_type", a."size", a."blob", a."created_at"
FROM "template" t
JOIN "wiki_page" p ON p."tenant" = t."tenant" AND p."space" = t."space"
JOIN "attachment" a ON a."tenant" = p."tenant" AND a."page" = p."id"
WHERE a."media_type" LIKE 'image/%' AND position('upload:' || a."blob" IN t."doc"::text) > 0
ORDER BY t."tenant", t."id", a."blob", a."id";
