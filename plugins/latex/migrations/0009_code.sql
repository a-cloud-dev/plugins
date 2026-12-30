CREATE TABLE "mirror" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project" bigint NOT NULL,
    "kind" text NOT NULL,
    "page" text NOT NULL,
    "branch" text NOT NULL,
    "head" text NOT NULL,
    "at" timestamptz,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "mirror_project_key" UNIQUE ("tenant", "project"),
    CONSTRAINT "mirror_project_fkey" FOREIGN KEY ("tenant", "project") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE
);

CREATE TABLE "mirrored" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project" bigint NOT NULL,
    "path" text NOT NULL,
    "theirs" text NOT NULL,
    "ours" text NOT NULL,
    "content" bigint,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "mirrored_project_fkey" FOREIGN KEY ("tenant", "project") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "mirrored_project_path_key" UNIQUE ("tenant", "project", "path")
);
