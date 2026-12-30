ALTER TABLE "address_book" ADD COLUMN "stalled" bigint NOT NULL DEFAULT 0;

ALTER TABLE "address_book" ADD COLUMN "address" text NOT NULL DEFAULT '';
