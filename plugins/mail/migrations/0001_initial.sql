CREATE TABLE "filter" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "conditions" jsonb NOT NULL,
    "actions" jsonb NOT NULL,
    "enabled" boolean NOT NULL,
    "made_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE INDEX "filter_person_idx" ON "filter" ("tenant", "person");

CREATE TABLE "label" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "keyword" text NOT NULL,
    "name" text NOT NULL,
    "colour" text NOT NULL,
    "hidden" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "label_person_keyword_key" UNIQUE ("tenant", "person", "keyword")
);

CREATE TABLE "mute" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "thread" text NOT NULL,
    "made_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "mute_person_thread_key" UNIQUE ("tenant", "person", "thread")
);

CREATE TABLE "outgoing" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "submission" text NOT NULL,
    "draft" text NOT NULL,
    "send_at" timestamptz NOT NULL,
    "scheduled" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "outgoing_person_submission_key" UNIQUE ("tenant", "person", "submission")
);

CREATE INDEX "outgoing_send_at_idx" ON "outgoing" ("tenant", "send_at");

CREATE INDEX "outgoing_person_send_at_idx" ON "outgoing" ("tenant", "person", "send_at");

CREATE TABLE "preference" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "undo_seconds" integer NOT NULL,
    "pane" text NOT NULL,
    "after" text NOT NULL,
    "reply_all" boolean NOT NULL,
    "previews" boolean NOT NULL,
    "token" text NOT NULL,
    "swept" bigint NOT NULL,
    "index_token" text NOT NULL,
    "index_place" text NOT NULL,
    "indexed_all" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "preference_person_key" UNIQUE ("tenant", "person")
);

CREATE TABLE "signature" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "name" text NOT NULL,
    "body" jsonb NOT NULL,
    "for_new" boolean NOT NULL,
    "for_replies" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "signature_person_name_key" UNIQUE ("tenant", "person", "name")
);

CREATE TABLE "snooze" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "thread" text NOT NULL,
    "messages" jsonb NOT NULL,
    "subject" text NOT NULL,
    "sender" text NOT NULL,
    "until" timestamptz NOT NULL,
    "told" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "snooze_person_thread_key" UNIQUE ("tenant", "person", "thread")
);

CREATE INDEX "snooze_until_idx" ON "snooze" ("tenant", "until");

CREATE TABLE "template" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "name" text NOT NULL,
    "subject" text NOT NULL,
    "body" jsonb NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "template_person_name_key" UNIQUE ("tenant", "person", "name")
);

CREATE TABLE "writing" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "message" text NOT NULL,
    "body" jsonb NOT NULL,
    "quote" jsonb NOT NULL,
    "gone_at" timestamptz,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "writing_person_message_key" UNIQUE ("tenant", "person", "message")
);

CREATE INDEX "writing_gone_at_idx" ON "writing" ("tenant", "gone_at");
