CREATE TABLE "project" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "key" text NOT NULL,
    "name" text NOT NULL,
    "description" text NOT NULL,
    "lead_id" text,
    "color" text NOT NULL,
    "kind" text NOT NULL,
    "issue_counter" bigint NOT NULL,
    "created_by" text NOT NULL,
    "created_at" bigint NOT NULL,
    "archived_at" bigint,
    PRIMARY KEY ("tenant", "id"),
    UNIQUE ("tenant", "key"),
    CHECK ("kind" IN ('scrum', 'kanban'))
);

CREATE TABLE "project_star" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project_id" bigint NOT NULL,
    "user_id" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "project_id") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE,
    UNIQUE ("tenant", "user_id", "project_id")
);

CREATE TABLE "issue_type" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project_id" bigint NOT NULL,
    "name" text NOT NULL,
    "icon" text NOT NULL,
    "color" text NOT NULL,
    "level" integer NOT NULL,
    "position" integer NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "project_id") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE,
    CHECK ("level" IN (0, 1, 2))
);

CREATE TABLE "board" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project_id" bigint,
    "name" text NOT NULL,
    "kind" text NOT NULL,
    "query" text NOT NULL,
    "settings" jsonb NOT NULL,
    "position" integer NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "project_id") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE,
    CHECK ("kind" IN ('scrum', 'kanban'))
);

CREATE TABLE "board_column" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "board_id" bigint NOT NULL,
    "name" text NOT NULL,
    "position" integer NOT NULL,
    "wip_limit" integer,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "board_id") REFERENCES "board" ("tenant", "id") ON DELETE CASCADE,
    CHECK ("wip_limit" > 0)
);

CREATE TABLE "status" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project_id" bigint NOT NULL,
    "name" text NOT NULL,
    "category" text NOT NULL,
    "position" integer NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "project_id") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE,
    CHECK ("category" IN ('todo', 'progress', 'done'))
);

CREATE TABLE "column_status" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "column_id" bigint NOT NULL,
    "status_id" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "column_id") REFERENCES "board_column" ("tenant", "id") ON DELETE CASCADE,
    FOREIGN KEY ("tenant", "status_id") REFERENCES "status" ("tenant", "id") ON DELETE CASCADE,
    UNIQUE ("tenant", "column_id", "status_id")
);

CREATE TABLE "transition" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project_id" bigint NOT NULL,
    "name" text NOT NULL,
    "from_status_id" bigint,
    "to_status_id" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "project_id") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE,
    FOREIGN KEY ("tenant", "from_status_id") REFERENCES "status" ("tenant", "id") ON DELETE CASCADE,
    FOREIGN KEY ("tenant", "to_status_id") REFERENCES "status" ("tenant", "id") ON DELETE CASCADE
);

CREATE TABLE "component" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project_id" bigint NOT NULL,
    "name" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "project_id") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE
);

CREATE TABLE "fix_version" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project_id" bigint NOT NULL,
    "name" text NOT NULL,
    "start_date" text,
    "release_date" text,
    "description" text NOT NULL,
    "released" boolean NOT NULL,
    "archived" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "project_id") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE
);

CREATE TABLE "custom_field" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project_id" bigint NOT NULL,
    "name" text NOT NULL,
    "kind" text NOT NULL,
    "options" jsonb NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "project_id") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE
);

CREATE TABLE "sprint" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project_id" bigint NOT NULL,
    "board_id" bigint NOT NULL,
    "name" text NOT NULL,
    "goal" text NOT NULL,
    "state" text NOT NULL,
    "starts_at" bigint,
    "ends_at" bigint,
    "completed_at" bigint,
    "committed_points" double precision,
    "completed_points" double precision,
    "created_at" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "project_id") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE,
    FOREIGN KEY ("tenant", "board_id") REFERENCES "board" ("tenant", "id") ON DELETE CASCADE,
    CHECK ("state" IN ('planned', 'active', 'closed'))
);

CREATE TABLE "rule" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project_id" bigint NOT NULL,
    "name" text NOT NULL,
    "event" text NOT NULL,
    "to_status_id" bigint,
    "action" text NOT NULL,
    "argument" text NOT NULL,
    "created_by" text NOT NULL,
    "created_at" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "project_id") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE,
    FOREIGN KEY ("tenant", "to_status_id") REFERENCES "status" ("tenant", "id") ON DELETE CASCADE,
    CHECK ("event" IN ('created', 'moved')),
    CHECK ("action" IN ('assign', 'priority', 'label', 'comment'))
);

CREATE TABLE "issue" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project_id" bigint NOT NULL,
    "number" bigint NOT NULL,
    "type_id" bigint NOT NULL,
    "summary" text NOT NULL,
    "description" jsonb,
    "description_text" text NOT NULL,
    "status_id" bigint NOT NULL,
    "resolution" text,
    "priority" integer NOT NULL,
    "assignee_id" text,
    "reporter_id" text,
    "start_date" text,
    "due_date" text,
    "points" double precision,
    "original_estimate" integer,
    "remaining_estimate" integer,
    "parent_id" bigint,
    "sprint_id" bigint,
    "rank" text COLLATE "C" NOT NULL,
    "labels" jsonb NOT NULL,
    "created_at" bigint NOT NULL,
    "updated_at" bigint NOT NULL,
    "resolved_at" bigint,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "project_id") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE,
    FOREIGN KEY ("tenant", "type_id") REFERENCES "issue_type" ("tenant", "id"),
    FOREIGN KEY ("tenant", "status_id") REFERENCES "status" ("tenant", "id"),
    FOREIGN KEY ("tenant", "parent_id") REFERENCES "issue" ("tenant", "id"),
    FOREIGN KEY ("tenant", "sprint_id") REFERENCES "sprint" ("tenant", "id"),
    UNIQUE ("tenant", "project_id", "number"),
    CHECK (char_length("summary") BETWEEN 1 AND 255),
    CHECK ("priority" BETWEEN 1 AND 5),
    CHECK ("points" >= 0),
    CHECK ("original_estimate" >= 0),
    CHECK ("remaining_estimate" >= 0)
);

CREATE TABLE "issue_component" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "issue_id" bigint NOT NULL,
    "component_id" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "issue_id") REFERENCES "issue" ("tenant", "id") ON DELETE CASCADE,
    FOREIGN KEY ("tenant", "component_id") REFERENCES "component" ("tenant", "id") ON DELETE CASCADE,
    UNIQUE ("tenant", "issue_id", "component_id")
);

CREATE TABLE "issue_version" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "issue_id" bigint NOT NULL,
    "version_id" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "issue_id") REFERENCES "issue" ("tenant", "id") ON DELETE CASCADE,
    FOREIGN KEY ("tenant", "version_id") REFERENCES "fix_version" ("tenant", "id") ON DELETE CASCADE,
    UNIQUE ("tenant", "issue_id", "version_id")
);

CREATE TABLE "issue_value" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "issue_id" bigint NOT NULL,
    "field_id" bigint NOT NULL,
    "value" jsonb NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "issue_id") REFERENCES "issue" ("tenant", "id") ON DELETE CASCADE,
    FOREIGN KEY ("tenant", "field_id") REFERENCES "custom_field" ("tenant", "id") ON DELETE CASCADE,
    UNIQUE ("tenant", "issue_id", "field_id")
);

CREATE TABLE "issue_link" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "from_id" bigint NOT NULL,
    "to_id" bigint NOT NULL,
    "kind" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "from_id") REFERENCES "issue" ("tenant", "id") ON DELETE CASCADE,
    FOREIGN KEY ("tenant", "to_id") REFERENCES "issue" ("tenant", "id") ON DELETE CASCADE,
    UNIQUE ("tenant", "from_id", "to_id", "kind"),
    CHECK ("from_id" <> "to_id"),
    CHECK ("kind" IN ('blocks', 'relates', 'duplicates', 'clones'))
);

CREATE TABLE "watcher" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "issue_id" bigint NOT NULL,
    "user_id" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "issue_id") REFERENCES "issue" ("tenant", "id") ON DELETE CASCADE,
    UNIQUE ("tenant", "issue_id", "user_id")
);

CREATE TABLE "attachment" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "issue_id" bigint NOT NULL,
    "file" jsonb NOT NULL,
    "added_by" text NOT NULL,
    "created_at" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "issue_id") REFERENCES "issue" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "attachment_issue_id" ON "attachment" ("tenant", "issue_id");

CREATE TABLE "comment" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "issue_id" bigint NOT NULL,
    "author_id" text NOT NULL,
    "body" jsonb NOT NULL,
    "body_text" text NOT NULL,
    "created_at" bigint NOT NULL,
    "edited_at" bigint,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "issue_id") REFERENCES "issue" ("tenant", "id") ON DELETE CASCADE
);

CREATE TABLE "activity" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "issue_id" bigint NOT NULL,
    "actor_id" text NOT NULL,
    "at" bigint NOT NULL,
    "field" text NOT NULL,
    "old_value" text,
    "new_value" text,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "issue_id") REFERENCES "issue" ("tenant", "id") ON DELETE CASCADE
);

CREATE TABLE "status_log" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "issue_id" bigint NOT NULL,
    "status_id" bigint NOT NULL,
    "category" text NOT NULL,
    "at" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "issue_id") REFERENCES "issue" ("tenant", "id") ON DELETE CASCADE,
    FOREIGN KEY ("tenant", "status_id") REFERENCES "status" ("tenant", "id") ON DELETE CASCADE
);

CREATE TABLE "worklog" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "issue_id" bigint NOT NULL,
    "user_id" text NOT NULL,
    "minutes" integer NOT NULL,
    "worked_on" text NOT NULL,
    "note" text NOT NULL,
    "created_at" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "issue_id") REFERENCES "issue" ("tenant", "id") ON DELETE CASCADE,
    CHECK ("minutes" > 0)
);

CREATE TABLE "saved_filter" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "owner_id" text NOT NULL,
    "name" text NOT NULL,
    "query" text NOT NULL,
    "created_at" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE TABLE "issue_view" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "user_id" text NOT NULL,
    "issue_id" bigint NOT NULL,
    "viewed_at" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "issue_id") REFERENCES "issue" ("tenant", "id") ON DELETE CASCADE,
    UNIQUE ("tenant", "user_id", "issue_id")
);

CREATE TABLE "reminder" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "user_id" text NOT NULL,
    "issue_id" bigint NOT NULL,
    "due_date" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "issue_id") REFERENCES "issue" ("tenant", "id") ON DELETE CASCADE,
    UNIQUE ("tenant", "user_id", "issue_id", "due_date")
);

CREATE TABLE "gadget" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "user_id" text NOT NULL,
    "title" text NOT NULL,
    "kind" text NOT NULL,
    "query" text NOT NULL,
    "group_by" text,
    "position" integer NOT NULL,
    "created_at" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CHECK ("kind" IN ('list', 'count'))
);

CREATE UNIQUE INDEX "issue_type_name_one" ON "issue_type" ("tenant", "project_id", lower("name"));

CREATE UNIQUE INDEX "status_name_one" ON "status" ("tenant", "project_id", lower("name"));

CREATE UNIQUE INDEX "component_name_one" ON "component" ("tenant", "project_id", lower("name"));

CREATE UNIQUE INDEX "fix_version_name_one" ON "fix_version" ("tenant", "project_id", lower("name"));

CREATE UNIQUE INDEX "custom_field_name_one" ON "custom_field" ("tenant", "project_id", lower("name"));

CREATE UNIQUE INDEX "transition_pair" ON "transition" ("tenant", "project_id", COALESCE("from_status_id", 0), "to_status_id");

CREATE UNIQUE INDEX "sprint_one_active" ON "sprint" ("tenant", "board_id") WHERE "state" = 'active';

CREATE INDEX "project_star_project_id_idx" ON "project_star" ("tenant", "project_id");

CREATE INDEX "sprint_project_id_idx" ON "sprint" ("tenant", "project_id");

CREATE INDEX "rule_project_id_idx" ON "rule" ("tenant", "project_id");

CREATE INDEX "issue_project_id_rank_id_idx" ON "issue" ("tenant", "project_id", "rank", "id");

CREATE INDEX "issue_assignee_id_idx" ON "issue" ("tenant", "assignee_id");

CREATE INDEX "issue_sprint_id_idx" ON "issue" ("tenant", "sprint_id");

CREATE INDEX "issue_parent_id_idx" ON "issue" ("tenant", "parent_id");

CREATE INDEX "issue_status_id_idx" ON "issue" ("tenant", "status_id");

CREATE INDEX "issue_link_to_id_idx" ON "issue_link" ("tenant", "to_id");

CREATE INDEX "watcher_user_id_idx" ON "watcher" ("tenant", "user_id");

CREATE INDEX "comment_issue_id_idx" ON "comment" ("tenant", "issue_id");

CREATE INDEX "activity_issue_id_idx" ON "activity" ("tenant", "issue_id");

CREATE INDEX "status_log_issue_id_idx" ON "status_log" ("tenant", "issue_id");

CREATE INDEX "worklog_issue_id_idx" ON "worklog" ("tenant", "issue_id");

CREATE INDEX "saved_filter_owner_id_idx" ON "saved_filter" ("tenant", "owner_id");

CREATE INDEX "issue_view_user_id_idx" ON "issue_view" ("tenant", "user_id");

CREATE INDEX "gadget_user_id_idx" ON "gadget" ("tenant", "user_id");

CREATE INDEX "transition_project_id_idx" ON "transition" ("tenant", "project_id");

CREATE INDEX "board_column_board_id_idx" ON "board_column" ("tenant", "board_id");

CREATE INDEX "board_project_id_idx" ON "board" ("tenant", "project_id");

CREATE INDEX "column_status_status_id_idx" ON "column_status" ("tenant", "status_id");
