CREATE TABLE "code_item" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "issue_id" bigint NOT NULL,
    "kind" text NOT NULL,
    "reference" text NOT NULL,
    "title" text NOT NULL,
    "url" text NOT NULL,
    "state" text NOT NULL,
    "author" text NOT NULL,
    "at" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "code_item_issue_id_fkey" FOREIGN KEY ("tenant", "issue_id") REFERENCES "issue" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "code_item_issue_id_kind_reference_key" UNIQUE ("tenant", "issue_id", "kind", "reference")
);

CREATE INDEX "code_item_reference_idx" ON "code_item" ("tenant", "reference");

CREATE TABLE "code_source" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project_id" bigint NOT NULL,
    "kind" text NOT NULL,
    "repository" text NOT NULL,
    "opened_at" bigint NOT NULL,
    "heard_at" bigint,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "code_source_project_id_fkey" FOREIGN KEY ("tenant", "project_id") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "code_source_project_id_kind_key" UNIQUE ("tenant", "project_id", "kind")
);

ALTER TABLE "rule" DROP CONSTRAINT "rule_event_check";

ALTER TABLE "rule" ADD CONSTRAINT "rule_event_check" CHECK ("event" IN
    ('created', 'moved', 'edited', 'commented', 'sprintStarted', 'sprintCompleted', 'released', 'daily',
     'branched', 'committed', 'pullOpened', 'pullMerged', 'pullClosed', 'buildPassed', 'buildFailed', 'deployed'));
