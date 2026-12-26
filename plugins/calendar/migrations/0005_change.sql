CREATE TABLE "signer" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "key" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "signer_person_key" UNIQUE ("tenant", "person")
);

CREATE TABLE "trusted" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "uid" text NOT NULL,
    "proof" text NOT NULL,
    "sender" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "trusted_person_uid_key" UNIQUE ("tenant", "person", "uid")
);
