ALTER TABLE "ballot" ADD COLUMN "results" jsonb NOT NULL DEFAULT '[]'::jsonb;

ALTER TABLE "ballot" ADD COLUMN "people" bigint NOT NULL DEFAULT 0;
