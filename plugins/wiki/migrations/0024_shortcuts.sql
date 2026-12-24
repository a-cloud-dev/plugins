CREATE TABLE "shortcut" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "space" bigint NOT NULL,
    "page" bigint NOT NULL,
    "position" integer NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "shortcut_space_fkey" FOREIGN KEY ("tenant", "space") REFERENCES "space" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "shortcut_page_fkey" FOREIGN KEY ("tenant", "page") REFERENCES "wiki_page" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "shortcut_space_page_key" UNIQUE ("tenant", "space", "page")
);

CREATE INDEX "shortcut_page_idx" ON "shortcut" ("tenant", "page");
