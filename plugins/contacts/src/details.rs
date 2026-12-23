use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::apart;
use crate::books::Books;
use crate::change::{self, Step};
use crate::contacted::Mailed;
use crate::mirror::ids_json;
use crate::record;
use crate::text::fold;
use crate::vcard::{self, Labeled, Patch};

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
    let mirrors: Vec<Id> = own.map(|book| book.mirror).collect();
    let rows: Vec<(String, Id, String)> = statement(
        "SELECT k.key, min(c.id), min(c.name) FROM card_key k JOIN card c ON c.id = k.card
         WHERE k.mirror = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1)))
           AND k.key = ANY(ARRAY(SELECT jsonb_array_elements_text($2)))
         GROUP BY k.key HAVING count(*) = 1 LIMIT 5000",
    )
    .bind(ids_json(&mirrors))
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

pub fn add(books: &Books, id: Id, address: &str) -> Result<()> {
    let address = address.trim();
    if !address.contains('@') {
        return Err(Error::invalid("a mail address has an @"));
    }
    let now = Timestamp::now();
    change::each(books, &Step::new("changed")?, &[id], |plan, book, held| {
        let mut node = held.node()?;
        let mut emails = vcard::fields(&node).emails;
        if emails.iter().any(|one| fold(&one.value) == fold(address)) {
            return Ok(());
        }
        emails.push(Labeled {
            label: "other".to_owned(),
            value: address.to_owned(),
        });
        let patch = Patch {
            emails: Some(emails),
            ..Patch::default()
        };
        vcard::apply(&mut node, patch, now)?;
        plan.save(book, held, &node)
    })?;
    Ok(())
}

pub fn dismiss(books: &Books, person: &str, id: Id, address: &str) -> Result<()> {
    change::card(books, id)?;
    apart::keep_apart(person, &[key_of(id, address)])
}
