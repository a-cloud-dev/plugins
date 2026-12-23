CREATE TABLE "shown" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "message" text NOT NULL,
    "part" integer NOT NULL,
    "blob" text NOT NULL,
    "seen_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "shown_person_message_part_key" UNIQUE ("tenant", "person", "message", "part")
);

CREATE INDEX "shown_seen_at_idx" ON "shown" ("tenant", "seen_at");
