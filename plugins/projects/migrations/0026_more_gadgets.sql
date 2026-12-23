ALTER TABLE "gadget" DROP CONSTRAINT "gadget_kind_check";

ALTER TABLE "gadget" ADD CONSTRAINT "gadget_kind_check" CHECK ("kind" IN ('list', 'count', 'matrix', 'trend', 'sprint', 'burndown', 'age', 'resolution', 'releases', 'activity', 'note'));
