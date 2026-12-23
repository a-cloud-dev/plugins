ALTER TABLE "project" ADD COLUMN "follows_id" bigint;

ALTER TABLE "issue_type" ADD COLUMN "origin_id" bigint;

ALTER TABLE "status" ADD COLUMN "origin_id" bigint;

ALTER TABLE "custom_field" ADD COLUMN "origin_id" bigint;

CREATE INDEX "project_follows_id_idx" ON "project" ("tenant", "follows_id");
