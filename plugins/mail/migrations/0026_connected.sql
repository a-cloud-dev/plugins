CREATE TABLE "connected" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "address" text NOT NULL,
    "name" text NOT NULL,
    "server" text NOT NULL,
    "outlet" text NOT NULL,
    "login" text NOT NULL,
    "state" text NOT NULL,
    "trouble" text NOT NULL,
    "round" bigint NOT NULL,
    "tries" integer NOT NULL,
    "due_at" timestamptz NOT NULL,
    "fetched_at" timestamptz,
    "copied" boolean NOT NULL,
    "acquainted" boolean NOT NULL,
    "resting_since" timestamptz,
    "made_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "connected_person_address_key" UNIQUE ("tenant", "person", "address")
);

CREATE INDEX "connected_due_at_idx" ON "connected" ("tenant", "due_at");

CREATE TABLE "far_folder" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "mailbox" bigint NOT NULL,
    "far" text NOT NULL,
    "validity" bigint NOT NULL,
    "shelf" bigint NOT NULL,
    "count" bigint NOT NULL,
    "next" bigint NOT NULL,
    "whole" boolean NOT NULL,
    "looked" bigint NOT NULL,
    "stuck" bigint NOT NULL,
    "stuck_times" integer NOT NULL,
    "gone" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "far_folder_mailbox_fkey" FOREIGN KEY ("tenant", "mailbox") REFERENCES "connected" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "far_folder_shelf_fkey" FOREIGN KEY ("tenant", "shelf") REFERENCES "shelf" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "far_folder_mailbox_far_validity_key" UNIQUE ("tenant", "mailbox", "far", "validity")
);

CREATE INDEX "far_folder_shelf_idx" ON "far_folder" ("tenant", "shelf");

CREATE TABLE "far_letter" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "folder" bigint NOT NULL,
    "uid" bigint NOT NULL,
    "letter" bigint NOT NULL,
    "print" text NOT NULL,
    "seen" boolean NOT NULL,
    "flagged" boolean NOT NULL,
    "answered" boolean NOT NULL,
    "gone" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "far_letter_folder_fkey" FOREIGN KEY ("tenant", "folder") REFERENCES "far_folder" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "far_letter_folder_uid_key" UNIQUE ("tenant", "folder", "uid")
);

CREATE INDEX "far_letter_letter_idx" ON "far_letter" ("tenant", "letter");

CREATE INDEX "far_letter_print_idx" ON "far_letter" ("tenant", "print");

CREATE TABLE "posting" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "mailbox" bigint NOT NULL,
    "parcel" bigint NOT NULL,
    "letter" bigint NOT NULL,
    "blob" text NOT NULL,
    "size" bigint NOT NULL,
    "name" text NOT NULL,
    "people" jsonb NOT NULL,
    "state" text NOT NULL,
    "round" bigint NOT NULL,
    "tries" integer NOT NULL,
    "due_at" timestamptz NOT NULL,
    "until" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "posting_mailbox_fkey" FOREIGN KEY ("tenant", "mailbox") REFERENCES "connected" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "posting_parcel_key" UNIQUE ("tenant", "parcel")
);

CREATE INDEX "posting_mailbox_idx" ON "posting" ("tenant", "mailbox");

CREATE INDEX "posting_blob_idx" ON "posting" ("tenant", "blob");

CREATE INDEX "posting_due_at_idx" ON "posting" ("tenant", "due_at");
