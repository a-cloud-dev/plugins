SELECT o.id, o.collection_id, o.uri, o.uid, o.etag, o.data, o.size, o.component, o.first_start,
       o.last_end, o.is_recurring, o.class, o.created_at, o.modified_at, c.uri AS collection_uri
FROM dav_objects o
JOIN dav_collections c ON c.id = o.collection_id
WHERE c.owner_id = $1 AND c.kind = 'calendar' AND o.uid = $2
ORDER BY c.is_default DESC, c.id
LIMIT 1
