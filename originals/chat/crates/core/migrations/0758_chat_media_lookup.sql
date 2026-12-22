CREATE INDEX chat_events_media_url ON chat_events ((content ->> 'url')) WHERE content ? 'url';
CREATE INDEX chat_events_media_file ON chat_events ((content -> 'file' ->> 'url')) WHERE content -> 'file' ? 'url';
