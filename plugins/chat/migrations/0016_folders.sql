CREATE TABLE "folder" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "room" text NOT NULL,
    "name" text NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE INDEX "folder_room_idx" ON "folder" ("tenant", "room");

CREATE TABLE "filed" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "event" text NOT NULL,
    "folder" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "filed_event_key" UNIQUE ("tenant", "event"),
    CONSTRAINT "filed_folder_fkey" FOREIGN KEY ("tenant", "folder") REFERENCES "folder" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "filed_folder_idx" ON "filed" ("tenant", "folder");
