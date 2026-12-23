CREATE TABLE "dismissed" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "pair" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "dismissed_person_pair_key" UNIQUE ("tenant", "person", "pair")
);

CREATE TABLE "export" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "format" text NOT NULL,
    "cards" jsonb NOT NULL,
    "place" bigint NOT NULL,
    "count" bigint NOT NULL,
    "parts" jsonb NOT NULL,
    "blob" text NOT NULL,
    "made_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE INDEX "export_person_idx" ON "export" ("tenant", "person");

CREATE TABLE "import" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "name" text NOT NULL,
    "blob" text NOT NULL,
    "collection" text NOT NULL,
    "label" text NOT NULL,
    "place" bigint NOT NULL,
    "total" bigint NOT NULL,
    "created" bigint NOT NULL,
    "skipped" bigint NOT NULL,
    "failed" jsonb NOT NULL,
    "step" text NOT NULL,
    "done" boolean NOT NULL,
    "made_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE INDEX "import_person_idx" ON "import" ("tenant", "person");

CREATE TABLE "label" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "name" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "label_person_name_key" UNIQUE ("tenant", "person", "name")
);

CREATE TABLE "mirror" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "collection" text NOT NULL,
    "view" text NOT NULL,
    "token" text NOT NULL,
    "complete" boolean NOT NULL,
    "round" integer NOT NULL,
    "seen_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "mirror_collection_view_key" UNIQUE ("tenant", "collection", "view")
);

CREATE INDEX "mirror_seen_at_idx" ON "mirror" ("tenant", "seen_at");

CREATE TABLE "photo" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "hash" text NOT NULL,
    "blob" text NOT NULL,
    "media_type" text NOT NULL,
    "made_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "photo_hash_key" UNIQUE ("tenant", "hash")
);

CREATE TABLE "card" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "mirror" bigint NOT NULL,
    "uid" text NOT NULL,
    "etag" text NOT NULL,
    "round" integer NOT NULL,
    "name" text NOT NULL,
    "first" text NOT NULL,
    "last" text NOT NULL,
    "letter_first" text NOT NULL,
    "letter_last" text NOT NULL,
    "company" text NOT NULL,
    "department" text NOT NULL,
    "job" text NOT NULL,
    "email" text NOT NULL,
    "phone" text NOT NULL,
    "city" text NOT NULL,
    "starred" boolean NOT NULL,
    "photo" bigint,
    "birthday" integer,
    "birth_year" integer,
    "labels" jsonb NOT NULL,
    "keys" jsonb NOT NULL,
    "haystack" text NOT NULL,
    "updated_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "card_mirror_fkey" FOREIGN KEY ("tenant", "mirror") REFERENCES "mirror" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "card_photo_fkey" FOREIGN KEY ("tenant", "photo") REFERENCES "photo" ("tenant", "id"),
    CONSTRAINT "card_mirror_uid_key" UNIQUE ("tenant", "mirror", "uid")
);

CREATE INDEX "card_photo_idx" ON "card" ("tenant", "photo");

CREATE INDEX "card_mirror_starred_first_idx" ON "card" ("tenant", "mirror", "starred", "first");

CREATE INDEX "card_mirror_starred_last_idx" ON "card" ("tenant", "mirror", "starred", "last");

CREATE TABLE "card_key" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "mirror" bigint NOT NULL,
    "card" bigint NOT NULL,
    "key" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "card_key_card_fkey" FOREIGN KEY ("tenant", "card") REFERENCES "card" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "card_key_card_idx" ON "card_key" ("tenant", "card");

CREATE INDEX "card_key_mirror_key_card_idx" ON "card_key" ("tenant", "mirror", "key", "card");

CREATE TABLE "card_text" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "card" bigint NOT NULL,
    "data" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "card_text_card_key" UNIQUE ("tenant", "card"),
    CONSTRAINT "card_text_card_fkey" FOREIGN KEY ("tenant", "card") REFERENCES "card" ("tenant", "id") ON DELETE CASCADE
);

CREATE TABLE "change" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "mirror" bigint NOT NULL,
    "uid" text NOT NULL,
    "name" text NOT NULL,
    "kind" text NOT NULL,
    "before" text,
    "before_etag" text NOT NULL,
    "photo" bigint,
    "etag" text NOT NULL,
    "step" text NOT NULL,
    "action" text NOT NULL,
    "person" text NOT NULL,
    "at" timestamptz NOT NULL,
    "undone" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "change_mirror_fkey" FOREIGN KEY ("tenant", "mirror") REFERENCES "mirror" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "change_photo_fkey" FOREIGN KEY ("tenant", "photo") REFERENCES "photo" ("tenant", "id")
);

CREATE INDEX "change_uid_idx" ON "change" ("tenant", "uid");

CREATE INDEX "change_photo_idx" ON "change" ("tenant", "photo");

CREATE INDEX "change_step_idx" ON "change" ("tenant", "step");

CREATE INDEX "change_mirror_at_idx" ON "change" ("tenant", "mirror", "at");

CREATE INDEX "change_person_at_idx" ON "change" ("tenant", "person", "at");

CREATE TABLE "preference" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "sort" text NOT NULL,
    "columns" jsonb NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "preference_person_key" UNIQUE ("tenant", "person")
);

CREATE TABLE "tally" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "mirror" bigint NOT NULL,
    "kind" text NOT NULL,
    "name" text NOT NULL,
    "place" text NOT NULL,
    "count" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "tally_mirror_fkey" FOREIGN KEY ("tenant", "mirror") REFERENCES "mirror" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "tally_mirror_idx" ON "tally" ("tenant", "mirror");
