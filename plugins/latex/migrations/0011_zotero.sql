CREATE TABLE "library" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project" bigint NOT NULL,
    "source" text NOT NULL,
    "name" text NOT NULL,
    "at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "library_project_key" UNIQUE ("tenant", "project"),
    CONSTRAINT "library_project_fkey" FOREIGN KEY ("tenant", "project") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE
);
