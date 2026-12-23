ALTER TABLE "component" ADD COLUMN "description" text;

ALTER TABLE "component" ADD COLUMN "lead_id" text;

ALTER TABLE "component" ADD COLUMN "assigns" boolean;

ALTER TABLE "project" ADD COLUMN "days_off" jsonb;
