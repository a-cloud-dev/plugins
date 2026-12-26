CREATE TABLE "import" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "name" text NOT NULL,
    "blob" text NOT NULL,
    "size" bigint NOT NULL,
    "place" bigint NOT NULL,
    "inbox" boolean NOT NULL,
    "label" boolean NOT NULL,
    "state" text NOT NULL,
    "added" bigint NOT NULL,
    "known" bigint NOT NULL,
    "broken" bigint NOT NULL,
    "made_at" timestamptz NOT NULL,
    "moved_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE INDEX "import_person_idx" ON "import" ("tenant", "person");
