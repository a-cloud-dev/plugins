ALTER TABLE "preference" DROP COLUMN "binned_at";

ALTER TABLE "slot" ADD COLUMN "since" timestamptz NOT NULL DEFAULT now();

DROP TABLE "binned";
