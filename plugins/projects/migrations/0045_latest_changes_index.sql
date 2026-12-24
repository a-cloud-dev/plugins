CREATE INDEX "issue_project_id_updated_at_idx" ON "issue" ("tenant", "project_id", "updated_at" DESC, "id" DESC) WHERE "archived_at" IS NULL;
