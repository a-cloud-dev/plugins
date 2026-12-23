CREATE TABLE "follow" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "other" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "follow_person_other_key" UNIQUE ("tenant", "person", "other")
);

CREATE INDEX "follow_other_idx" ON "follow" ("tenant", "other");

CREATE INDEX "visit_visited_at_idx" ON "visit" ("tenant", "visited_at");
