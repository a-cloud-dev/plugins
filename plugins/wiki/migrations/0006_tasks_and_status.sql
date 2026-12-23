CREATE TABLE "page_status" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "page" bigint NOT NULL,
    "text" text NOT NULL,
    "colour" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "page_status_page_key" UNIQUE ("tenant", "page"),
    CONSTRAINT "page_status_page_fkey" FOREIGN KEY ("tenant", "page") REFERENCES "wiki_page" ("tenant", "id") ON DELETE CASCADE
);

CREATE TABLE "task" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "page" bigint NOT NULL,
    "item" integer NOT NULL,
    "text" text NOT NULL,
    "person" text,
    "due" text,
    "is_done" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "task_page_fkey" FOREIGN KEY ("tenant", "page") REFERENCES "wiki_page" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "task_person_is_done_idx" ON "task" ("tenant", "person", "is_done");

CREATE INDEX "task_page_item_idx" ON "task" ("tenant", "page", "item");
