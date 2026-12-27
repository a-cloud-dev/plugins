CREATE TABLE "saved_plan" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "owner_id" text NOT NULL,
    "name" text NOT NULL,
    "projects" jsonb NOT NULL,
    "created_at" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE INDEX "saved_plan_owner_id_idx" ON "saved_plan" ("tenant", "owner_id");

ALTER TABLE "plan_scenario" ADD COLUMN "plan_id" bigint;

CREATE INDEX "plan_scenario_plan_id_idx" ON "plan_scenario" ("tenant", "plan_id");

ALTER TABLE "plan_scenario" ADD CONSTRAINT "plan_scenario_plan_id_fkey" FOREIGN KEY ("tenant", "plan_id") REFERENCES "saved_plan" ("tenant", "id") ON DELETE CASCADE;
