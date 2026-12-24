CREATE TABLE "address_book" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "owner" text NOT NULL,
    "uri" text NOT NULL,
    "name" text NOT NULL,
    "description" text NOT NULL,
    "colour" text NOT NULL,
    "usual" boolean NOT NULL,
    "turn" bigint NOT NULL,
    "floor" bigint NOT NULL,
    "sheets" bigint NOT NULL,
    "made_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "address_book_owner_uri_key" UNIQUE ("tenant", "owner", "uri")
);

CREATE TABLE "gone" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "book" bigint NOT NULL,
    "uri" text NOT NULL,
    "uid" text NOT NULL,
    "turn" bigint NOT NULL,
    "at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "gone_book_fkey" FOREIGN KEY ("tenant", "book") REFERENCES "address_book" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "gone_at_idx" ON "gone" ("tenant", "at");

CREATE INDEX "gone_book_turn_idx" ON "gone" ("tenant", "book", "turn");

CREATE TABLE "sheet" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "book" bigint NOT NULL,
    "uri" text NOT NULL,
    "uid" text NOT NULL,
    "etag" text NOT NULL,
    "private" boolean NOT NULL,
    "size" integer NOT NULL,
    "data" text NOT NULL,
    "turn" bigint NOT NULL,
    "changed_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "sheet_book_fkey" FOREIGN KEY ("tenant", "book") REFERENCES "address_book" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "sheet_book_uri_key" UNIQUE ("tenant", "book", "uri"),
    CONSTRAINT "sheet_book_uid_key" UNIQUE ("tenant", "book", "uid")
);

CREATE INDEX "sheet_book_turn_idx" ON "sheet" ("tenant", "book", "turn");
