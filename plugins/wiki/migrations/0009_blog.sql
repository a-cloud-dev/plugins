ALTER TABLE "wiki_page" ADD COLUMN "is_post" boolean NOT NULL DEFAULT false;

ALTER TABLE "wiki_page" ADD COLUMN "posted_at" timestamptz;

CREATE INDEX "wiki_page_space_is_post_posted_at_idx" ON "wiki_page" ("tenant", "space", "is_post", "posted_at");
