CREATE TABLE "import_run" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project_id" bigint NOT NULL,
    "user_id" text NOT NULL,
    "name" text NOT NULL,
    "file_id" text NOT NULL,
    "part" jsonb NOT NULL,
    "language" text NOT NULL,
    "is_trusted" boolean NOT NULL,
    "open" jsonb NOT NULL,
    "state" text NOT NULL,
    "reason" text NOT NULL,
    "total" bigint NOT NULL,
    "created" bigint NOT NULL,
    "known" bigint NOT NULL,
    "failed" jsonb NOT NULL,
    "notes" jsonb NOT NULL,
    "created_at" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "import_run_project_id_fkey" FOREIGN KEY ("tenant", "project_id") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "import_run_project_id_idx" ON "import_run" ("tenant", "project_id");
