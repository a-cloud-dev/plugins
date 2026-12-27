CREATE TABLE "project_person" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project_id" bigint NOT NULL,
    "user_id" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "project_person_project_id_fkey" FOREIGN KEY ("tenant", "project_id") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "project_person_project_id_user_id_key" UNIQUE ("tenant", "project_id", "user_id")
);
