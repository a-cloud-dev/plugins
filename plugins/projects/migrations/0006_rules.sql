CREATE TABLE "rule_log" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project_id" bigint NOT NULL,
    "rule_id" bigint NOT NULL,
    "issue_id" bigint NOT NULL,
    "at" bigint NOT NULL,
    "outcome" text NOT NULL,
    "detail" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "rule_log_rule_id_fkey" FOREIGN KEY ("tenant", "rule_id") REFERENCES "rule" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "rule_log_issue_id_fkey" FOREIGN KEY ("tenant", "issue_id") REFERENCES "issue" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "rule_log_project_id_at_idx" ON "rule_log" ("tenant", "project_id", "at");

ALTER TABLE "rule" ADD COLUMN "enabled" boolean NOT NULL DEFAULT false;

ALTER TABLE "rule" ADD COLUMN "field" text;

ALTER TABLE "rule" ADD COLUMN "query" text NOT NULL DEFAULT '';

ALTER TABLE "rule" ADD COLUMN "steps" jsonb NOT NULL DEFAULT '{}'::jsonb;

UPDATE "rule" SET "enabled" = true, "steps" = jsonb_build_array(jsonb_build_object(
    'scope', 'issue', 'query', '', 'otherwise', false,
    'actions', jsonb_build_array(jsonb_build_object('kind', "action", 'argument', "argument"))));

ALTER TABLE "rule" DROP COLUMN "action";

ALTER TABLE "rule" DROP COLUMN "argument";

ALTER TABLE "rule" DROP CONSTRAINT "rule_event_check";

ALTER TABLE "rule" ADD CONSTRAINT "rule_event_check"
    CHECK ("event" IN ('created', 'moved', 'edited', 'commented', 'daily'));
