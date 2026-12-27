CREATE TABLE "comment_reaction" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "comment" bigint NOT NULL,
    "person" text NOT NULL,
    "emoji" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "comment_reaction_comment_fkey" FOREIGN KEY ("tenant", "comment") REFERENCES "comment" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "comment_reaction_comment_person_emoji_key" UNIQUE ("tenant", "comment", "person", "emoji")
);

CREATE INDEX "comment_reaction_person_idx" ON "comment_reaction" ("tenant", "person");
