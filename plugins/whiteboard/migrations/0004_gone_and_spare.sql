CREATE TABLE "gone" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "file" text NOT NULL,
    "since" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "gone_file_key" UNIQUE ("tenant", "file")
);

CREATE INDEX "gone_since_idx" ON "gone" ("tenant", "since");

DROP INDEX "picture_sent_at_idx";

ALTER TABLE "picture" ADD COLUMN "spare_at" timestamptz;

CREATE INDEX "picture_spare_at_idx" ON "picture" ("tenant", "spare_at");
