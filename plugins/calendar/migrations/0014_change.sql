CREATE TABLE "attached" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "key" text NOT NULL,
    "person" text NOT NULL,
    "blob" text NOT NULL,
    "name" text NOT NULL,
    "looked" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "attached_key_key" UNIQUE ("tenant", "key")
);

CREATE INDEX "attached_looked_idx" ON "attached" ("tenant", "looked");
