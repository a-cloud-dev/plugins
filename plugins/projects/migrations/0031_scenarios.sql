CREATE TABLE "plan_scenario" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "owner_id" text NOT NULL,
    "name" text NOT NULL,
    "projects" text NOT NULL,
    "shifts" jsonb NOT NULL,
    "changed_at" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE INDEX "plan_scenario_owner_id_idx" ON "plan_scenario" ("tenant", "owner_id");
