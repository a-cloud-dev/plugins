use std::collections::{BTreeSet, HashMap};

use acloud::prelude::*;

pub fn of<'a>(people: impl Iterator<Item = &'a str>) -> Result<HashMap<String, String>> {
    let ids: BTreeSet<&str> = people.collect();
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let ids: Vec<String> = ids.into_iter().map(str::to_owned).collect();
    let mut known: HashMap<String, String> = acloud::people(&ids)?
        .into_iter()
        .map(|person| (person.id, person.name))
        .collect();
    let missing: Vec<String> = ids
        .into_iter()
        .filter(|id| !known.contains_key(id))
        .collect();
    if !missing.is_empty() {
        let found: Vec<(String, String)> = acloud::db::statement(
            r#"SELECT "person", max("name") FROM "membership"
                WHERE "person" = ANY(ARRAY(SELECT jsonb_array_elements_text($1::jsonb)))
                GROUP BY "person""#,
        )
        .bind(Json(missing))
        .rows()?;
        known.extend(found);
    }
    Ok(known)
}

pub fn named(known: &HashMap<String, String>, person: &str) -> String {
    known
        .get(person)
        .filter(|name| !name.is_empty())
        .cloned()
        .unwrap_or_else(|| person.to_owned())
}
