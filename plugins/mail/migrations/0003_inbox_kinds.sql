CREATE TABLE "binned" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "message" text NOT NULL,
    "since" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "binned_person_message_key" UNIQUE ("tenant", "person", "message")
);

CREATE TABLE "sender" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "address" text NOT NULL,
    "category" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "sender_person_address_key" UNIQUE ("tenant", "person", "address")
);

CREATE TABLE "subscription" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "address" text NOT NULL,
    "name" text NOT NULL,
    "link" text NOT NULL,
    "last_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "subscription_person_address_key" UNIQUE ("tenant", "person", "address")
);

ALTER TABLE "preference" ADD COLUMN "layout" text NOT NULL DEFAULT 'tabs';

ALTER TABLE "preference" ADD COLUMN "categories" text NOT NULL DEFAULT 'promotions,social,updates';

ALTER TABLE "preference" ADD COLUMN "density" text NOT NULL DEFAULT 'normal';

ALTER TABLE "preference" ADD COLUMN "binned_at" bigint NOT NULL DEFAULT 0;
