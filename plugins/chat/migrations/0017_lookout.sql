CREATE TABLE "lookout" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "room" text NOT NULL,
    "other" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "lookout_person_room_key" UNIQUE ("tenant", "person", "room")
);

CREATE INDEX "lookout_other_idx" ON "lookout" ("tenant", "other");
