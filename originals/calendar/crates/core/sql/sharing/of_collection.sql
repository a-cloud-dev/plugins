SELECT s.id, s.role, s.user_id, s.group_id, u.username, u.display_name, g.name AS group_name
FROM dav_shares s
LEFT JOIN users u ON u.id = s.user_id
LEFT JOIN groups g ON g.id = s.group_id
WHERE s.collection_id = $1
ORDER BY s.id
