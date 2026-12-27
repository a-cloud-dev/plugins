CREATE TABLE "space" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "key" text NOT NULL,
    "name" text NOT NULL,
    "description" text NOT NULL,
    "emoji" text NOT NULL,
    "colour" text NOT NULL,
    "kind" text NOT NULL,
    "owner" text NOT NULL,
    "default_role" integer,
    "home_page" bigint,
    "archived_at" timestamptz,
    "created_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "space_key_key" UNIQUE ("tenant", "key")
);

CREATE INDEX "space_owner_idx" ON "space" ("tenant", "owner");

CREATE TABLE "space_mark" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "space" bigint NOT NULL,
    "person" text NOT NULL,
    "kind" text NOT NULL,
    "created_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "space_mark_space_fkey" FOREIGN KEY ("tenant", "space") REFERENCES "space" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "space_mark_space_person_kind_key" UNIQUE ("tenant", "space", "person", "kind")
);

CREATE INDEX "space_mark_person_kind_idx" ON "space_mark" ("tenant", "person", "kind");

CREATE TABLE "template" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "space" bigint NOT NULL,
    "owner" text NOT NULL,
    "title" text NOT NULL,
    "emoji" text NOT NULL,
    "description" text NOT NULL,
    "doc" jsonb NOT NULL,
    "created_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "template_space_fkey" FOREIGN KEY ("tenant", "space") REFERENCES "space" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "template_space_idx" ON "template" ("tenant", "space");

CREATE TABLE "wiki_page" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "space" bigint NOT NULL,
    "parent" bigint,
    "position" bigint NOT NULL,
    "title" text NOT NULL,
    "emoji" text NOT NULL,
    "cover" text NOT NULL,
    "owner" text NOT NULL,
    "state" text NOT NULL,
    "state_at" timestamptz,
    "published" integer,
    "excerpt" text NOT NULL,
    "editor" text,
    "edited_at" timestamptz,
    "created_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "wiki_page_space_fkey" FOREIGN KEY ("tenant", "space") REFERENCES "space" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "wiki_page_parent_fkey" FOREIGN KEY ("tenant", "parent") REFERENCES "wiki_page" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "wiki_page_parent_idx" ON "wiki_page" ("tenant", "parent");

CREATE INDEX "wiki_page_space_parent_position_idx" ON "wiki_page" ("tenant", "space", "parent", "position");

CREATE INDEX "wiki_page_state_edited_at_idx" ON "wiki_page" ("tenant", "state", "edited_at");

CREATE INDEX "wiki_page_owner_state_idx" ON "wiki_page" ("tenant", "owner", "state");

CREATE TABLE "attachment" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "page" bigint NOT NULL,
    "owner" text NOT NULL,
    "name" text NOT NULL,
    "media_type" text NOT NULL,
    "size" bigint NOT NULL,
    "blob" text NOT NULL,
    "created_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "attachment_page_fkey" FOREIGN KEY ("tenant", "page") REFERENCES "wiki_page" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "attachment_page_idx" ON "attachment" ("tenant", "page");

CREATE INDEX "attachment_blob_idx" ON "attachment" ("tenant", "blob");

CREATE TABLE "comment" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "page" bigint NOT NULL,
    "parent" bigint,
    "author" text NOT NULL,
    "body" jsonb NOT NULL,
    "quote" text,
    "resolved_at" timestamptz,
    "resolved_by" text,
    "created_at" timestamptz NOT NULL,
    "edited_at" timestamptz,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "comment_page_fkey" FOREIGN KEY ("tenant", "page") REFERENCES "wiki_page" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "comment_parent_fkey" FOREIGN KEY ("tenant", "parent") REFERENCES "comment" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "comment_page_idx" ON "comment" ("tenant", "page");

CREATE INDEX "comment_parent_idx" ON "comment" ("tenant", "parent");

CREATE TABLE "draft" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "page" bigint NOT NULL,
    "person" text NOT NULL,
    "title" text NOT NULL,
    "doc" jsonb NOT NULL,
    "base_number" integer NOT NULL,
    "updated_at" timestamptz NOT NULL,
    "publish_at" timestamptz,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "draft_page_fkey" FOREIGN KEY ("tenant", "page") REFERENCES "wiki_page" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "draft_page_person_key" UNIQUE ("tenant", "page", "person")
);

CREATE INDEX "draft_person_idx" ON "draft" ("tenant", "person");

CREATE TABLE "page_label" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "page" bigint NOT NULL,
    "label" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "page_label_page_fkey" FOREIGN KEY ("tenant", "page") REFERENCES "wiki_page" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "page_label_page_label_key" UNIQUE ("tenant", "page", "label")
);

CREATE INDEX "page_label_label_idx" ON "page_label" ("tenant", "label");

CREATE TABLE "page_link" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "source" bigint NOT NULL,
    "target" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "page_link_source_fkey" FOREIGN KEY ("tenant", "source") REFERENCES "wiki_page" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "page_link_target_fkey" FOREIGN KEY ("tenant", "target") REFERENCES "wiki_page" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "page_link_source_target_key" UNIQUE ("tenant", "source", "target")
);

CREATE INDEX "page_link_target_idx" ON "page_link" ("tenant", "target");

CREATE TABLE "page_mark" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "page" bigint NOT NULL,
    "person" text NOT NULL,
    "kind" text NOT NULL,
    "created_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "page_mark_page_fkey" FOREIGN KEY ("tenant", "page") REFERENCES "wiki_page" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "page_mark_page_person_kind_key" UNIQUE ("tenant", "page", "person", "kind")
);

CREATE INDEX "page_mark_person_kind_idx" ON "page_mark" ("tenant", "person", "kind");

CREATE TABLE "page_text" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "page" bigint NOT NULL,
    "body" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "page_text_page_key" UNIQUE ("tenant", "page"),
    CONSTRAINT "page_text_page_fkey" FOREIGN KEY ("tenant", "page") REFERENCES "wiki_page" ("tenant", "id") ON DELETE CASCADE
);

CREATE TABLE "page_version" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "page" bigint NOT NULL,
    "number" integer NOT NULL,
    "title" text NOT NULL,
    "doc" jsonb NOT NULL,
    "author" text NOT NULL,
    "created_at" timestamptz NOT NULL,
    "summary" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "page_version_page_fkey" FOREIGN KEY ("tenant", "page") REFERENCES "wiki_page" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "page_version_page_number_key" UNIQUE ("tenant", "page", "number")
);

CREATE TABLE "page_words" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "page" bigint NOT NULL,
    "letter" text NOT NULL,
    "titled" boolean NOT NULL,
    "words" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "page_words_page_fkey" FOREIGN KEY ("tenant", "page") REFERENCES "wiki_page" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "page_words_page_letter_titled_key" UNIQUE ("tenant", "page", "letter", "titled")
);

CREATE INDEX "page_words_letter_idx" ON "page_words" ("tenant", "letter");

CREATE TABLE "reaction" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "page" bigint NOT NULL,
    "person" text NOT NULL,
    "emoji" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "reaction_page_fkey" FOREIGN KEY ("tenant", "page") REFERENCES "wiki_page" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "reaction_page_person_emoji_key" UNIQUE ("tenant", "page", "person", "emoji")
);

CREATE TABLE "restriction" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "page" bigint NOT NULL,
    "kind" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "restriction_page_fkey" FOREIGN KEY ("tenant", "page") REFERENCES "wiki_page" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "restriction_page_kind_key" UNIQUE ("tenant", "page", "kind")
);

CREATE TABLE "guard" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "page" bigint NOT NULL,
    "restriction" bigint NOT NULL,
    "kind" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "guard_page_fkey" FOREIGN KEY ("tenant", "page") REFERENCES "wiki_page" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "guard_restriction_fkey" FOREIGN KEY ("tenant", "restriction") REFERENCES "restriction" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "guard_page_restriction_key" UNIQUE ("tenant", "page", "restriction")
);

CREATE INDEX "guard_restriction_idx" ON "guard" ("tenant", "restriction");

CREATE TABLE "restriction_member" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "restriction" bigint NOT NULL,
    "grantee_kind" text NOT NULL,
    "grantee" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "restriction_member_restriction_fkey" FOREIGN KEY ("tenant", "restriction") REFERENCES "restriction" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "restriction_member_restriction_idx" ON "restriction_member" ("tenant", "restriction");

CREATE TABLE "visit" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "page" bigint NOT NULL,
    "person" text NOT NULL,
    "visited_at" timestamptz NOT NULL,
    "visits" integer NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "visit_page_fkey" FOREIGN KEY ("tenant", "page") REFERENCES "wiki_page" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "visit_page_person_key" UNIQUE ("tenant", "page", "person")
);

CREATE INDEX "visit_person_visited_at_idx" ON "visit" ("tenant", "person", "visited_at");
