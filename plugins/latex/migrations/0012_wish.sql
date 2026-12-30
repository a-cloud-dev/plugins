CREATE TABLE "wish" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project" bigint NOT NULL,
    "person" text NOT NULL,
    "at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "wish_project_fkey" FOREIGN KEY ("tenant", "project") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "wish_project_person_key" UNIQUE ("tenant", "project", "person")
);
