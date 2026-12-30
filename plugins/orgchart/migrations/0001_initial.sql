CREATE TABLE "chart" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "name" text NOT NULL,
    "owner" text NOT NULL,
    "zone" text NOT NULL,
    "leads_edit" boolean NOT NULL,
    "own_details" boolean NOT NULL,
    "hidden" jsonb NOT NULL,
    "named_on" text NOT NULL,
    "made_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE TABLE "change" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "chart" bigint NOT NULL,
    "seat" bigint NOT NULL,
    "step" text NOT NULL,
    "action" text NOT NULL,
    "by" text NOT NULL,
    "by_name" text NOT NULL,
    "at" timestamptz NOT NULL,
    "before" jsonb,
    "after" jsonb NOT NULL,
    "undone" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "change_chart_fkey" FOREIGN KEY ("tenant", "chart") REFERENCES "chart" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "change_chart_id_idx" ON "change" ("tenant", "chart", "id");

CREATE INDEX "change_chart_step_idx" ON "change" ("tenant", "chart", "step");

CREATE INDEX "change_seat_id_idx" ON "change" ("tenant", "seat", "id");

CREATE TABLE "filed" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "chart" bigint NOT NULL,
    "person" text NOT NULL,
    "kind" text NOT NULL,
    "folder" text NOT NULL,
    "file" text NOT NULL,
    "name" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "filed_chart_fkey" FOREIGN KEY ("tenant", "chart") REFERENCES "chart" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "filed_chart_person_kind_key" UNIQUE ("tenant", "chart", "person", "kind")
);

CREATE TABLE "import" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "chart" bigint NOT NULL,
    "person" text NOT NULL,
    "name" text NOT NULL,
    "blob" text NOT NULL,
    "step" text NOT NULL,
    "taken" bigint NOT NULL,
    "joined" jsonb NOT NULL,
    "made_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "import_chart_fkey" FOREIGN KEY ("tenant", "chart") REFERENCES "chart" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "import_made_at_idx" ON "import" ("tenant", "made_at");

CREATE INDEX "import_chart_person_idx" ON "import" ("tenant", "chart", "person");

CREATE TABLE "offered" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "chart" bigint NOT NULL,
    "person" text NOT NULL,
    "blob" text NOT NULL,
    "made_at" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "offered_chart_fkey" FOREIGN KEY ("tenant", "chart") REFERENCES "chart" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "offered_chart_idx" ON "offered" ("tenant", "chart");

CREATE INDEX "offered_person_idx" ON "offered" ("tenant", "person");

CREATE INDEX "offered_made_at_idx" ON "offered" ("tenant", "made_at");

CREATE TABLE "planned" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "chart" bigint NOT NULL,
    "day" text NOT NULL,
    "seat" bigint,
    "patch" jsonb NOT NULL,
    "by" text NOT NULL,
    "by_name" text NOT NULL,
    "made_at" timestamptz NOT NULL,
    "problem" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "planned_chart_fkey" FOREIGN KEY ("tenant", "chart") REFERENCES "chart" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "planned_chart_day_idx" ON "planned" ("tenant", "chart", "day");

CREATE TABLE "profile" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "chart" bigint NOT NULL,
    "person" text NOT NULL,
    "title" text NOT NULL,
    "department" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "profile_chart_fkey" FOREIGN KEY ("tenant", "chart") REFERENCES "chart" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "profile_chart_person_key" UNIQUE ("tenant", "chart", "person")
);

CREATE INDEX "profile_person_idx" ON "profile" ("tenant", "person");

CREATE TABLE "seat" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "chart" bigint NOT NULL,
    "lead" bigint,
    "second" bigint,
    "deputy" bigint,
    "title" text NOT NULL,
    "department" text NOT NULL,
    "place" text NOT NULL,
    "roles" jsonb NOT NULL,
    "gone" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "seat_chart_fkey" FOREIGN KEY ("tenant", "chart") REFERENCES "chart" ("tenant", "id") ON DELETE CASCADE
);

CREATE INDEX "seat_chart_gone_id_idx" ON "seat" ("tenant", "chart", "gone", "id");

CREATE INDEX "seat_chart_lead_idx" ON "seat" ("tenant", "chart", "lead");

CREATE TABLE "holder" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "chart" bigint NOT NULL,
    "seat" bigint NOT NULL,
    "person" text,
    "rank" integer NOT NULL,
    "name" text NOT NULL,
    "address" text NOT NULL,
    "phone" text NOT NULL,
    "place" text NOT NULL,
    "since" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "holder_chart_fkey" FOREIGN KEY ("tenant", "chart") REFERENCES "chart" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "holder_seat_fkey" FOREIGN KEY ("tenant", "seat") REFERENCES "seat" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "holder_chart_person_key" UNIQUE ("tenant", "chart", "person")
);

CREATE INDEX "holder_seat_idx" ON "holder" ("tenant", "seat");

CREATE INDEX "holder_person_idx" ON "holder" ("tenant", "person");

CREATE INDEX "holder_chart_seat_idx" ON "holder" ("tenant", "chart", "seat");
