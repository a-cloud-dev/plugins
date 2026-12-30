CREATE TABLE "form" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "owner" text NOT NULL,
    "title" text NOT NULL,
    "head" jsonb NOT NULL,
    "paper" jsonb NOT NULL,
    "retired" jsonb NOT NULL,
    "rules" jsonb NOT NULL,
    "state" text NOT NULL,
    "wide" boolean NOT NULL,
    "rev" bigint NOT NULL,
    "created_at" timestamptz NOT NULL,
    "edited_at" timestamptz NOT NULL,
    "deleted_at" timestamptz,
    PRIMARY KEY ("tenant", "id")
);

CREATE INDEX "form_owner_idx" ON "form" ("tenant", "owner");

CREATE TABLE "picture" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "form" bigint NOT NULL,
    "blob" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "picture_form_fkey" FOREIGN KEY ("tenant", "form") REFERENCES "form" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "picture_form_idx" ON "picture" ("tenant", "form");

CREATE INDEX "picture_blob_idx" ON "picture" ("tenant", "blob");
