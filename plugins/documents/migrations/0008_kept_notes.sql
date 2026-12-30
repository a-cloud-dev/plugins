CREATE TABLE "past" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "made" timestamptz NOT NULL,
    "held" jsonb NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "past_person_key" UNIQUE ("tenant", "person")
);

ALTER TABLE "place" ADD COLUMN "asked" timestamptz;

ALTER TABLE "source" ADD COLUMN "is_out" boolean NOT NULL DEFAULT false;
