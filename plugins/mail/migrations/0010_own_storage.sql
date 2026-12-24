CREATE TABLE "address" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "domain" text NOT NULL,
    "local" text NOT NULL,
    "person" text NOT NULL,
    "main" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "address_domain_local_key" UNIQUE ("tenant", "domain", "local")
);

CREATE INDEX "address_person_idx" ON "address" ("tenant", "person");

CREATE TABLE "head" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "folder" bigint NOT NULL,
    "talk" bigint NOT NULL,
    "latest_at" timestamptz NOT NULL,
    "letters" bigint NOT NULL,
    "unread" bigint NOT NULL,
    "starred" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "head_talk_folder_key" UNIQUE ("tenant", "talk", "folder")
);

CREATE INDEX "head_person_folder_latest_at_talk_idx" ON "head" ("tenant", "person", "folder", "latest_at", "talk");

CREATE TABLE "ledger" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "seq" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "ledger_person_key" UNIQUE ("tenant", "person")
);

CREATE TABLE "loose" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "blob" text NOT NULL,
    "since" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "loose_blob_key" UNIQUE ("tenant", "blob")
);

CREATE INDEX "loose_since_idx" ON "loose" ("tenant", "since");

CREATE TABLE "manner" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "absence" jsonb NOT NULL,
    "signature" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "manner_person_key" UNIQUE ("tenant", "person")
);

CREATE TABLE "parcel" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "key" text NOT NULL,
    "letter" bigint NOT NULL,
    "answers" bigint,
    "sender" text NOT NULL,
    "subject" text NOT NULL,
    "people" jsonb NOT NULL,
    "state" text NOT NULL,
    "error" text NOT NULL,
    "send_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "parcel_person_key_key" UNIQUE ("tenant", "person", "key")
);

CREATE INDEX "parcel_letter_idx" ON "parcel" ("tenant", "letter");

CREATE INDEX "parcel_send_at_idx" ON "parcel" ("tenant", "send_at");

CREATE TABLE "replied" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "address" text NOT NULL,
    "at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "replied_person_address_key" UNIQUE ("tenant", "person", "address")
);

CREATE INDEX "replied_at_idx" ON "replied" ("tenant", "at");

CREATE TABLE "shelf" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "name" text NOT NULL,
    "kind" text NOT NULL,
    "validity" bigint NOT NULL,
    "next_uid" bigint NOT NULL,
    "seq" bigint NOT NULL,
    "total" bigint NOT NULL,
    "unread" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "shelf_person_name_key" UNIQUE ("tenant", "person", "name")
);

CREATE TABLE "expunged" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "folder" bigint NOT NULL,
    "uid" bigint NOT NULL,
    "seq" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "expunged_folder_fkey" FOREIGN KEY ("tenant", "folder") REFERENCES "shelf" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "expunged_folder_seq_idx" ON "expunged" ("tenant", "folder", "seq");

CREATE TABLE "rule" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "look" text NOT NULL,
    "contains" text NOT NULL,
    "act" text NOT NULL,
    "target" bigint,
    "enabled" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "rule_target_fkey" FOREIGN KEY ("tenant", "target") REFERENCES "shelf" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "rule_person_idx" ON "rule" ("tenant", "person");

CREATE TABLE "tag" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "folder" bigint NOT NULL,
    "talk" bigint NOT NULL,
    "keyword" text NOT NULL,
    "latest_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "tag_talk_folder_keyword_key" UNIQUE ("tenant", "talk", "folder", "keyword")
);

CREATE INDEX "tag_person_folder_keyword_latest_at_talk_idx" ON "tag" ("tenant", "person", "folder", "keyword", "latest_at", "talk");

CREATE TABLE "talk" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "seq" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE INDEX "talk_person_seq_idx" ON "talk" ("tenant", "person", "seq");

CREATE TABLE "clue" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "clue" text NOT NULL,
    "talk" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "clue_talk_fkey" FOREIGN KEY ("tenant", "talk") REFERENCES "talk" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "clue_person_clue_key" UNIQUE ("tenant", "person", "clue")
);

CREATE INDEX "clue_talk_idx" ON "clue" ("tenant", "talk");

CREATE TABLE "letter" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "talk" bigint NOT NULL,
    "blob" text NOT NULL,
    "size" bigint NOT NULL,
    "arrived_at" timestamptz NOT NULL,
    "subject" text NOT NULL,
    "topic" text NOT NULL,
    "sender" text NOT NULL,
    "address" text NOT NULL,
    "recipients" text NOT NULL,
    "copies" text NOT NULL,
    "files" boolean NOT NULL,
    "preview" text NOT NULL,
    "delivery" text,
    "shape" jsonb NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "letter_talk_fkey" FOREIGN KEY ("tenant", "talk") REFERENCES "talk" ("tenant", "id"),
    CONSTRAINT "letter_person_delivery_key" UNIQUE ("tenant", "person", "delivery")
);

CREATE INDEX "letter_talk_idx" ON "letter" ("tenant", "talk");

CREATE INDEX "letter_blob_idx" ON "letter" ("tenant", "blob");

CREATE INDEX "letter_person_topic_arrived_at_idx" ON "letter" ("tenant", "person", "topic", "arrived_at");

CREATE TABLE "slot" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "folder" bigint NOT NULL,
    "uid" bigint NOT NULL,
    "letter" bigint NOT NULL,
    "seq" bigint NOT NULL,
    "seen" boolean NOT NULL,
    "answered" boolean NOT NULL,
    "flagged" boolean NOT NULL,
    "deleted" boolean NOT NULL,
    "draft" boolean NOT NULL,
    "keywords" jsonb NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "slot_folder_fkey" FOREIGN KEY ("tenant", "folder") REFERENCES "shelf" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "slot_letter_fkey" FOREIGN KEY ("tenant", "letter") REFERENCES "letter" ("tenant", "id"),
    CONSTRAINT "slot_folder_uid_key" UNIQUE ("tenant", "folder", "uid")
);

CREATE INDEX "slot_letter_idx" ON "slot" ("tenant", "letter");

CREATE INDEX "slot_folder_seq_idx" ON "slot" ("tenant", "folder", "seq");

CREATE INDEX "letter_recent" ON "letter" ("tenant", "person", "arrived_at");

CREATE INDEX "head_starred" ON "head" ("tenant", "person", "folder", "latest_at", "talk") WHERE "starred";

CREATE INDEX "head_unread" ON "head" ("tenant", "person", "folder", "latest_at", "talk") WHERE "unread" > 0;
