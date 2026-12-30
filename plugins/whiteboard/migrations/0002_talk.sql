CREATE TABLE "remark" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "file" text NOT NULL,
    "parent" bigint,
    "author" text NOT NULL,
    "body" jsonb NOT NULL,
    "spot" jsonb NOT NULL,
    "created_at" timestamptz NOT NULL,
    "edited_at" timestamptz,
    "done_at" timestamptz,
    "deleted_at" timestamptz,
    "deleted_by" text,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "remark_parent_fkey" FOREIGN KEY ("tenant", "parent") REFERENCES "remark" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "remark_parent_idx" ON "remark" ("tenant", "parent");

CREATE INDEX "remark_deleted_at_idx" ON "remark" ("tenant", "deleted_at");

CREATE INDEX "remark_file_created_at_idx" ON "remark" ("tenant", "file", "created_at");

CREATE TABLE "reaction" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "remark" bigint NOT NULL,
    "person" text NOT NULL,
    "sign" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "reaction_remark_fkey" FOREIGN KEY ("tenant", "remark") REFERENCES "remark" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "reaction_remark_person_sign_key" UNIQUE ("tenant", "remark", "person", "sign")
);

CREATE INDEX "reaction_person_idx" ON "reaction" ("tenant", "person");
