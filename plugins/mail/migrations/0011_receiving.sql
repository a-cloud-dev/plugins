CREATE TABLE "loose" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "blob" text NOT NULL,
    "since" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "loose_blob_key" UNIQUE ("tenant", "blob")
);

CREATE INDEX "loose_since_idx" ON "loose" ("tenant", "since");

CREATE TABLE "rule" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "look" text NOT NULL,
    "contains" text NOT NULL,
    "act" text NOT NULL,
    "target" bigint,
    "enabled" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "rule_target_fkey" FOREIGN KEY ("tenant", "target") REFERENCES "shelf" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "rule_person_idx" ON "rule" ("tenant", "person");
