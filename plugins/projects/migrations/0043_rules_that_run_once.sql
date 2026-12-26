ALTER TABLE "rule" DROP CONSTRAINT "rule_event_check";
ALTER TABLE "rule" ADD CONSTRAINT "rule_event_check" CHECK ("event" IN
    ('created', 'moved', 'edited', 'commented', 'sprintStarted', 'sprintCompleted', 'released', 'daily',
     'branched', 'committed', 'pullOpened', 'pullMerged', 'pullClosed', 'buildPassed', 'buildFailed', 'deployed',
     'linked', 'logged', 'manual', 'hourly', 'unlinked', 'attached', 'relocated', 'called',
     'sprintCreated', 'versionCreated'));
