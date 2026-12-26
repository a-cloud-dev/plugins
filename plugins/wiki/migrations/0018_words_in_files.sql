CREATE TABLE "file_text" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "blob" text NOT NULL,
    "body" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "file_text_blob_key" UNIQUE ("tenant", "blob")
);

CREATE TABLE "file_words" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "blob" text NOT NULL,
    "letter" text NOT NULL,
    "words" text NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE INDEX "file_words_blob_idx" ON "file_words" ("tenant", "blob");

CREATE INDEX "file_words_letter_idx" ON "file_words" ("tenant", "letter");
