CREATE TABLE "searched" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "words" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "searched_person_words_key" UNIQUE ("tenant", "person", "words")
);
