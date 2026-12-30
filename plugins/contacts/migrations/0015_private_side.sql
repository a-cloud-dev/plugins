CREATE TABLE "private_side" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "book" bigint NOT NULL,
    "ready" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "private_side_book_key" UNIQUE ("tenant", "book"),
    CONSTRAINT "private_side_book_fkey" FOREIGN KEY ("tenant", "book") REFERENCES "address_book" ("tenant", "id") ON DELETE CASCADE
);

ALTER TABLE "address_book" ADD COLUMN "noted" bigint NOT NULL DEFAULT 0;

ALTER TABLE "import" ADD COLUMN "looked" bigint NOT NULL DEFAULT 0;

ALTER TABLE "import" ADD COLUMN "fresh" bigint NOT NULL DEFAULT 0;

ALTER TABLE "import" ADD COLUMN "same" bigint NOT NULL DEFAULT 0;
