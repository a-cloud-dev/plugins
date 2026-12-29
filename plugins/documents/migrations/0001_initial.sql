CREATE TABLE "label" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "sort" text NOT NULL,
    "name" text NOT NULL,
    "folded" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "label_person_sort_folded_key" UNIQUE ("tenant", "person", "sort", "folded")
);

CREATE TABLE "paper" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "file" text NOT NULL,
    "version" text NOT NULL,
    "name" text NOT NULL,
    "folded" text NOT NULL,
    "size" bigint NOT NULL,
    "changed" timestamptz NOT NULL,
    "state" text NOT NULL,
    "reason" text,
    "turn" bigint NOT NULL,
    "due" timestamptz NOT NULL,
    "tries" bigint NOT NULL,
    "pages" bigint NOT NULL,
    "print" text,
    "picture" text,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "paper_file_key" UNIQUE ("tenant", "file")
);

CREATE INDEX "paper_print_idx" ON "paper" ("tenant", "print");

CREATE INDEX "paper_state_turn_id_idx" ON "paper" ("tenant", "state", "turn", "id");

CREATE TABLE "document" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "paper" bigint NOT NULL,
    "place" bigint NOT NULL,
    "run" bigint NOT NULL,
    "added" timestamptz NOT NULL,
    "lost" timestamptz,
    "date" text,
    "sender" bigint,
    "kind" bigint,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "document_paper_fkey" FOREIGN KEY ("tenant", "paper") REFERENCES "paper" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "document_person_paper_key" UNIQUE ("tenant", "person", "paper")
);

CREATE INDEX "document_paper_idx" ON "document" ("tenant", "paper");

CREATE INDEX "document_person_place_idx" ON "document" ("tenant", "person", "place");

CREATE TABLE "sheet" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "paper" bigint NOT NULL,
    "number" bigint NOT NULL,
    "state" text NOT NULL,
    "text" text NOT NULL,
    "folded" text NOT NULL,
    "sure" jsonb,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "sheet_paper_fkey" FOREIGN KEY ("tenant", "paper") REFERENCES "paper" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "sheet_paper_number_key" UNIQUE ("tenant", "paper", "number")
);

CREATE TABLE "source" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "folder" text NOT NULL,
    "name" text NOT NULL,
    "run" bigint NOT NULL,
    "is_open" boolean NOT NULL,
    "due" timestamptz NOT NULL,
    "walked" timestamptz,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "source_person_folder_key" UNIQUE ("tenant", "person", "folder")
);

CREATE INDEX "source_due_idx" ON "source" ("tenant", "due");

CREATE TABLE "place" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "source" bigint NOT NULL,
    "person" text NOT NULL,
    "folder" text NOT NULL,
    "parent" text,
    "name" text NOT NULL,
    "run" bigint NOT NULL,
    "listed" bigint NOT NULL,
    "after" text,
    "mixed" boolean NOT NULL,
    "checked" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "place_source_fkey" FOREIGN KEY ("tenant", "source") REFERENCES "source" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "place_person_folder_key" UNIQUE ("tenant", "person", "folder")
);

CREATE INDEX "place_folder_idx" ON "place" ("tenant", "folder");

CREATE INDEX "place_source_listed_idx" ON "place" ("tenant", "source", "listed");

CREATE TABLE "tagged" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "document" bigint NOT NULL,
    "label" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "tagged_document_fkey" FOREIGN KEY ("tenant", "document") REFERENCES "document" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "tagged_label_fkey" FOREIGN KEY ("tenant", "label") REFERENCES "label" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "tagged_document_label_key" UNIQUE ("tenant", "document", "label")
);

CREATE INDEX "tagged_label_idx" ON "tagged" ("tenant", "label");

CREATE TABLE "view" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "name" text NOT NULL,
    "wanted" jsonb NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "view_person_name_key" UNIQUE ("tenant", "person", "name")
);
