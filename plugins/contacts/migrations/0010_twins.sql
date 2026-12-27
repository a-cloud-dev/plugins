CREATE INDEX "card_key_key_idx" ON "card_key" ("tenant", "key");

ALTER TABLE "card_key" ADD COLUMN "twin" boolean NOT NULL DEFAULT false;

UPDATE "card_key" SET "twin" = true
FROM (SELECT "tenant", "key" FROM "card_key" GROUP BY "tenant", "key" HAVING count(DISTINCT "card") > 1) AS "shared"
WHERE "card_key"."tenant" = "shared"."tenant" AND "card_key"."key" = "shared"."key";

CREATE INDEX "card_key_twin_idx" ON "card_key" ("tenant", "scope", "key", "card") WHERE "twin";
