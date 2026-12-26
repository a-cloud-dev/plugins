ALTER TABLE "preference" ADD COLUMN "notices" text NOT NULL DEFAULT 'main';

ALTER TABLE "snooze" DROP COLUMN "subject";

ALTER TABLE "snooze" DROP COLUMN "sender";

ALTER TABLE "snooze" DROP COLUMN "told";
