CREATE TABLE "version_author" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "version" bigint NOT NULL,
    "person" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "version_author_version_fkey" FOREIGN KEY ("tenant", "version") REFERENCES "page_version" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "version_author_version_person_key" UNIQUE ("tenant", "version", "person")
);

ALTER TABLE "draft" ADD COLUMN "writers" jsonb;

ALTER TABLE "draft" ADD COLUMN "discarded_at" timestamptz;
