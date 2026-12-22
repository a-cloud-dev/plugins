CREATE TABLE "former_key" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project_id" bigint NOT NULL,
    "number" bigint NOT NULL,
    "issue_id" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "former_key_project_id_fkey" FOREIGN KEY ("tenant", "project_id") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "former_key_issue_id_fkey" FOREIGN KEY ("tenant", "issue_id") REFERENCES "issue" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "former_key_project_id_number_key" UNIQUE ("tenant", "project_id", "number")
);

CREATE TABLE "vote" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "issue_id" bigint NOT NULL,
    "user_id" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "vote_issue_id_fkey" FOREIGN KEY ("tenant", "issue_id") REFERENCES "issue" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "vote_issue_id_user_id_key" UNIQUE ("tenant", "issue_id", "user_id")
);
