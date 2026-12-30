ALTER TABLE "searched" ADD COLUMN "crowded" boolean NOT NULL DEFAULT false;

UPDATE "searched" SET "settled" = false, "takes" = true, "tried" = NULL, "refused" = NULL, "crowded" = NOT "open";
