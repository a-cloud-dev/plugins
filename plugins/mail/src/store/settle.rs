use acloud::db::statement;
use acloud::prelude::*;

use super::turn::{Turn, numbers};

const HEADS: &str = "WITH spots AS (
        SELECT l.talk, p.folder, f.kind, l.id, l.arrived_at, p.seen, p.flagged
        FROM letter l JOIN slot p ON p.letter = l.id JOIN shelf f ON f.id = p.folder
        WHERE l.talk = ANY(cast(cast($2 AS text) AS bigint[]))
    ), everywhere AS (
        SELECT talk, folder, id, arrived_at, seen, flagged FROM spots
        UNION ALL
        SELECT talk, 0, id, arrived_at, seen, flagged FROM spots WHERE kind NOT IN ('spam', 'trash')
    ), fresh AS (
        SELECT talk, folder, max(arrived_at) AS latest_at, count(DISTINCT id) AS letters,
            count(DISTINCT id) FILTER (WHERE NOT seen) AS unread, bool_or(flagged) AS starred
        FROM everywhere GROUP BY talk, folder
    ), old AS (
        SELECT talk, folder, letters, unread FROM head
        WHERE talk = ANY(cast(cast($2 AS text) AS bigint[]))
    ), gone AS (
        DELETE FROM head h WHERE h.talk = ANY(cast(cast($2 AS text) AS bigint[]))
        AND NOT EXISTS (SELECT 1 FROM fresh n WHERE n.talk = h.talk AND n.folder = h.folder)
        RETURNING h.id
    ), kept AS (
        INSERT INTO head (person, folder, talk, latest_at, letters, unread, starred)
        SELECT $1, folder, talk, latest_at, letters, unread, starred FROM fresh ORDER BY talk, folder
        ON CONFLICT (talk, folder) DO UPDATE SET latest_at = excluded.latest_at,
            letters = excluded.letters, unread = excluded.unread, starred = excluded.starred
        RETURNING id
    ), changed AS (
        SELECT folder, cast(sum(letters) AS bigint) AS letters, cast(sum(unread) AS bigint) AS unread
        FROM (SELECT folder, letters, unread FROM fresh
            UNION ALL SELECT folder, -letters, -unread FROM old) both_sides
        WHERE folder > 0 GROUP BY folder
    )
    UPDATE shelf f SET total = f.total + c.letters, unread = f.unread + c.unread
    FROM changed c WHERE f.id = c.folder AND (c.letters <> 0 OR c.unread <> 0)";

const TAGS: &str = "WITH spots AS (
        SELECT l.talk, p.folder, f.kind, l.arrived_at, p.keywords
        FROM letter l JOIN slot p ON p.letter = l.id JOIN shelf f ON f.id = p.folder
        WHERE l.talk = ANY(cast(cast($2 AS text) AS bigint[])) AND jsonb_array_length(p.keywords) > 0
    ), everywhere AS (
        SELECT talk, folder, arrived_at, keywords FROM spots
        UNION ALL
        SELECT talk, 0, arrived_at, keywords FROM spots WHERE kind NOT IN ('spam', 'trash')
    ), named AS (
        SELECT e.talk, e.folder, word FROM everywhere e
        CROSS JOIN LATERAL jsonb_array_elements_text(e.keywords) word GROUP BY 1, 2, 3
    ), fresh AS (
        SELECT n.talk, n.folder, n.word, h.latest_at FROM named n
        JOIN head h ON h.talk = n.talk AND h.folder = n.folder
    ), gone AS (
        DELETE FROM tag t WHERE t.talk = ANY(cast(cast($2 AS text) AS bigint[]))
        AND NOT EXISTS (SELECT 1 FROM fresh n
            WHERE n.talk = t.talk AND n.folder = t.folder AND n.word = t.keyword)
        RETURNING t.id
    )
    INSERT INTO tag (person, folder, talk, keyword, latest_at)
    SELECT $1, folder, talk, word, latest_at FROM fresh ORDER BY talk, folder, word
    ON CONFLICT (talk, folder, keyword) DO UPDATE SET latest_at = excluded.latest_at";

pub fn settle(turn: &Turn, talks: &[i64]) -> Result<()> {
    let mut talks = talks.to_vec();
    talks.sort_unstable();
    talks.dedup();
    if talks.is_empty() {
        return Ok(());
    }
    let listed = numbers(&talks);
    for text in [HEADS, TAGS] {
        statement(text)
            .bind(turn.person.clone())
            .bind(listed.clone())
            .execute()?;
    }
    statement("UPDATE talk SET seq = $1 WHERE id = ANY(cast(cast($2 AS text) AS bigint[]))")
        .bind(turn.seq)
        .bind(listed)
        .execute()?;
    Ok(())
}
