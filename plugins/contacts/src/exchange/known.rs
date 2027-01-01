use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::alike::{may_be_one, words};
use crate::books::Books;
use crate::record;
use crate::text::{fold, id_list};
use crate::vcard::Fields;

#[derive(Clone)]
pub struct Alike {
    pub id: Id,
    pub name: String,
    pub is_same: bool,
}

const ALIKE: &str = "SELECT w.key, f.id, f.name
    FROM (SELECT jsonb_array_elements_text($2) AS key) w
    CROSS JOIN LATERAL (SELECT c.id, left(c.name, 200) AS name
        FROM card_key k JOIN card c ON c.id = k.card
        WHERE k.key = w.key AND k.scope = ANY(cast(cast($1 AS text) AS bigint[]))
          AND NOT EXISTS (SELECT 1 FROM change h
            WHERE h.scope = c.scope AND h.uid = c.uid AND h.step = $3)
        ORDER BY c.id LIMIT 5) f";

pub fn alike_before(books: &Books, step: &str, people: &[&Fields]) -> Result<Vec<Option<Alike>>> {
    let keys: Vec<Vec<String>> = people.iter().map(|one| record::keys(one)).collect();
    let rows: Vec<(String, Id, String)> = statement(ALIKE)
        .bind(id_list(&books.scopes()))
        .bind(Json(json!(keys.concat())))
        .bind(step.to_owned())
        .rows()?;
    let mut held: BTreeMap<String, Vec<Alike>> = BTreeMap::new();
    for (key, id, name) in rows {
        held.entry(key).or_default().push(Alike {
            id,
            name,
            is_same: false,
        });
    }
    let found = people.iter().zip(&keys).map(|(person, keys)| {
        let name = words(&person.name);
        let near = keys.iter().filter_map(|key| Some((key, held.get(key)?)));
        let near = near.flat_map(|(key, some)| some.iter().map(move |one| (key, one)));
        near.filter(|(_, one)| may_be_one(&name, &words(&one.name)))
            .map(|(key, one)| Alike {
                is_same: !key.starts_with("n:") && fold(&one.name) == fold(&person.name),
                ..one.clone()
            })
            .max_by_key(|one| one.is_same)
    });
    Ok(found.collect())
}
