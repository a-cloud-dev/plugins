CREATE TABLE "habit" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "person" text NOT NULL,
    "is_rich" boolean NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "habit_person_key" UNIQUE ("tenant", "person")
);
