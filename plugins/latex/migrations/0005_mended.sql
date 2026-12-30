CREATE TABLE "stored" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "blob" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "stored_blob_key" UNIQUE ("tenant", "blob")
);

ALTER TABLE "remark" ALTER COLUMN "entry" DROP NOT NULL;

ALTER TABLE "remark" ADD COLUMN "gone_from" text;
