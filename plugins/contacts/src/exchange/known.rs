use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::alike::{may_be_one, words};
use crate::books::Books;
use crate::record;
use crate::text::id_list;
use crate::vcard::Fields;

#[derive(Clone)]
pub struct Alike {
    pub id: Id,
    pub name: String,
}

const ALIKE: &str = "SELECT w.key, f.id, f.name
    FROM (SELECT jsonb_array_elements_text($2) AS key) w
    CROSS JOIN LATERAL (SELECT c.id, left(c.name, 200) AS name
        FROM card_key k JOIN card c ON c.id = k.card
        WHERE k.key = w.key AND k.scope = ANY(cast(cast($1 AS text) AS bigint[]))
        ORDER BY c.id LIMIT 5) f";

pub fn alike(books: &Books, people: &[&Fields]) -> Result<Vec<Option<Alike>>> {
    let keys: Vec<Vec<String>> = people.iter().map(|one| record::keys(one)).collect();
    let rows: Vec<(String, Id, String)> = statement(ALIKE)
        .bind(id_list(&books.scopes()))
        .bind(Json(json!(keys.concat())))
        .rows()?;
    let mut held: BTreeMap<String, Vec<Alike>> = BTreeMap::new();
    for (key, id, name) in rows {
        held.entry(key).or_default().push(Alike { id, name });
    }
    let found = people.iter().zip(&keys).map(|(person, keys)| {
        let name = words(&person.name);
        let mut near = keys.iter().filter_map(|key| held.get(key)).flatten();
        near.find(|one| may_be_one(&name, &words(&one.name)))
            .cloned()
    });
    Ok(found.collect())
}
