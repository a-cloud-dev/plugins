CREATE TABLE "team" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "name" text NOT NULL,
    "people" jsonb NOT NULL,
    "pace" double precision,
    "owner_id" text,
    "created_at" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "team_name_key" UNIQUE ("tenant", "name")
);

ALTER TABLE "issue" ADD COLUMN "team_id" bigint;

CREATE INDEX "issue_team_id_idx" ON "issue" ("tenant", "team_id");

ALTER TABLE "issue" ADD CONSTRAINT "issue_team_id_fkey" FOREIGN KEY ("tenant", "team_id") REFERENCES "team" ("tenant", "id");
