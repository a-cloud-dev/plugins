CREATE TABLE "page_excerpt" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "page" bigint NOT NULL,
    "section" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "page_excerpt_page_key" UNIQUE ("tenant", "page"),
    CONSTRAINT "page_excerpt_page_fkey" FOREIGN KEY ("tenant", "page") REFERENCES "wiki_page" ("tenant", "id") ON DELETE CASCADE
);
