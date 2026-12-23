CREATE TABLE "stamp" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "name" text NOT NULL,
    "picture" text NOT NULL,
    "width" integer NOT NULL,
    "height" integer NOT NULL,
    "made" timestamptz NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "stamp_person_name_key" UNIQUE ("tenant", "person", "name")
);
