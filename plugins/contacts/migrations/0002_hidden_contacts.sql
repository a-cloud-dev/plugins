CREATE TABLE "hidden" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "card" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "hidden_card_fkey" FOREIGN KEY ("tenant", "card") REFERENCES "card" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "hidden_person_card_key" UNIQUE ("tenant", "person", "card")
);

CREATE INDEX "hidden_card_idx" ON "hidden" ("tenant", "card");
