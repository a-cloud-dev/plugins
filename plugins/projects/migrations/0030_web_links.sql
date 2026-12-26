CREATE TABLE "web_link" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "issue_id" bigint,
    "version_id" bigint,
    "project_id" bigint,
    "title" text NOT NULL,
    "url" text NOT NULL,
    "created_by" text NOT NULL,
    "created_at" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "web_link_issue_id_fkey" FOREIGN KEY ("tenant", "issue_id") REFERENCES "issue" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "web_link_version_id_fkey" FOREIGN KEY ("tenant", "version_id") REFERENCES "fix_version" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "web_link_project_id_fkey" FOREIGN KEY ("tenant", "project_id") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "web_link_issue_id_idx" ON "web_link" ("tenant", "issue_id");

CREATE INDEX "web_link_version_id_idx" ON "web_link" ("tenant", "version_id");

CREATE INDEX "web_link_project_id_idx" ON "web_link" ("tenant", "project_id");
