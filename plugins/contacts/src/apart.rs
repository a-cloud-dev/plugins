use std::collections::BTreeSet;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::books::Books;
use crate::change;
use crate::merge::MOST_MERGED;

pub fn dismissed(person: &str) -> Result<BTreeSet<String>> {
    let rows: Vec<(String,)> = statement("SELECT pair FROM dismissed WHERE person = $1 LIMIT 5000")
        .bind(person.to_owned())
        .rows()?;
    Ok(rows.into_iter().map(|(pair,)| pair).collect())
}

pub fn pair(a: Id, b: Id) -> String {
    format!("{}-{}", a.min(b), a.max(b))
}

pub fn dismiss(books: &Books, person: &str, ids: &[Id]) -> Result<()> {
    if ids.len() > MOST_MERGED {
        return Err(Error::invalid("at most 20 contacts"));
    }
    change::held(books, ids)?;
    let mut pairs = Vec::new();
    for (at, a) in ids.iter().enumerate() {
        pairs.extend(ids[at + 1..].iter().map(|b| pair(*a, *b)));
    }
    keep_apart(person, &pairs)
}

pub fn keep_apart(person: &str, pairs: &[String]) -> Result<()> {
    statement(
        "INSERT INTO dismissed (person, pair)
         SELECT $1, value FROM jsonb_array_elements_text($2) ON CONFLICT DO NOTHING",
    )
    .bind(person.to_owned())
    .bind(Json(json!(pairs)))
    .execute()?;
    Ok(())
}

pub fn dismiss_again(person: &str) -> Result<()> {
    statement("DELETE FROM dismissed WHERE person = $1")
        .bind(person.to_owned())
        .execute()?;
    Ok(())
}
