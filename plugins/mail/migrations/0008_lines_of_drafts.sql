ALTER TABLE "writing" ADD COLUMN "line" text NOT NULL DEFAULT '';

CREATE INDEX "writing_line_idx" ON "writing" ("tenant", "line");
