CREATE TABLE "inherited" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "owner" text NOT NULL,
    "person" text NOT NULL,
    "address" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "inherited_owner_key" UNIQUE ("tenant", "owner")
);

CREATE INDEX "inherited_person_idx" ON "inherited" ("tenant", "person");
