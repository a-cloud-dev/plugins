ALTER TABLE "rule" DROP CONSTRAINT "rule_event_check";

ALTER TABLE "rule" ADD CONSTRAINT "rule_event_check" CHECK ("event" IN
    ('created', 'moved', 'edited', 'commented', 'sprintStarted', 'sprintCompleted', 'released', 'daily'));
