ALTER TABLE "conversation" ADD COLUMN "heard" timestamptz NOT NULL DEFAULT '1970-01-01 00:00:00+00';

ALTER TABLE "membership" DROP COLUMN "changed";

DROP INDEX "said_room_position_idx";

ALTER TABLE "said" DROP CONSTRAINT "said_position_key";

ALTER TABLE "said" ADD CONSTRAINT "said_room_position_key" UNIQUE ("tenant", "room", "position");

DROP TABLE "tally";

UPDATE "conversation" t SET
    "last" = coalesce((SELECT max(s."position") FROM "said" s
        WHERE s."tenant" = t."tenant" AND s."room" = t."room"), t."last"),
    "heard" = coalesce((SELECT max(s."at") FROM "said" s
        WHERE s."tenant" = t."tenant" AND s."room" = t."room" AND s."kind" = 'message'), t."made_at");
