use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::books::Books;
use crate::change;
use crate::details::{self, Suits};
use crate::list::{self, ListQuery};
use crate::person;
use crate::photos;
use crate::reached::{self, Contacted};
use crate::text::fold;
use crate::text::id_list;
use crate::vcard::{self, Labeled};

const MOST_SHOWN: usize = 100;

#[acloud::data]
pub struct Mailed {
    pub contact: Option<Id>,
    pub name: String,
    pub address: String,
    pub count: i64,
    pub last: Timestamp,
    pub suits: Option<Suits>,
    pub photo: bool,
}

#[acloud::data]
pub struct Circle {
    pub people: Vec<Mailed>,
}

type Owner = (Id, String);

pub fn owners(books: &Books, people: &[Contacted]) -> Result<BTreeMap<String, Owner>> {
    let keys: Vec<String> = people
        .iter()
        .map(|one| format!("e:{}", fold(&one.address)))
        .collect();
    let rows: Vec<(String, Id, String)> = statement(
        "SELECT k.key, c.id, c.name FROM card_key k JOIN card c ON c.id = k.card
         WHERE k.scope = ANY(cast(cast($1 AS text) AS bigint[]))
           AND k.key = ANY(ARRAY(SELECT jsonb_array_elements_text($2)))
         ORDER BY c.id DESC LIMIT 5000",
    )
    .bind(id_list(&books.scopes()))
    .bind(Json(json!(keys)))
    .rows()?;
    let found = rows.into_iter().map(|(key, id, name)| (key, (id, name)));
    Ok(found.collect())
}

fn circle(books: &Books, person: &str, saved: bool) -> Result<Circle> {
    let people = reached::contacted(person)?;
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
    Ok(Circle { people: shown })
}

pub fn often(books: &Books, person: &str) -> Result<(Circle, Vec<(Id, String)>)> {
    let mut found = circle(books, person, true)?;
    let ids: Vec<Id> = found.people.iter().filter_map(|one| one.contact).collect();
    let faces = photos::faces(&ids)?;
    for one in &mut found.people {
        one.photo = faces.iter().any(|(id, _)| Some(*id) == one.contact);
    }
    Ok((found, faces))
}

pub fn others(books: &Books, person: &str) -> Result<Circle> {
    let mut found = circle(books, person, false)?;
    details::suggest(books, person, &mut found.people)?;
    for one in found.people.iter_mut().filter(|one| one.name.is_empty()) {
        one.name = person::name_in(&one.address);
    }
    Ok(found)
}

pub fn numbers(books: &Books, person: &str, id: Id) -> Result<Vec<Labeled>> {
    let held = change::one(books, id)?;
    if !books.by_scope(held.scope)?.can_write() {
        return Ok(Vec::new());
    }
    let fields = vcard::fields(&held.node()?);
    let addresses: Vec<String> = fields.emails.into_iter().map(|one| one.value).collect();
    let found = reached::numbers(person, &addresses)?;
    details::numbers(person, id, &fields.phones, found)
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
           AND id = ANY(cast(cast($1 AS text) AS bigint[]))
           AND scope = ANY(cast(cast($2 AS text) AS bigint[]))
         ORDER BY 1 LIMIT 5000",
    )
    .bind(id_list(&ids))
    .bind(id_list(&books.scopes()))
    .rows()?;
    Ok(rows.into_iter().map(|(email,)| email).collect())
}
