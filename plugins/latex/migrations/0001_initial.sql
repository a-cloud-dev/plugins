CREATE TABLE "project" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "title" text NOT NULL,
    "main" text NOT NULL,
    "program" text NOT NULL,
    "language" text NOT NULL,
    "owner" text NOT NULL,
    "created_at" timestamptz NOT NULL,
    "changed_at" timestamptz NOT NULL,
    "changed_by" text NOT NULL,
    "trashed_at" timestamptz,
    "saved" bigint NOT NULL,
    "writers" jsonb NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE INDEX "project_owner_idx" ON "project" ("tenant", "owner");

CREATE INDEX "project_trashed_at_changed_at_idx" ON "project" ("tenant", "trashed_at", "changed_at");

CREATE TABLE "content" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project" bigint NOT NULL,
    "digest" text NOT NULL,
    "body" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "content_project_fkey" FOREIGN KEY ("tenant", "project") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "content_project_digest_key" UNIQUE ("tenant", "project", "digest")
);

CREATE TABLE "entry" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project" bigint NOT NULL,
    "path" text NOT NULL,
    "kind" text NOT NULL,
    "body" text NOT NULL,
    "blob" text,
    "media_type" text NOT NULL,
    "size" bigint NOT NULL,
    "changed_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "entry_project_fkey" FOREIGN KEY ("tenant", "project") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "entry_project_path_key" UNIQUE ("tenant", "project", "path")
);

CREATE TABLE "remark" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project" bigint NOT NULL,
    "entry" bigint NOT NULL,
    "parent" bigint,
    "kind" text NOT NULL,
    "author" text NOT NULL,
    "body" text NOT NULL,
    "put" text NOT NULL,
    "quote" text NOT NULL,
    "from_at" integer NOT NULL,
    "to_at" integer NOT NULL,
    "state" text NOT NULL,
    "closed_by" text,
    "created_at" timestamptz NOT NULL,
    "changed_at" timestamptz,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "remark_project_fkey" FOREIGN KEY ("tenant", "project") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "remark_entry_fkey" FOREIGN KEY ("tenant", "entry") REFERENCES "entry" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "remark_parent_fkey" FOREIGN KEY ("tenant", "parent") REFERENCES "remark" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "remark_entry_idx" ON "remark" ("tenant", "entry");

CREATE INDEX "remark_parent_idx" ON "remark" ("tenant", "parent");

CREATE INDEX "remark_project_state_idx" ON "remark" ("tenant", "project", "state");

CREATE TABLE "shelf" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "project" bigint NOT NULL,
    "starred" boolean NOT NULL,
    "opened_at" timestamptz,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "shelf_project_fkey" FOREIGN KEY ("tenant", "project") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "shelf_person_project_key" UNIQUE ("tenant", "person", "project")
);

CREATE TABLE "version" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project" bigint NOT NULL,
    "number" integer NOT NULL,
    "label" text NOT NULL,
    "reason" text NOT NULL,
    "people" jsonb NOT NULL,
    "made_at" timestamptz NOT NULL,
    "main" text NOT NULL,
    "program" text NOT NULL,
    "kept" jsonb NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "version_project_fkey" FOREIGN KEY ("tenant", "project") REFERENCES "project" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "version_project_number_key" UNIQUE ("tenant", "project", "number")
);
