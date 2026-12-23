CREATE TABLE "quiet" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "user_id" text NOT NULL,
    "kind" text,
    "project_id" bigint,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "quiet_project_id_fkey" FOREIGN KEY ("tenant", "project_id") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "quiet_user_id_idx" ON "quiet" ("tenant", "user_id");
