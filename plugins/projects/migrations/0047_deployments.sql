CREATE TABLE "code_delivery" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project_id" bigint NOT NULL,
    "place" text NOT NULL,
    "hash" text NOT NULL,
    "at" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "code_delivery_project_id_fkey" FOREIGN KEY ("tenant", "project_id") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "code_delivery_project_id_place_hash_key" UNIQUE ("tenant", "project_id", "place", "hash")
);

CREATE TABLE "code_step" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project_id" bigint NOT NULL,
    "repository" text NOT NULL,
    "hash" text NOT NULL,
    "parent" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "code_step_project_id_fkey" FOREIGN KEY ("tenant", "project_id") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "code_step_project_id_repository_hash_parent_key" UNIQUE ("tenant", "project_id", "repository", "hash", "parent")
);
