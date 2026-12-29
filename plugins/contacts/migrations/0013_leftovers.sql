DELETE FROM "hidden" h
WHERE NOT EXISTS (SELECT 1 FROM "address_book" b WHERE b."tenant" = h."tenant" AND b."owner" = h."person");
