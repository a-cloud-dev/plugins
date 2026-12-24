CREATE INDEX "issue_due_date_idx" ON "issue" ("tenant", "due_date" COLLATE "C") WHERE "due_date" IS NOT NULL AND "archived_at" IS NULL;
