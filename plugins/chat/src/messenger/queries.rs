use super::weight::weighed;

macro_rules! entry {
    () => {
        r#"jsonb_build_object('id', s."event", 'room', s."room", 'person', s."person",
            'kind', CASE WHEN s."emote" THEN 'emote' ELSE s."kind" END, 'whom', s."whom",
            'text', s."text", 'file', coalesce(s."file", (SELECT b."file" FROM "brought" b
                WHERE b."event" = s."event" AND s."kind" = 'encrypted' AND NOT s."redacted"
                ORDER BY (b."file" ->> 'size')::bigint DESC NULLS LAST LIMIT 1)), 'node', s."node",
            'change', CASE WHEN s."kind" = 'encrypted' THEN (SELECT jsonb_build_object('id', c."event", 'cursor',
                c."position", 'at', floor(extract(epoch FROM c."at") * 1000)::bigint, 'sealed', c."text")
                FROM "said" c WHERE c."about" = s."event" AND c."kind" = 'change' AND NOT c."redacted"
                ORDER BY c."position" DESC LIMIT 1) END, 'edited', s."edited", 'redacted', s."redacted",
            'thread', s."root", 'reply_to', s."quoted", 'replies', s."replies",
            'key', CASE WHEN s."person" = $1 THEN s."key" END,
            'to_me', EXISTS (SELECT 1 FROM "mention" n WHERE n."event" = s."event" AND n."person" = $1),
            'sender_name', coalesce((SELECT o."name" FROM "membership" o
                WHERE o."room" = s."room" AND o."person" = s."person"), ''),
            'whom_name', coalesce((SELECT o."name" FROM "membership" o
                WHERE o."room" = s."room" AND o."person" = s."whom"), ''),
            'given', coalesce((SELECT jsonb_agg(jsonb_build_object(
                    'key', r."text", 'person', r."person", 'event', r."event") ORDER BY r."position")
                FROM "said" r WHERE r."about" = s."event" AND r."kind" = 'reaction' AND NOT r."redacted"),
                '[]'::jsonb))"#
    };
}

macro_rules! said {
    ($rest:literal) => {
        concat!(
            r#"SELECT s."position", s."at", "#,
            entry!(),
            r#" AS "entry" FROM "said" s JOIN "membership" m ON m."room" = s."room" AND m."person" = $1
                AND m."state" = 'join' AND s."position" >= m."since" "#,
            $rest
        )
    };
}

pub const BEFORE: &str = weighed!(
    r#"q."position" DESC"#,
    said!(
        r#"WHERE s."room" = $2 AND s."shown" AND s."position" < $3 ORDER BY s."position" DESC LIMIT $4"#
    )
);
pub const AFTER: &str = weighed!(
    r#"q."position""#,
    said!(
        r#"WHERE s."room" = $2 AND s."shown" AND s."position" > $3 ORDER BY s."position" LIMIT $4"#
    )
);
pub const THREAD_BEFORE: &str = weighed!(
    r#"q."position" DESC"#,
    said!(
        r#"WHERE s."room" = $2 AND s."root" = $5 AND s."position" < $3 ORDER BY s."position" DESC LIMIT $4"#
    )
);
pub const THREAD_AFTER: &str = weighed!(
    r#"q."position""#,
    said!(
        r#"WHERE s."room" = $2 AND s."root" = $5 AND s."position" > $3 ORDER BY s."position" LIMIT $4"#
    )
);
pub const NAMED: &str = weighed!(
    r#"q."position""#,
    said!(
        r#"WHERE s."event" = ANY(ARRAY(SELECT jsonb_array_elements_text($2::jsonb)))
        AND s."kind" IN ('message', 'encrypted')"#
    )
);
pub const PLACED: &str = weighed!(
    r#"q."position""#,
    said!(
        r#"WHERE s."room" = $2 AND s."kind" = 'encrypted' AND NOT s."redacted"
        AND s."position" = ANY(ARRAY(SELECT jsonb_array_elements_text($3::jsonb)::bigint))"#
    )
);
pub const CHANGED: &str = weighed!(
    r#"(q."entry" #>> '{change,cursor}')::bigint"#,
    said!(
        r#"JOIN (SELECT c."about", max(c."position") AS "last" FROM "said" c WHERE c."room" = $2 AND c."kind" = 'change'
            AND NOT c."redacted" AND c."position" > $3 GROUP BY c."about") n ON n."about" = s."event"
        WHERE s."room" = $2 AND NOT s."redacted" ORDER BY n."last" LIMIT $4"#
    )
);
pub const FILES: &str = weighed!(
    r#"q."position" DESC"#,
    said!(
        r#"WHERE s."room" = $2 AND s."kind" = 'message' AND (s."blob" IS NOT NULL OR s."node" IS NOT NULL) AND s."position" < $3
        ORDER BY s."position" DESC LIMIT $4"#
    )
);
