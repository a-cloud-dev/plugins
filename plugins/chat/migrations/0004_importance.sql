CREATE TABLE "urgency" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "event" text NOT NULL,
    "room" text NOT NULL,
    "level" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "urgency_event_key" UNIQUE ("tenant", "event")
);

CREATE INDEX "urgency_room_idx" ON "urgency" ("tenant", "room");

ALTER TABLE "placement" ADD COLUMN "hidden_at" text;
