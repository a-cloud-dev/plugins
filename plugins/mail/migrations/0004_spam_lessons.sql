CREATE TABLE "lesson" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "message" text NOT NULL,
    "address" text NOT NULL,
    "words" text NOT NULL,
    "spam" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "lesson_person_message_key" UNIQUE ("tenant", "person", "message")
);
