CREATE TABLE "visit" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "mailbox" bigint NOT NULL,
    "round" bigint NOT NULL,
    "person" text NOT NULL,
    "server" text NOT NULL,
    "until" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "visit_mailbox_round_key" UNIQUE ("tenant", "mailbox", "round")
);
