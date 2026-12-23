CREATE TABLE "without_keys" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "user_id" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "without_keys_user_id_key" UNIQUE ("tenant", "user_id")
);
