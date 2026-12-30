CREATE TABLE "brand" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "owner" text NOT NULL,
    "name" text NOT NULL,
    "colour" text NOT NULL,
    "logo" text,
    "picture" text,
    "closing" text NOT NULL,
    "standard" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE INDEX "brand_owner_idx" ON "brand" ("tenant", "owner");

CREATE TABLE "form" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "owner" text NOT NULL,
    "title" text NOT NULL,
    "head" jsonb NOT NULL,
    "paper" jsonb NOT NULL,
    "retired" jsonb NOT NULL,
    "rules" jsonb NOT NULL,
    "brand" bigint,
    "state" text NOT NULL,
    "wide" boolean NOT NULL,
    "rev" bigint NOT NULL,
    "news" bigint NOT NULL,
    "created_at" timestamptz NOT NULL,
    "edited_at" timestamptz NOT NULL,
    "deleted_at" timestamptz,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "form_brand_fkey" FOREIGN KEY ("tenant", "brand") REFERENCES "brand" ("tenant", "id")
);

CREATE INDEX "form_owner_idx" ON "form" ("tenant", "owner");

CREATE INDEX "form_brand_idx" ON "form" ("tenant", "brand");

CREATE TABLE "answer" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "form" bigint NOT NULL,
    "code" text NOT NULL,
    "person" text,
    "sent_at" timestamptz,
    "changed_at" timestamptz,
    "given" jsonb NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "answer_form_fkey" FOREIGN KEY ("tenant", "form") REFERENCES "form" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "answer_form_idx" ON "answer" ("tenant", "form");

CREATE INDEX "answer_code_idx" ON "answer" ("tenant", "code");

CREATE INDEX "answer_person_idx" ON "answer" ("tenant", "person");

CREATE TABLE "answer_file" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "answer" bigint NOT NULL,
    "item" text NOT NULL,
    "name" text NOT NULL,
    "blob" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "answer_file_answer_fkey" FOREIGN KEY ("tenant", "answer") REFERENCES "answer" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "answer_file_answer_idx" ON "answer_file" ("tenant", "answer");

CREATE TABLE "crowd" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "form" bigint NOT NULL,
    "people" jsonb NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "crowd_form_fkey" FOREIGN KEY ("tenant", "form") REFERENCES "form" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "crowd_form_idx" ON "crowd" ("tenant", "form");

CREATE TABLE "follower" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "form" bigint NOT NULL,
    "person" text NOT NULL,
    "tell" text NOT NULL,
    "told" bigint NOT NULL,
    "folder" text,
    "file" text,
    "files" boolean NOT NULL,
    "news" bigint NOT NULL,
    "rev" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "follower_form_fkey" FOREIGN KEY ("tenant", "form") REFERENCES "form" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "follower_form_idx" ON "follower" ("tenant", "form");

CREATE INDEX "follower_person_idx" ON "follower" ("tenant", "person");

CREATE TABLE "copied" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "follower" bigint NOT NULL,
    "file" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "copied_follower_fkey" FOREIGN KEY ("tenant", "follower") REFERENCES "follower" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "copied_file_fkey" FOREIGN KEY ("tenant", "file") REFERENCES "answer_file" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "copied_follower_idx" ON "copied" ("tenant", "follower");

CREATE INDEX "copied_file_idx" ON "copied" ("tenant", "file");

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
