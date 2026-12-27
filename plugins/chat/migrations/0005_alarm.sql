CREATE TABLE "alarm" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "event" text NOT NULL,
    "room" text NOT NULL,
    "name" text NOT NULL,
    "rounds" integer NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "alarm_event_key" UNIQUE ("tenant", "event")
);

CREATE TABLE "unheard" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "alarm" bigint NOT NULL,
    "room" text NOT NULL,
    "person" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "unheard_alarm_fkey" FOREIGN KEY ("tenant", "alarm") REFERENCES "alarm" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "unheard_alarm_person_key" UNIQUE ("tenant", "alarm", "person")
);

CREATE INDEX "unheard_person_room_idx" ON "unheard" ("tenant", "person", "room");
