use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::mirror::ids_json;

const COUNT: &str = "INSERT INTO tally (mirror, kind, name, place, count)
    SELECT $1, CASE WHEN whole = 3 THEN 'all' WHEN whole = 1 THEN 'first' ELSE 'last' END,
        coalesce(letter_first, letter_last, ''),
        CASE WHEN whole = 1 THEN place_first WHEN whole = 2 THEN place_last ELSE '' END, count
    FROM (
      SELECT GROUPING(letter_first, letter_last) AS whole, letter_first, letter_last,
          min(first COLLATE \"C\") AS place_first, min(last COLLATE \"C\") AS place_last,
          count(*) AS count
      FROM card WHERE mirror = $1 AND NOT starred
      GROUP BY GROUPING SETS ((letter_first), (letter_last), ())) counted
    WHERE count > 0
    UNION ALL
    SELECT $1, 'starred', '', '', count(*) FROM card WHERE mirror = $1 AND starred
    UNION ALL
    SELECT $1, 'label', l.value, '', count(*)
    FROM card c, jsonb_array_elements_text(c.labels) l
    WHERE c.mirror = $1 AND c.labels <> '[]' GROUP BY l.value";

pub struct Counted {
    pub mirror: Id,
    pub kind: String,
    pub name: String,
    pub count: i64,
}

pub fn recount(mirror: Id) -> Result<()> {
    statement("DELETE FROM tally WHERE mirror = $1")
        .bind(mirror)
        .execute()?;
    statement(COUNT).bind(mirror).execute()?;
    Ok(())
}

pub fn of(mirrors: &[Id], kinds: &[&str]) -> Result<Vec<Counted>> {
    let rows: Vec<(Id, String, String, i64)> = statement(
        "SELECT mirror, kind, name, count FROM tally
         WHERE mirror = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1)))
           AND kind = ANY(ARRAY(SELECT jsonb_array_elements_text($2)))
         ORDER BY kind, place COLLATE \"C\", name LIMIT 5000",
    )
    .bind(ids_json(mirrors))
    .bind(Json(json!(kinds)))
    .rows()?;
    let counted = rows.into_iter().map(|(mirror, kind, name, count)| Counted {
        mirror,
        kind,
        name,
        count,
    });
    Ok(counted.collect())
}

pub fn total(counted: &[Counted]) -> i64 {
    let whole = counted
        .iter()
        .filter(|one| matches!(one.kind.as_str(), "all" | "starred"));
    whole.map(|one| one.count).sum()
}

pub fn traits(mirror: Id, uids: &[&str]) -> Result<Vec<(String, String)>> {
    statement(
        "SELECT uid, jsonb_build_array(starred, letter_first, letter_last, labels)::text FROM card
         WHERE mirror = $1 AND uid = ANY(ARRAY(SELECT jsonb_array_elements_text($2))) ORDER BY uid",
    )
    .bind(mirror)
    .bind(Json(json!(uids)))
    .rows()
}
