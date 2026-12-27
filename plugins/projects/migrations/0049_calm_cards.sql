UPDATE "board" SET "settings" = jsonb_set("settings", '{cardFields}', '["priority", "due", "points"]'::jsonb)
  WHERE "settings"->'cardFields' = '["priority", "points", "due", "parent", "labels", "age"]'::jsonb;
