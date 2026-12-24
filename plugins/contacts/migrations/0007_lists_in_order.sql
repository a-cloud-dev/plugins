DROP INDEX "card_scope_starred_first_idx";

DROP INDEX "card_scope_starred_last_idx";

CREATE INDEX "card_scope_starred_first_idx" ON "card" ("tenant", "scope", "starred", "first" COLLATE "C", "id");

CREATE INDEX "card_scope_starred_last_idx" ON "card" ("tenant", "scope", "starred", "last" COLLATE "C", "id");
