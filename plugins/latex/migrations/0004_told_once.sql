CREATE TABLE "mentioned" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "remark" bigint NOT NULL,
    "person" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "mentioned_remark_fkey" FOREIGN KEY ("tenant", "remark") REFERENCES "remark" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "mentioned_remark_person_key" UNIQUE ("tenant", "remark", "person")
);
