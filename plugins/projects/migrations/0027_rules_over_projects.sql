CREATE TABLE "rule_project" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "rule_id" bigint NOT NULL,
    "project_id" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "rule_project_rule_id_fkey" FOREIGN KEY ("tenant", "rule_id") REFERENCES "rule" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "rule_project_project_id_fkey" FOREIGN KEY ("tenant", "project_id") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "rule_project_rule_id_project_id_key" UNIQUE ("tenant", "rule_id", "project_id")
);

CREATE INDEX "rule_project_project_id_idx" ON "rule_project" ("tenant", "project_id");
