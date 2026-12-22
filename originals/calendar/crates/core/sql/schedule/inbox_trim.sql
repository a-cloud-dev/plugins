DELETE FROM dav_inbox WHERE user_id = $1 AND id NOT IN (SELECT id FROM dav_inbox WHERE user_id = $1 ORDER BY id DESC LIMIT $2)
