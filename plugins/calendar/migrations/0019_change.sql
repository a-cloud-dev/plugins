CREATE TABLE "orphan" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "calendar" bigint NOT NULL,
    "grantee" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "orphan_calendar_fkey" FOREIGN KEY ("tenant", "calendar") REFERENCES "calendar" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "orphan_calendar_grantee_key" UNIQUE ("tenant", "calendar", "grantee")
);

CREATE INDEX "orphan_grantee_idx" ON "orphan" ("tenant", "grantee");
