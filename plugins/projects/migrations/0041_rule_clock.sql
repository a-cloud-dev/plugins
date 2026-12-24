ALTER TABLE "rule" ADD COLUMN "hour" integer NOT NULL DEFAULT 6;

ALTER TABLE "rule" ADD COLUMN "zone" text NOT NULL DEFAULT 'UTC';

ALTER TABLE "rule" ADD COLUMN "ran_on" text;

ALTER TABLE "rule_log" ALTER COLUMN "issue_id" DROP NOT NULL;

ALTER TABLE "rule_log" ADD COLUMN "gone" text NOT NULL DEFAULT '';

ALTER TABLE "rule" DROP CONSTRAINT "rule_event_check";
ALTER TABLE "rule" ADD CONSTRAINT "rule_event_check" CHECK ("event" IN
    ('created', 'moved', 'edited', 'commented', 'sprintStarted', 'sprintCompleted', 'released', 'daily',
     'branched', 'committed', 'pullOpened', 'pullMerged', 'pullClosed', 'buildPassed', 'buildFailed', 'deployed',
     'linked', 'logged', 'manual', 'hourly', 'unlinked', 'attached', 'relocated', 'called'));
