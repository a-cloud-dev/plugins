ALTER TABLE "transition" ADD COLUMN "type_id" bigint;

CREATE INDEX "transition_type_id_idx" ON "transition" ("tenant", "type_id");

ALTER TABLE "transition" ADD CONSTRAINT "transition_type_id_fkey" FOREIGN KEY ("tenant", "type_id") REFERENCES "issue_type" ("tenant", "id") ON DELETE CASCADE;

DROP INDEX "transition_pair";

CREATE UNIQUE INDEX "transition_pair" ON "transition" ("tenant", "project_id", COALESCE("type_id", 0), COALESCE("from_status_id", 0), "to_status_id");
