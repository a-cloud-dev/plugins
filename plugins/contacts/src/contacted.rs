use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::books::Books;
use crate::change;
use crate::details::{self, Suits};
use crate::list::{self, ListQuery};
use crate::mailbox::{self, Contacted, Letter};
use crate::mirror::ids_json;
use crate::photos;
use crate::text::fold;
use crate::vcard::{self, Labeled};

const MOST_SHOWN: usize = 100;

#[acloud::data]
pub struct Mailed {
    pub contact: Option<Id>,
    pub name: String,
    pub address: String,
    pub count: u64,
    pub last: Timestamp,
    pub suits: Option<Suits>,
    pub photo: bool,
}

#[acloud::data]
pub struct Circle {
    pub known: bool,
    pub people: Vec<Mailed>,
}

type Owner = (Id, String);

fn owners(books: &Books, people: &[Contacted]) -> Result<BTreeMap<String, Owner>> {
    let keys: Vec<String> = people
        .iter()
        .map(|one| format!("e:{}", fold(&one.address)))
        .collect();
    let rows: Vec<(String, Id, String)> = statement(
        "SELECT k.key, c.id, c.name FROM card_key k JOIN card c ON c.id = k.card
         WHERE k.mirror = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1)))
           AND k.key = ANY(ARRAY(SELECT jsonb_array_elements_text($2)))
         ORDER BY c.id DESC LIMIT 5000",
    )
    .bind(ids_json(&books.mirrors()))
    .bind(Json(json!(keys)))
    .rows()?;
    let found = rows.into_iter().map(|(key, id, name)| (key, (id, name)));
    Ok(found.collect())
}

fn circle(books: &Books, saved: bool) -> Result<Circle> {
    let Some(people) = mailbox::contacted()? else {
        return Ok(Circle {
            known: false,
            people: Vec::new(),
        });
    };
    let owners = owners(books, &people)?;
    let mut shown: Vec<Mailed> = Vec::new();
    for one in people {
        let owner = owners.get(&format!("e:{}", fold(&one.address)));
        if owner.is_some() != saved {
            continue;
        }
        let contact = owner.map(|(id, _)| *id);
        if let Some(known) = shown
            .iter_mut()
            .find(|known| saved && known.contact == contact)
        {
            known.count += one.count;
            known.last = known.last.max(one.last);
            continue;
        }
        shown.push(Mailed {
            contact,
            name: owner.map_or(one.name, |(_, name)| name.clone()),
            address: one.address,
            count: one.count,
            last: one.last,
            suits: None,
            photo: false,
        });
    }
    shown.sort_by_key(|one| std::cmp::Reverse((one.count, one.last)));
    shown.truncate(MOST_SHOWN);
    Ok(Circle {
        known: true,
        people: shown,
    })
}

pub fn often(books: &Books) -> Result<(Circle, Vec<(Id, String)>)> {
    let mut found = circle(books, true)?;
    let ids: Vec<Id> = found.people.iter().filter_map(|one| one.contact).collect();
    let faces = photos::faces(&ids)?;
    for one in &mut found.people {
        one.photo = faces.iter().any(|(id, _)| Some(*id) == one.contact);
    }
    Ok((found, faces))
}

pub fn others(books: &Books, person: &str) -> Result<Circle> {
    let mut found = circle(books, false)?;
    details::suggest(books, person, &mut found.people)?;
    Ok(found)
}

#[acloud::data]
pub struct Letters {
    pub letters: Vec<Letter>,
    pub numbers: Vec<Labeled>,
}

pub fn letters(books: &Books, person: &str, id: Id) -> Result<Letters> {
    let held = change::one(books, id)?;
    let fields = vcard::fields(&held.node()?);
    let addresses: Vec<String> = fields.emails.into_iter().map(|one| one.value).collect();
    let letters = mailbox::letters(&addresses)?;
    let numbers = if books.by_mirror(held.mirror)?.can_write() {
        let texts = mailbox::written_by(&addresses, &letters).unwrap_or_else(|error| {
            acloud::log::warn!("mails of a contact could not be read: {:?}", error.kind());
            Vec::new()
        });
        details::numbers(person, id, &fields.phones, &texts)?
    } else {
        Vec::new()
    };
    Ok(Letters { letters, numbers })
}

pub fn addresses(books: &Books, label: &str, ids: &[Id]) -> Result<Vec<String>> {
    let ids = if label.is_empty() {
        ids.to_vec()
    } else {
        let query = ListQuery {
            label: label.to_owned(),
            ..ListQuery::default()
        };
        list::every_id(books, &query)?
    };
    let rows: Vec<(String,)> = statement(
        "SELECT DISTINCT email COLLATE \"C\" FROM card WHERE email <> ''
           AND id = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1)))
           AND mirror = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($2)))
         ORDER BY 1 LIMIT 5000",
    )
    .bind(ids_json(&ids))
    .bind(ids_json(&books.mirrors()))
    .rows()?;
    Ok(rows.into_iter().map(|(email,)| email).collect())
}
