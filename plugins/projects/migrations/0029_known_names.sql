CREATE TABLE "known_name" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "user_id" text NOT NULL,
    "name" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "known_name_user_id_key" UNIQUE ("tenant", "user_id")
);
