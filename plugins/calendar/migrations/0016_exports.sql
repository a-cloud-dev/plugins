CREATE TABLE "export" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "at" bigint NOT NULL,
    "state" jsonb NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE INDEX "export_at_idx" ON "export" ("tenant", "at");
