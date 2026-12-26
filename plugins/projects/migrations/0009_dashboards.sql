CREATE TABLE "dashboard" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "owner_id" text NOT NULL,
    "name" text NOT NULL,
    "created_at" bigint NOT NULL,
    PRIMARY KEY ("tenant", "id")
);

CREATE INDEX "dashboard_owner_id_idx" ON "dashboard" ("tenant", "owner_id");

ALTER TABLE "gadget" ADD COLUMN "dashboard_id" bigint;

CREATE INDEX "gadget_dashboard_id_idx" ON "gadget" ("tenant", "dashboard_id");

ALTER TABLE "gadget" ADD CONSTRAINT "gadget_dashboard_id_fkey" FOREIGN KEY ("tenant", "dashboard_id") REFERENCES "dashboard" ("tenant", "id") ON DELETE CASCADE;

ALTER TABLE "gadget" ADD COLUMN "across" text;

ALTER TABLE "gadget" DROP CONSTRAINT "gadget_kind_check";

ALTER TABLE "gadget" ADD CONSTRAINT "gadget_kind_check" CHECK ("kind" IN ('list', 'count', 'matrix', 'trend'));
