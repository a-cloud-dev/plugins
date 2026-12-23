CREATE TABLE "access_request" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "page" bigint NOT NULL,
    "person" text NOT NULL,
    "words" text NOT NULL,
    "asked_at" timestamptz NOT NULL,
    "is_open" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "access_request_page_fkey" FOREIGN KEY ("tenant", "page") REFERENCES "wiki_page" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "access_request_page_person_key" UNIQUE ("tenant", "page", "person")
);

CREATE INDEX "access_request_person_idx" ON "access_request" ("tenant", "person");
