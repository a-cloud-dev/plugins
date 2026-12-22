SELECT s.role
FROM dav_shares s
WHERE s.collection_id = $1
  AND (s.user_id = $2 OR s.group_id IN (SELECT group_id FROM group_members WHERE user_id = $2))
