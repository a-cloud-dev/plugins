use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::books::Books;
use crate::contacted;
use crate::reached::{self, Contacted};
use crate::text::id_list;
use crate::text::{fold, words};
use crate::{shelf, vcard};

const MOST_FOUND: usize = 50;
const MOST_ASKED: usize = 50;
const CANDIDATES: i64 = 60;
const FAR: usize = 5;

pub struct Person {
    pub name: String,
    pub address: String,
}

fn is_address(text: &str) -> bool {
    let has_two_sides = text
        .split_once('@')
        .is_some_and(|(name, host)| !name.is_empty() && !host.is_empty() && !host.contains('@'));
    has_two_sides && !text.contains(|c: char| c.is_whitespace() || c.is_control() || c == ',')
}

fn addresses(ids: &[Id]) -> Result<BTreeMap<Id, Vec<String>>> {
    let cards = shelf::held(ids)?.into_iter().filter_map(|old| {
        let fields = vcard::fields(&old.node().ok()?);
        let emails = fields.emails.into_iter();
        let emails = emails.map(|one| one.value.trim().to_owned());
        Some((old.id, emails.filter(|one| is_address(one)).collect()))
    });
    Ok(cards.collect())
}

fn candidates(books: &Books, wanted: &[String]) -> Result<Vec<(Id, String)>> {
    let first = wanted.first().cloned().unwrap_or_default();
    statement(
        "SELECT id, name FROM card
         WHERE scope = ANY(cast(cast($1 AS text) AS bigint[]))
           AND email <> '' AND strpos(haystack, $2) > 0
           AND NOT EXISTS (SELECT 1 FROM jsonb_array_elements_text($3) w
                 WHERE strpos(haystack, w.value) = 0)
         ORDER BY CASE WHEN starts_with(first, $2) THEN 0
               WHEN starts_with(last, $2) THEN 1
               WHEN strpos(first, $2) > 0 OR starts_with(lower(email), $2) THEN 2 ELSE 3 END,
             starred DESC, first COLLATE \"C\", id LIMIT $4",
    )
    .bind(id_list(&books.scopes()))
    .bind(first)
    .bind(Json(json!(wanted)))
    .bind(CANDIDATES)
    .rows()
}

fn distance(name: &str, address: &str, wanted: &[String]) -> usize {
    let (name, address) = (fold(name), fold(address));
    let starts_a_word = |word: &String| {
        name.split([' ', '-', '('])
            .any(|part| part.starts_with(word.as_str()))
    };
    if name.starts_with(&wanted.join(" ")) {
        0
    } else if wanted.iter().all(starts_a_word) {
        1
    } else if wanted.iter().all(|word| address.starts_with(word.as_str())) {
        2
    } else if wanted.iter().all(|word| address.contains(word.as_str())) {
        3
    } else if wanted
        .iter()
        .all(|word| name.contains(word.as_str()) || address.contains(word.as_str()))
    {
        4
    } else {
        FAR
    }
}

fn most_written_to(
    books: &Books,
    mut people: Vec<Contacted>,
    how_many: usize,
) -> Result<Vec<Person>> {
    people.truncate(how_many);
    let owners = contacted::owners(books, &people)?;
    let named = people.into_iter().map(|one| {
        let owner = owners.get(&format!("e:{}", fold(&one.address)));
        Person {
            name: owner.map_or(one.name, |(_, name)| name.clone()),
            address: one.address,
        }
    });
    Ok(named.collect())
}

fn saved(books: &Books, wanted: &[String]) -> Result<Vec<Person>> {
    let people = candidates(books, wanted)?;
    let ids: Vec<Id> = people.iter().map(|(id, _)| *id).collect();
    let mut held = addresses(&ids)?;
    let mut lines = Vec::new();
    for (id, name) in people {
        for address in held.remove(&id).unwrap_or_default() {
            let name = name.clone();
            lines.push(Person { name, address });
        }
    }
    Ok(lines)
}

pub fn find(books: &Books, person: &str, asked: &str, how_many: usize) -> Result<Vec<Person>> {
    let wanted = words(asked);
    let how_many = how_many.min(MOST_FOUND);
    if how_many == 0 {
        return Ok(Vec::new());
    }
    let reached = reached::contacted(person)?;
    if wanted.is_empty() {
        return most_written_to(books, reached, how_many);
    }
    let mut lines = saved(books, &wanted)?;
    let counts: BTreeMap<String, i64> = reached
        .iter()
        .map(|one| (one.address.clone(), one.count))
        .collect();
    let others = reached.into_iter().map(|one| Person {
        name: one.name,
        address: one.address,
    });
    lines.extend(others.filter(|one| distance(&one.name, &one.address, &wanted) < FAR));
    lines.sort_by_cached_key(|one| {
        let count = counts.get(&one.address.to_lowercase()).copied();
        let place = distance(&one.name, &one.address, &wanted);
        (place, Reverse(count.unwrap_or_default()))
    });
    let mut seen = BTreeSet::new();
    lines.retain(|one| seen.insert(one.address.to_lowercase()));
    lines.truncate(how_many);
    Ok(lines)
}

pub fn known(books: &Books, asked: Vec<String>) -> Result<Vec<String>> {
    if asked.len() > MOST_ASKED {
        return Err(Error::invalid("ask for at most 50 addresses at once"));
    }
    let keys: Vec<String> = asked
        .iter()
        .map(|address| format!("e:{}", fold(address.trim())))
        .collect();
    let rows: Vec<(Id,)> = statement(
        "SELECT DISTINCT ON (k.key, k.scope) k.card FROM card_key k
         WHERE k.scope = ANY(cast(cast($1 AS text) AS bigint[]))
           AND k.key = ANY(ARRAY(SELECT jsonb_array_elements_text($2)))
         ORDER BY k.key, k.scope, k.card LIMIT 500",
    )
    .bind(id_list(&books.scopes()))
    .bind(Json(json!(keys)))
    .rows()?;
    let ids: Vec<Id> = rows.into_iter().map(|(id,)| id).collect();
    let held = addresses(&ids)?.into_values().flatten();
    let held: BTreeSet<String> = held.map(|one| one.to_lowercase()).collect();
    let is_held = |address: &String| held.contains(&address.trim().to_lowercase());
    Ok(asked.into_iter().filter(is_held).collect())
}
