UPDATE "content" SET "digest" = md5("body") || md5(concat('#', "body"));

UPDATE "mirrored" SET "ours" = "content"."digest"
FROM "content"
WHERE "content"."tenant" = "mirrored"."tenant" AND "content"."id" = "mirrored"."content";
