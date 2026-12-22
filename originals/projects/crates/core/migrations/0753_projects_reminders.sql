ALTER TABLE issue_notifications DROP CONSTRAINT issue_notifications_kind_check;
ALTER TABLE issue_notifications ADD CONSTRAINT issue_notifications_kind_check
    CHECK (kind IN ('assigned', 'mentioned', 'commented', 'changed', 'due'));
CREATE UNIQUE INDEX issue_notifications_one_reminder ON issue_notifications (user_id, issue_id) WHERE kind = 'due';
