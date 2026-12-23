CREATE TABLE "reaction" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "comment_id" bigint NOT NULL,
    "user_id" text NOT NULL,
    "sign" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "reaction_comment_id_fkey" FOREIGN KEY ("tenant", "comment_id") REFERENCES "comment" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "reaction_comment_id_user_id_sign_key" UNIQUE ("tenant", "comment_id", "user_id", "sign")
);

ALTER TABLE "comment" ADD COLUMN "answers_id" bigint;
