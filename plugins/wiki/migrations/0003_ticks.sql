CREATE TABLE "tick" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "page" bigint NOT NULL,
    "version" integer NOT NULL,
    "text" text NOT NULL,
    "is_done" boolean NOT NULL,
    "person" text NOT NULL,
    "created_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "tick_page_fkey" FOREIGN KEY ("tenant", "page") REFERENCES "wiki_page" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "tick_page_idx" ON "tick" ("tenant", "page");

ALTER TABLE "comment" ADD COLUMN "block" text;
