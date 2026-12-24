CREATE TABLE "mailbox" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "token" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "mailbox_person_key" UNIQUE ("tenant", "person")
);

ALTER TABLE "undo" ADD COLUMN "mails" jsonb NOT NULL DEFAULT '[]'::jsonb;
