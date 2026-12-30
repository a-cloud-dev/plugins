ALTER TABLE "entry" ADD COLUMN "linked" text;

CREATE INDEX "entry_linked_idx" ON "entry" ("tenant", "linked");
