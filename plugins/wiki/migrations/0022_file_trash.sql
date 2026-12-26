ALTER TABLE "attachment" ADD COLUMN "deleted_at" timestamptz;

CREATE INDEX "attachment_deleted_at_idx" ON "attachment" ("tenant", "deleted_at");
