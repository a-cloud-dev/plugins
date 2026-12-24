CREATE TABLE "reply" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "blob" text NOT NULL,
    "at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE INDEX "reply_at_idx" ON "reply" ("tenant", "at");
