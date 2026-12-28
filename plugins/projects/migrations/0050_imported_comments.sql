ALTER TABLE "comment" ADD COLUMN "imported" boolean NOT NULL DEFAULT false;
UPDATE "comment" SET "imported" = true
  WHERE "body" #>> '{content,0,content,0,marks,0,type}' = 'italic'
    AND "body" #>> '{content,0,content,0,text}' ~ '(^|, )[0-9]{4}-[0-9]{2}-[0-9]{2}$';
