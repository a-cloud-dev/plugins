CREATE TABLE "circle" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "room" text NOT NULL,
    "begins" bigint NOT NULL,
    "open" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "circle_room_begins_key" UNIQUE ("tenant", "room", "begins")
);

CREATE TABLE "searched" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "room" text NOT NULL,
    "upto" bigint NOT NULL,
    "open" boolean NOT NULL,
    "settled" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "searched_room_key" UNIQUE ("tenant", "room")
);
