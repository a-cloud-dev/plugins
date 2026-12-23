CREATE TABLE "room" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "page" bigint NOT NULL,
    "locks" text NOT NULL,
    "saved" bigint NOT NULL,
    "opened_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "room_page_key" UNIQUE ("tenant", "page"),
    CONSTRAINT "room_page_fkey" FOREIGN KEY ("tenant", "page") REFERENCES "wiki_page" ("tenant", "id") ON DELETE CASCADE
);

CREATE TABLE "presence" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "room" bigint NOT NULL,
    "person" text NOT NULL,
    "seen_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "presence_room_fkey" FOREIGN KEY ("tenant", "room") REFERENCES "room" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "presence_room_person_key" UNIQUE ("tenant", "room", "person")
);
