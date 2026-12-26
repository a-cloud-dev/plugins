ALTER TABLE "import" ADD COLUMN "cuts" jsonb NOT NULL DEFAULT '[]'::jsonb;
