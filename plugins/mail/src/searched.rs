use acloud::prelude::*;

use crate::tables::{NewSearched, Searched};

const KEPT: usize = 10;
const LONGEST: usize = 200;

fn own(person: &str) -> Result<Vec<Searched>> {
    Searched::query()
        .filter(Searched::PERSON.eq(person.to_owned()))
        .order_by_desc(Searched::ID)
        .all()
}

pub fn all(person: &str) -> Result<Vec<String>> {
    Ok(own(person)?.into_iter().map(|row| row.words).collect())
}

pub fn keep(person: &str, words: &str) -> Result<Vec<String>> {
    let words: String = words.trim().chars().take(LONGEST).collect();
    if words.is_empty() {
        return all(person);
    }
    let (same, others): (Vec<_>, Vec<_>) =
        own(person)?.into_iter().partition(|row| row.words == words);
    let gone = same.iter().chain(others.iter().skip(KEPT - 1));
    for row in gone {
        Searched::delete(row.id)?;
    }
    Searched::insert(NewSearched {
        person: person.to_owned(),
        words: words.clone(),
    })?;
    let rest = others.into_iter().take(KEPT - 1).map(|row| row.words);
    Ok(std::iter::once(words).chain(rest).collect())
}

pub fn forget(person: &str) -> Result<()> {
    for row in own(person)? {
        Searched::delete(row.id)?;
    }
    Ok(())
}
