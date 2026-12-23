use std::collections::{BTreeMap, BTreeSet};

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

pub struct Traits(BTreeMap<(&'static str, String), (i64, String)>);

pub fn traits(mirror: Id, uids: &[&str]) -> Result<Traits> {
    type Row = (bool, String, String, String, String, Json<Vec<String>>);
    let rows: Vec<Row> = statement(
        "SELECT starred, letter_first, first, letter_last, last, labels FROM card
         WHERE mirror = $1 AND uid = ANY(ARRAY(SELECT jsonb_array_elements_text($2)))",
    )
    .bind(mirror)
    .bind(Json(json!(uids)))
    .rows()?;
    let mut found = BTreeMap::new();
    let mut count = |kind: &'static str, name: String, place: String| {
        found.entry((kind, name)).or_insert((0, place)).0 += 1;
    };
    for (starred, letter_first, first, letter_last, last, labels) in rows {
        for label in labels.0 {
            count("label", label, String::new());
        }
        if starred {
            count("starred", String::new(), String::new());
            continue;
        }
        count("all", String::new(), String::new());
        count("first", letter_first, first);
        count("last", letter_last, last);
    }
    Ok(Traits(found))
}

pub fn shift(mirror: Id, before: &Traits, after: &Traits) -> Result<()> {
    let mut rows = Vec::new();
    for key in before
        .0
        .keys()
        .chain(after.0.keys())
        .collect::<BTreeSet<_>>()
    {
        let of = |side: &Traits| side.0.get(key).map_or(0, |one| one.0);
        let by = of(after) - of(before);
        let place = after.0.get(key).map(|one| one.1.as_str());
        if by != 0 {
            rows.push(
                json!({"kind": key.0, "name": key.1, "place": place.unwrap_or_default(), "by": by}),
            );
        }
    }
    if rows.is_empty() {
        return Ok(());
    }
    for text in [
        "UPDATE tally t SET count = count + (r.value ->> 'by')::bigint
         FROM jsonb_array_elements($2) r
         WHERE mirror = $1 AND kind = r.value ->> 'kind' AND name = r.value ->> 'name'",
        "INSERT INTO tally (mirror, kind, name, place, count)
         SELECT $1, r.value ->> 'kind', r.value ->> 'name', r.value ->> 'place',
             (r.value ->> 'by')::bigint
         FROM jsonb_array_elements($2) r WHERE (r.value ->> 'by')::bigint > 0 AND NOT EXISTS (
           SELECT 1 FROM tally WHERE mirror = $1
             AND kind = r.value ->> 'kind' AND name = r.value ->> 'name')",
    ] {
        statement(text)
            .bind(mirror)
            .bind(Json(json!(rows)))
            .execute()?;
    }
    statement("DELETE FROM tally WHERE mirror = $1 AND count <= 0")
        .bind(mirror)
        .execute()?;
    Ok(())
}

pub fn recount_all() -> Result<()> {
    let mirrors: Vec<(Id,)> =
        statement("SELECT id FROM mirror ORDER BY seen_at DESC LIMIT 1000").rows()?;
    mirrors.into_iter().try_for_each(|(mirror,)| {
        recount(mirror)?;
        acloud::db::save()
    })
}
