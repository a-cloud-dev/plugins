DELETE FROM "preference" p
WHERE EXISTS (SELECT 1 FROM "colour" o WHERE o."tenant" = p."tenant" AND o."person" = p."person")
  AND NOT EXISTS (SELECT 1 FROM "calendar" c WHERE c."tenant" = p."tenant" AND c."owner" = p."person");

DELETE FROM "colour" o
WHERE NOT EXISTS (SELECT 1 FROM "calendar" c WHERE c."tenant" = o."tenant" AND c."owner" = o."person");
