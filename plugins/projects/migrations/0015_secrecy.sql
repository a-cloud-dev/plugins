CREATE TABLE "security_level" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project_id" bigint NOT NULL,
    "name" text NOT NULL,
    "least" integer,
    "people" jsonb NOT NULL,
    "standard" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "security_level_project_id_fkey" FOREIGN KEY ("tenant", "project_id") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "security_level_project_id_name_key" UNIQUE ("tenant", "project_id", "name")
);

ALTER TABLE "issue" ADD COLUMN "security_id" bigint;

CREATE INDEX "issue_security_id_idx" ON "issue" ("tenant", "security_id");

ALTER TABLE "issue" ADD CONSTRAINT "issue_security_id_fkey" FOREIGN KEY ("tenant", "security_id") REFERENCES "security_level" ("tenant", "id");
