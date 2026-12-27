CREATE TABLE "filter_subscription" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "filter_id" bigint NOT NULL,
    "user_id" text NOT NULL,
    "days" jsonb NOT NULL,
    "known" jsonb NOT NULL,
    "sent_on" text,
    PRIMARY KEY ("tenant", "id"),
    CONSTRAINT "filter_subscription_filter_id_fkey" FOREIGN KEY ("tenant", "filter_id") REFERENCES "saved_filter" ("tenant", "id") ON DELETE CASCADE,
    CONSTRAINT "filter_subscription_filter_id_user_id_key" UNIQUE ("tenant", "filter_id", "user_id")
);

CREATE INDEX "filter_subscription_user_id_idx" ON "filter_subscription" ("tenant", "user_id");
