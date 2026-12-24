ALTER TABLE "import" ADD COLUMN "before" bigint NOT NULL DEFAULT 0;

ALTER TABLE "import" ADD COLUMN "last" boolean NOT NULL DEFAULT false;
