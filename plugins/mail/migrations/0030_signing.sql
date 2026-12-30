CREATE TABLE "signer" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "name" text NOT NULL,
    "made_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "signer_name_key" UNIQUE ("tenant", "name")
);

CREATE TABLE "zone" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "domain" text NOT NULL,
    "key" text NOT NULL,
    "since" timestamptz,
    "seen_at" timestamptz,
    "gone_at" timestamptz,
    "stopped_at" timestamptz,
    "found" jsonb NOT NULL,
    "checked_at" timestamptz,
    "due_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "zone_domain_key" UNIQUE ("tenant", "domain")
);

ALTER TABLE "errand" ADD COLUMN "seal" text;
UPDATE "errand" SET "seal" = '';
