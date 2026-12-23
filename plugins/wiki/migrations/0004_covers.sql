CREATE TABLE "cover_picture" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "colour" text NOT NULL,
    "blob" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "cover_picture_colour_key" UNIQUE ("tenant", "colour")
);
