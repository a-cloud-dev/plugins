CREATE TABLE "signature" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "drawing" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "signature_person_key" UNIQUE ("tenant", "person")
);
