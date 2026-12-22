INSERT INTO dav_inbox (user_id, uri, method, uid, data, created_at) VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT (user_id, uri) DO NOTHING
