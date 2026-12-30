ALTER TABLE "desk" ADD COLUMN "tags" boolean NOT NULL DEFAULT false;

ALTER TABLE "place" ADD COLUMN "others" bigint NOT NULL DEFAULT 0;
