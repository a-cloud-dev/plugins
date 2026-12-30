ALTER TABLE "import" ADD COLUMN "without_alike" boolean NOT NULL DEFAULT false;

ALTER TABLE "import" ADD COLUMN "begun" boolean NOT NULL DEFAULT false;

UPDATE "import" SET "begun" = true;
