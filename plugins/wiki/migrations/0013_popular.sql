CREATE INDEX "comment_created_at_idx" ON "comment" ("tenant", "created_at");

ALTER TABLE "reaction" ADD COLUMN "created_at" timestamptz;

CREATE INDEX "reaction_created_at_idx" ON "reaction" ("tenant", "created_at");

DROP INDEX "visit_visited_at_idx";
