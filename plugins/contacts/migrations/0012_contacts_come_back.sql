ALTER TABLE "gone" ADD COLUMN "card" bigint;

CREATE INDEX "gone_book_uid_idx" ON "gone" ("tenant", "book", "uid");

ALTER TABLE "hidden" DROP CONSTRAINT "hidden_card_fkey";
