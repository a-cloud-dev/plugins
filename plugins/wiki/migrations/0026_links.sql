ALTER TABLE "shortcut" ALTER COLUMN "page" DROP NOT NULL;

ALTER TABLE "shortcut" ADD COLUMN "address" text;

ALTER TABLE "shortcut" ADD COLUMN "title" text;
