CREATE TABLE "form" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project_id" bigint NOT NULL,
    "name" text NOT NULL,
    "intro" text NOT NULL,
    "type_id" bigint NOT NULL,
    "questions" jsonb NOT NULL,
    "label" text,
    "everyone" boolean NOT NULL,
    "open" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "form_project_id_fkey" FOREIGN KEY ("tenant", "project_id") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "form_project_id_idx" ON "form" ("tenant", "project_id");

CREATE TABLE "form_entry" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "form_id" bigint NOT NULL,
    "issue_id" bigint NOT NULL,
    "user_id" text NOT NULL,
    "summary" text NOT NULL,
    "at" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "form_entry_form_id_fkey" FOREIGN KEY ("tenant", "form_id") REFERENCES "form" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "form_entry_issue_id_key" UNIQUE ("tenant", "issue_id"),
    CONSTRAINT "form_entry_issue_id_fkey" FOREIGN KEY ("tenant", "issue_id") REFERENCES "issue" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "form_entry_form_id_user_id_idx" ON "form_entry" ("tenant", "form_id", "user_id");
