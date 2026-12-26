CREATE TABLE "preference" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "settings" jsonb NOT NULL,
    "hidden" jsonb NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "preference_person_key" UNIQUE ("tenant", "person")
);

CREATE TABLE "undo" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "steps" jsonb NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE INDEX "undo_person_id_idx" ON "undo" ("tenant", "person", "id");
