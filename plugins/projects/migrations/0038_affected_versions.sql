CREATE TABLE "issue_affected" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "issue_id" bigint NOT NULL,
    "version_id" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "issue_affected_issue_id_fkey" FOREIGN KEY ("tenant", "issue_id") REFERENCES "issue" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "issue_affected_version_id_fkey" FOREIGN KEY ("tenant", "version_id") REFERENCES "fix_version" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "issue_affected_issue_id_version_id_key" UNIQUE ("tenant", "issue_id", "version_id")
);

CREATE INDEX "issue_affected_version_id_idx" ON "issue_affected" ("tenant", "version_id");
