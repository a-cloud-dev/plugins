use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::apart;
use crate::books::Books;
use crate::change;
use crate::contacted::Mailed;
use crate::journal::Step;
use crate::record;
use crate::text::id_list;
use crate::text::{digits, fold};
use crate::vcard::{self, Labeled, Patch};

const MOST_NUMBERS: usize = 4;

#[acloud::data]
#[derive(Clone)]
pub struct Suits {
    pub id: Id,
    pub name: String,
}

fn key_of(id: Id, address: &str) -> String {
    format!("{id} {}", fold(address))
}

fn namesakes(books: &Books, keys: &[String]) -> Result<BTreeMap<String, Suits>> {
    let own = books.all.iter().filter(|book| book.can_write());
    let scopes: Vec<i64> = own.flat_map(|book| book.scopes()).collect();
    let rows: Vec<(String, Id, String)> = statement(
        "SELECT k.key, min(c.id), min(c.name) FROM card_key k JOIN card c ON c.id = k.card
         WHERE k.scope = ANY(cast(cast($1 AS text) AS bigint[]))
           AND k.key = ANY(ARRAY(SELECT jsonb_array_elements_text($2)))
         GROUP BY k.key HAVING count(*) = 1 LIMIT 5000",
    )
    .bind(id_list(&scopes))
    .bind(Json(json!(keys)))
    .rows()?;
    let found = rows
        .into_iter()
        .map(|(key, id, name)| (key, Suits { id, name }));
    Ok(found.collect())
}

pub fn suggest(books: &Books, person: &str, people: &mut [Mailed]) -> Result<()> {
    let keys: Vec<String> = people
        .iter()
        .filter_map(|one| record::name_key(&one.name))
        .collect();
    if keys.is_empty() {
        return Ok(());
    }
    let known = namesakes(books, &keys)?;
    let dismissed = apart::dismissed(person)?;
    for one in people {
        let suits = record::name_key(&one.name).and_then(|key| known.get(&key));
        one.suits = suits
            .filter(|suits| !dismissed.contains(&key_of(suits.id, &one.address)))
            .cloned();
    }
    Ok(())
}

pub fn numbers(
    person: &str,
    id: Id,
    known: &[Labeled],
    heard: Vec<Labeled>,
) -> Result<Vec<Labeled>> {
    let mut found: Vec<Labeled> = Vec::new();
    for one in heard {
        let mut had = known.iter().chain(&found);
        if !had.any(|had| record::same_number(&had.value, &one.value)) {
            found.push(one);
        }
    }
    if !found.is_empty() {
        let dismissed = apart::dismissed(person)?;
        found.retain(|one| !dismissed.contains(&key_of(id, &one.value)));
        found.truncate(MOST_NUMBERS);
    }
    Ok(found)
}

fn with(mut list: Vec<Labeled>, label: &str, value: &str) -> Vec<Labeled> {
    list.push(Labeled::new(label, value));
    list
}

pub fn add(books: &Books, id: Id, label: &str, value: &str) -> Result<()> {
    let value = value.trim();
    let label = if label.is_empty() { "other" } else { label };
    let is_mail = value.contains('@');
    if !is_mail && digits(value).len() < 3 {
        return Err(Error::invalid("this is neither an address nor a number"));
    }
    let now = Timestamp::now();
    change::each(books, &Step::new("changed")?, &[id], |plan, book, held| {
        let mut node = held.node()?;
        let fields = vcard::fields(&node);
        let mut patch = Patch::default();
        if is_mail {
            if fields
                .emails
                .iter()
                .any(|one| fold(&one.value) == fold(value))
            {
                return Ok(());
            }
            patch.emails = Some(with(fields.emails, label, value));
        } else {
            let mut known = fields.phones.iter();
            if known.any(|one| record::same_number(&one.value, value)) {
                return Ok(());
            }
            patch.phones = Some(with(fields.phones, label, value));
        }
        vcard::apply(&mut node, patch, now)?;
        plan.save(book, held, &node)
    })?;
    Ok(())
}

pub fn dismiss(books: &Books, person: &str, id: Id, address: &str) -> Result<()> {
    change::card(books, id)?;
    apart::keep_apart(person, &[key_of(id, address)])
}
