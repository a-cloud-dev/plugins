ALTER TABLE "gone" ADD COLUMN "private" boolean NOT NULL DEFAULT false;

UPDATE "address_book" b SET "floor" = b."turn"
WHERE EXISTS (SELECT 1 FROM "card" c WHERE c."tenant" = b."tenant" AND c."book" = b."id" AND c."private")
  OR EXISTS (SELECT 1 FROM "change" h WHERE h."tenant" = b."tenant" AND h."book" = b."id" AND h."scope" < 0);
