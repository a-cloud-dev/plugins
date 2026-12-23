CREATE TABLE "goal" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "name" text NOT NULL,
    "description" text NOT NULL,
    "state" text NOT NULL,
    "owner_id" text,
    "due_date" text,
    "created_by" text NOT NULL,
    "created_at" bigint NOT NULL,
    "updated_at" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE TABLE "goal_note" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "goal_id" bigint NOT NULL,
    "user_id" text NOT NULL,
    "at" bigint NOT NULL,
    "state" text NOT NULL,
    "note" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "goal_note_goal_id_fkey" FOREIGN KEY ("tenant", "goal_id") REFERENCES "goal" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "goal_note_goal_id_idx" ON "goal_note" ("tenant", "goal_id");

CREATE TABLE "goal_work" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "goal_id" bigint NOT NULL,
    "issue_id" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "goal_work_goal_id_fkey" FOREIGN KEY ("tenant", "goal_id") REFERENCES "goal" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "goal_work_issue_id_fkey" FOREIGN KEY ("tenant", "issue_id") REFERENCES "issue" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "goal_work_goal_id_issue_id_key" UNIQUE ("tenant", "goal_id", "issue_id")
);

CREATE INDEX "goal_work_issue_id_idx" ON "goal_work" ("tenant", "issue_id");

CREATE INDEX "worklog_worked_on_idx" ON "worklog" ("tenant", "worked_on");
