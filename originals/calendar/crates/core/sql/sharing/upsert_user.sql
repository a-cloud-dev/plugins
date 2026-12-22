INSERT INTO dav_shares (collection_id, user_id, role, created_at) VALUES ($1, $2, $3, $4)
ON CONFLICT (collection_id, user_id) WHERE user_id IS NOT NULL DO UPDATE SET role = excluded.role
RETURNING id
