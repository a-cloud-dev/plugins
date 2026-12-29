CREATE TABLE "leftover" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "place" bigint NOT NULL,
    "last" bigint NOT NULL,
    "noted_at" timestamptz NOT NULL,
    "words" boolean NOT NULL,
    "closing" boolean NOT NULL,
    "done" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id")
);
