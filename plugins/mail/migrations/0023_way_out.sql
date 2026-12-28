ALTER TABLE "letter" ADD COLUMN "way_out" text;
CREATE INDEX "letter_without_way_out" ON "letter" ("tenant", "id") WHERE "way_out" IS NULL;
