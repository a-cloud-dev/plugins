SELECT id, uri, method, uid, data, created_at FROM dav_inbox WHERE user_id = $1 AND uri = $2
