INSERT INTO dav_shares (collection_id, group_id, role, created_at) VALUES ($1, $2, $3, $4)
ON CONFLICT (collection_id, group_id) WHERE group_id IS NOT NULL DO UPDATE SET role = excluded.role
RETURNING id
