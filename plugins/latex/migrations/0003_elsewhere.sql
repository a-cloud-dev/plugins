CREATE TABLE "findable" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project" bigint NOT NULL,
    "entry" bigint,
    "title" text NOT NULL,
    "changed_at" timestamptz NOT NULL,
    "pieces" integer NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "findable_project_fkey" FOREIGN KEY ("tenant", "project") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "findable_project_entry_key" UNIQUE ("tenant", "project", "entry")
);

CREATE TABLE "kept_pdf" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project" bigint NOT NULL,
    "person" text NOT NULL,
    "file" text NOT NULL,
    "name" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "kept_pdf_project_fkey" FOREIGN KEY ("tenant", "project") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "kept_pdf_project_person_key" UNIQUE ("tenant", "project", "person")
);
