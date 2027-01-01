CREATE TABLE "album" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "owner" text NOT NULL,
    "name" text NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE TABLE "audit" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "after" bigint NOT NULL,
    "due" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "audit_person_key" UNIQUE ("tenant", "person")
);

CREATE TABLE "consent" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "since" timestamptz NOT NULL,
    "zone" text NOT NULL,
    "last" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "consent_person_key" UNIQUE ("tenant", "person")
);

CREATE TABLE "photo" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "file" text NOT NULL,
    "version" text NOT NULL,
    "name" text NOT NULL,
    "media_type" text NOT NULL,
    "size" bigint NOT NULL,
    "state" text NOT NULL,
    "tries" integer NOT NULL,
    "due" timestamptz NOT NULL,
    "taken" bigint NOT NULL,
    "width" integer NOT NULL,
    "height" integer NOT NULL,
    "seconds" integer NOT NULL,
    "camera" text NOT NULL,
    "lens" text NOT NULL,
    "exposure" text NOT NULL,
    "latitude" double precision,
    "longitude" double precision,
    "title" text NOT NULL,
    "place" text NOT NULL,
    "place_de" text NOT NULL,
    "words" text NOT NULL,
    "glance" text NOT NULL,
    "favourite" boolean NOT NULL,
    "archived" boolean NOT NULL,
    "single" boolean NOT NULL,
    "gone" timestamptz,
    "compared" boolean NOT NULL,
    "print" bytea NOT NULL,
    "sum" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "photo_person_file_key" UNIQUE ("tenant", "person", "file")
);

CREATE INDEX "photo_file_idx" ON "photo" ("tenant", "file");

CREATE INDEX "photo_size_idx" ON "photo" ("tenant", "size");

CREATE INDEX "photo_person_archived_taken_id_idx" ON "photo" ("tenant", "person", "archived", "taken", "id");

CREATE INDEX "photo_state_due_idx" ON "photo" ("tenant", "state", "due");

CREATE TABLE "kept" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "album" bigint NOT NULL,
    "photo" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "kept_album_fkey" FOREIGN KEY ("tenant", "album") REFERENCES "album" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "kept_photo_fkey" FOREIGN KEY ("tenant", "photo") REFERENCES "photo" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "kept_album_photo_key" UNIQUE ("tenant", "album", "photo")
);

CREATE INDEX "kept_photo_idx" ON "kept" ("tenant", "photo");

CREATE TABLE "looked" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "photo" bigint NOT NULL,
    "version" text NOT NULL,
    "tries" integer NOT NULL,
    "due" timestamptz,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "looked_photo_key" UNIQUE ("tenant", "photo"),
    CONSTRAINT "looked_photo_fkey" FOREIGN KEY ("tenant", "photo") REFERENCES "photo" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "looked_due_id_idx" ON "looked" ("tenant", "due", "id");

CREATE TABLE "parted" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "one" bigint NOT NULL,
    "other" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "parted_one_fkey" FOREIGN KEY ("tenant", "one") REFERENCES "photo" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "parted_other_fkey" FOREIGN KEY ("tenant", "other") REFERENCES "photo" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "parted_one_other_key" UNIQUE ("tenant", "one", "other")
);

CREATE INDEX "parted_other_idx" ON "parted" ("tenant", "other");

CREATE TABLE "sight" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "view" text NOT NULL,
    "touched" timestamptz NOT NULL,
    "start" bigint NOT NULL,
    "most" bigint NOT NULL,
    "whole" jsonb NOT NULL,
    "album" bigint,
    "frame" jsonb,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "sight_person_view_key" UNIQUE ("tenant", "person", "view")
);

CREATE TABLE "someone" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "owner" text NOT NULL,
    "name" text NOT NULL,
    "hidden" boolean NOT NULL,
    "count" bigint NOT NULL,
    "middle" bytea NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE INDEX "someone_owner_idx" ON "someone" ("tenant", "owner");

CREATE TABLE "apart" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "one" bigint NOT NULL,
    "other" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "apart_one_fkey" FOREIGN KEY ("tenant", "one") REFERENCES "someone" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "apart_other_fkey" FOREIGN KEY ("tenant", "other") REFERENCES "someone" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "apart_one_other_key" UNIQUE ("tenant", "one", "other")
);

CREATE INDEX "apart_other_idx" ON "apart" ("tenant", "other");

CREATE TABLE "face" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "photo" bigint NOT NULL,
    "someone" bigint NOT NULL,
    "left" double precision NOT NULL,
    "top" double precision NOT NULL,
    "width" double precision NOT NULL,
    "height" double precision NOT NULL,
    "traits" bytea NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "face_photo_fkey" FOREIGN KEY ("tenant", "photo") REFERENCES "photo" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "face_someone_fkey" FOREIGN KEY ("tenant", "someone") REFERENCES "someone" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "face_photo_idx" ON "face" ("tenant", "photo");

CREATE INDEX "face_someone_idx" ON "face" ("tenant", "someone");

CREATE TABLE "source" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "folder" text NOT NULL,
    "name" text NOT NULL,
    "round" bigint NOT NULL,
    "again" timestamptz,
    "walked" boolean NOT NULL,
    "gone" timestamptz,
    "used" timestamptz,
    "begun" timestamptz,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "source_person_folder_key" UNIQUE ("tenant", "person", "folder")
);

CREATE INDEX "source_folder_idx" ON "source" ("tenant", "folder");

CREATE INDEX "source_again_idx" ON "source" ("tenant", "again");

CREATE TABLE "walk" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "source" bigint NOT NULL,
    "folder" text NOT NULL,
    "after" text,
    "round" bigint NOT NULL,
    "due" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "walk_source_fkey" FOREIGN KEY ("tenant", "source") REFERENCES "source" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "walk_source_idx" ON "walk" ("tenant", "source");

CREATE INDEX "walk_due_idx" ON "walk" ("tenant", "due");

CREATE TABLE "within" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "photo" bigint NOT NULL,
    "source" bigint NOT NULL,
    "round" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "within_photo_fkey" FOREIGN KEY ("tenant", "photo") REFERENCES "photo" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "within_source_fkey" FOREIGN KEY ("tenant", "source") REFERENCES "source" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "within_photo_source_key" UNIQUE ("tenant", "photo", "source")
);

CREATE INDEX "within_source_idx" ON "within" ("tenant", "source");
