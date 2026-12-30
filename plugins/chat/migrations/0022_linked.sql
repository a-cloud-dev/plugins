ALTER TABLE "said" ADD COLUMN "node" text;

CREATE INDEX "said_node_idx" ON "said" ("tenant", "node");
