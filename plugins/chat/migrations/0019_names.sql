CREATE TABLE "cloud_name" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "only" boolean NOT NULL,
    "name" text NOT NULL,
    "since" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "cloud_name_only_key" UNIQUE ("tenant", "only")
);
