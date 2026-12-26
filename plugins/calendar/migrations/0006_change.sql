CREATE TABLE "invited" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "address" text NOT NULL,
    "name" text NOT NULL,
    "at" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "invited_person_address_key" UNIQUE ("tenant", "person", "address")
);

DROP TABLE "mailbox";
