CREATE TABLE "tag" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "team" bigint NOT NULL,
    "name" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "tag_team_fkey" FOREIGN KEY ("tenant", "team") REFERENCES "team" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "tag_team_name_key" UNIQUE ("tenant", "team", "name")
);

CREATE TABLE "tagged" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "tag" bigint NOT NULL,
    "mate" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "tagged_tag_fkey" FOREIGN KEY ("tenant", "tag") REFERENCES "tag" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "tagged_mate_fkey" FOREIGN KEY ("tenant", "mate") REFERENCES "teammate" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "tagged_tag_mate_key" UNIQUE ("tenant", "tag", "mate")
);
