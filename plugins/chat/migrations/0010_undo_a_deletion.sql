CREATE TABLE "parting" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "event" text NOT NULL,
    "room" text NOT NULL,
    "person" text NOT NULL,
    "key" text NOT NULL,
    "blob" text,
    "kept" jsonb NOT NULL,
    "mentions" jsonb NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "parting_event_key" UNIQUE ("tenant", "event")
);

CREATE INDEX "parting_blob_idx" ON "parting" ("tenant", "blob");
