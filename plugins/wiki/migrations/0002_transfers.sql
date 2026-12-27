CREATE TABLE "transfer" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "space" bigint NOT NULL,
    "person" text NOT NULL,
    "name" text NOT NULL,
    "language" text NOT NULL,
    "kind" text NOT NULL,
    "form" text NOT NULL,
    "title" text NOT NULL,
    "state" text NOT NULL,
    "total" integer NOT NULL,
    "done" integer NOT NULL,
    "tries" integer NOT NULL,
    "work" jsonb NOT NULL,
    "problems" jsonb NOT NULL,
    "created_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "transfer_space_fkey" FOREIGN KEY ("tenant", "space") REFERENCES "space" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "transfer_space_person_idx" ON "transfer" ("tenant", "space", "person");

CREATE TABLE "transfer_item" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "transfer" bigint NOT NULL,
    "place" text NOT NULL,
    "parent" text,
    "position" integer NOT NULL,
    "title" text NOT NULL,
    "emoji" text NOT NULL,
    "source" text NOT NULL,
    "more" jsonb NOT NULL,
    "page" bigint,
    "is_done" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "transfer_item_transfer_fkey" FOREIGN KEY ("tenant", "transfer") REFERENCES "transfer" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "transfer_item_page_fkey" FOREIGN KEY ("tenant", "page") REFERENCES "wiki_page" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "transfer_item_transfer_place_key" UNIQUE ("tenant", "transfer", "place")
);

CREATE INDEX "transfer_item_page_idx" ON "transfer_item" ("tenant", "page");

CREATE INDEX "transfer_item_transfer_title_idx" ON "transfer_item" ("tenant", "transfer", "title");

CREATE INDEX "transfer_item_transfer_is_done_position_idx" ON "transfer_item" ("tenant", "transfer", "is_done", "position");
