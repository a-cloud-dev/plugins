ALTER TABLE "comment" ADD COLUMN "deleted_at" timestamptz;

CREATE INDEX "comment_deleted_at_idx" ON "comment" ("tenant", "deleted_at");

ALTER TABLE "comment" ADD COLUMN "deleted_by" text;
