DELETE FROM "card";

DELETE FROM "change";

DELETE FROM "tally";

UPDATE "address_book" SET "sheets" = 0, "turn" = "turn" + 1, "floor" = "turn" + 1;

ALTER TABLE "card" DROP CONSTRAINT "card_mirror_uid_key";

DROP INDEX "card_mirror_starred_first_idx";

DROP INDEX "card_mirror_starred_last_idx";

ALTER TABLE "card" ADD COLUMN "book" bigint NOT NULL DEFAULT 0;

ALTER TABLE "card" ADD CONSTRAINT "card_book_fkey" FOREIGN KEY ("tenant", "book") REFERENCES "address_book" ("tenant", "id") ON DELETE CASCADE;

ALTER TABLE "card" ADD COLUMN "scope" bigint NOT NULL DEFAULT 0;

ALTER TABLE "card" ADD COLUMN "uri" text NOT NULL DEFAULT '';

ALTER TABLE "card" ADD COLUMN "turn" bigint NOT NULL DEFAULT 0;

ALTER TABLE "card" ADD COLUMN "private" boolean NOT NULL DEFAULT false;

ALTER TABLE "card" ADD COLUMN "size" integer NOT NULL DEFAULT 0;

ALTER TABLE "card" ADD COLUMN "data" text NOT NULL DEFAULT '';

ALTER TABLE "card" ADD COLUMN "picture_at" integer NOT NULL DEFAULT 0;

ALTER TABLE "card" ADD COLUMN "picture_size" integer NOT NULL DEFAULT 0;

ALTER TABLE "card" ADD COLUMN "changed_at" timestamptz NOT NULL DEFAULT '1970-01-01 00:00:00+00';

ALTER TABLE "card" DROP COLUMN "mirror";

ALTER TABLE "card" DROP COLUMN "round";

ALTER TABLE "card" DROP COLUMN "updated_at";

ALTER TABLE "card" ADD CONSTRAINT "card_book_uri_key" UNIQUE ("tenant", "book", "uri");

ALTER TABLE "card" ADD CONSTRAINT "card_book_uid_key" UNIQUE ("tenant", "book", "uid");

CREATE INDEX "card_book_turn_idx" ON "card" ("tenant", "book", "turn");

CREATE INDEX "card_scope_starred_first_idx" ON "card" ("tenant", "scope", "starred", "first");

CREATE INDEX "card_scope_starred_last_idx" ON "card" ("tenant", "scope", "starred", "last");

DROP INDEX "card_key_mirror_key_card_idx";

ALTER TABLE "card_key" ADD COLUMN "scope" bigint NOT NULL DEFAULT 0;

ALTER TABLE "card_key" DROP COLUMN "mirror";

CREATE INDEX "card_key_scope_key_card_idx" ON "card_key" ("tenant", "scope", "key", "card");

DROP INDEX "change_mirror_at_idx";

ALTER TABLE "change" ADD COLUMN "book" bigint NOT NULL DEFAULT 0;

CREATE INDEX "change_book_idx" ON "change" ("tenant", "book");

ALTER TABLE "change" ADD CONSTRAINT "change_book_fkey" FOREIGN KEY ("tenant", "book") REFERENCES "address_book" ("tenant", "id") ON DELETE CASCADE;

ALTER TABLE "change" ADD COLUMN "scope" bigint NOT NULL DEFAULT 0;

DROP INDEX "change_uid_idx";

CREATE INDEX "change_at_idx" ON "change" ("tenant", "at");

ALTER TABLE "change" DROP COLUMN "mirror";

CREATE INDEX "change_scope_at_idx" ON "change" ("tenant", "scope", "at");

CREATE INDEX "change_scope_uid_idx" ON "change" ("tenant", "scope", "uid");

ALTER TABLE "tally" ADD COLUMN "book" bigint NOT NULL DEFAULT 0;

CREATE INDEX "tally_book_idx" ON "tally" ("tenant", "book");

ALTER TABLE "tally" ADD CONSTRAINT "tally_book_fkey" FOREIGN KEY ("tenant", "book") REFERENCES "address_book" ("tenant", "id") ON DELETE CASCADE;

ALTER TABLE "tally" ADD COLUMN "scope" bigint NOT NULL DEFAULT 0;

ALTER TABLE "tally" DROP COLUMN "mirror";

ALTER TABLE "tally" ADD CONSTRAINT "tally_scope_kind_name_key" UNIQUE ("tenant", "scope", "kind", "name");

DROP TABLE "sheet";

DROP TABLE "mirror";

DROP TABLE "card_text";
