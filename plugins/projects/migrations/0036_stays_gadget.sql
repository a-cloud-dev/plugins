ALTER TABLE "gadget" DROP CONSTRAINT "gadget_kind_check";
ALTER TABLE "gadget" ADD CONSTRAINT "gadget_kind_check" CHECK ("kind" IN ('list', 'count', 'ring', 'matrix', 'trend', 'sprint', 'burndown', 'age', 'resolution', 'stays', 'releases', 'activity', 'note'));
