use std::collections::{BTreeMap, BTreeSet};

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::text::id_list;

const AT_ONCE: usize = 1_000;

pub struct Counted {
    pub scope: i64,
    pub kind: String,
    pub name: String,
    pub count: i64,
}

pub fn of(scopes: &[i64], kinds: &[&str]) -> Result<Vec<Counted>> {
    let rows: Vec<(i64, String, String, i64)> = statement(
        "SELECT scope, kind, name, count FROM tally
         WHERE scope = ANY(cast(cast($1 AS text) AS bigint[]))
           AND kind = ANY(ARRAY(SELECT jsonb_array_elements_text($2)))
         ORDER BY kind, place COLLATE \"C\", name LIMIT 5000",
    )
    .bind(id_list(scopes))
    .bind(Json(json!(kinds)))
    .rows()?;
    let counted = rows.into_iter().map(|(scope, kind, name, count)| Counted {
        scope,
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

#[derive(Default)]
pub struct Traits(BTreeMap<(i64, &'static str, String), (i64, String)>);

impl Traits {
    fn count(&mut self, scope: i64, kind: &'static str, name: String, place: String) {
        let known = self.0.entry((scope, kind, name)).or_insert((0, place));
        known.0 += 1;
    }
}

pub fn traits(cards: &[Id]) -> Result<Traits> {
    type Row = (i64, bool, String, String, String, String, Json<Vec<String>>);
    let mut found = Traits::default();
    for cards in cards.chunks(AT_ONCE) {
        let rows: Vec<Row> = statement(
            "SELECT scope, starred, letter_first, first, letter_last, last, labels FROM card
             WHERE id = ANY(cast(cast($1 AS text) AS bigint[])) AND scope <> 0",
        )
        .bind(id_list(cards))
        .rows()?;
        for (scope, starred, letter_first, first, letter_last, last, labels) in rows {
            for label in labels.0 {
                found.count(scope, "label", label, String::new());
            }
            if starred {
                found.count(scope, "starred", String::new(), String::new());
                continue;
            }
            found.count(scope, "all", String::new(), String::new());
            found.count(scope, "first", letter_first, first);
            found.count(scope, "last", letter_last, last);
        }
    }
    Ok(found)
}

pub fn shift(before: &Traits, after: &Traits) -> Result<()> {
    let keys: BTreeSet<_> = before.0.keys().chain(after.0.keys()).collect();
    let rows = keys.into_iter().filter_map(|key| {
        let of = |side: &Traits| side.0.get(key).map_or(0, |one| one.0);
        let by = of(after) - of(before);
        let place = after.0.get(key).map(|one| one.1.as_str());
        (by != 0).then(|| {
            json!({"scope": key.0, "kind": key.1, "name": key.2,
                "place": place.unwrap_or_default(), "by": by})
        })
    });
    let rows: Vec<_> = rows.collect();
    if rows.is_empty() {
        return Ok(());
    }
    statement(
        "INSERT INTO tally (book, scope, kind, name, place, count)
         SELECT abs((r.value ->> 'scope')::bigint), (r.value ->> 'scope')::bigint,
           r.value ->> 'kind', r.value ->> 'name', r.value ->> 'place', (r.value ->> 'by')::bigint
         FROM jsonb_array_elements($1) r
         ON CONFLICT (scope, kind, name) DO UPDATE SET count = tally.count + excluded.count",
    )
    .bind(Json(json!(rows)))
    .execute()?;
    statement(
        "DELETE FROM tally WHERE count <= 0
           AND scope IN (SELECT (r.value ->> 'scope')::bigint FROM jsonb_array_elements($1) r)",
    )
    .bind(Json(json!(rows)))
    .execute()?;
    Ok(())
}
