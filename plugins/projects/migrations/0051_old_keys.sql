ALTER TABLE "issue" ADD COLUMN "old_key" text;

CREATE INDEX "issue_old_key_idx" ON "issue" ("tenant", "old_key");
