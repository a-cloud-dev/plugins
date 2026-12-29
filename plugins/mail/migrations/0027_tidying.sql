CREATE TABLE "wish" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "mailbox" bigint NOT NULL,
    "letter" bigint NOT NULL,
    "kind" text NOT NULL,
    "value" bigint NOT NULL,
    "known" bigint NOT NULL,
    "via" bigint NOT NULL,
    "origins" text NOT NULL,
    "heir" bigint NOT NULL,
    "version" bigint NOT NULL,
    "open" boolean NOT NULL,
    "tries" integer NOT NULL,
    "due_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "wish_mailbox_fkey" FOREIGN KEY ("tenant", "mailbox") REFERENCES "connected" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "wish_mailbox_letter_kind_key" UNIQUE ("tenant", "mailbox", "letter", "kind")
);

CREATE INDEX "wish_heir_idx" ON "wish" ("tenant", "heir");

CREATE INDEX "wish_mailbox_due_at_idx" ON "wish" ("tenant", "mailbox", "due_at");
