use acloud::prelude::*;

use crate::dates::Yearly;
use crate::shelf::Entry;
use crate::tables::NewCard;
use crate::text::{digits, fold, letter, sort_key};
use crate::vcard::{self, Fields, Node};
use crate::{photos, text};

const MOST_HAYSTACK: usize = 6_000;
const SAME_DIGITS: usize = 7;

pub struct Record {
    pub card: NewCard,
    pub data: String,
}

pub struct Place {
    pub mirror: Id,
    pub round: i32,
    pub is_own: bool,
    pub now: Timestamp,
}

fn haystack(fields: &Fields) -> String {
    let mut found = String::new();
    let mut add = |part: &str| {
        if !part.is_empty() && found.len() < MOST_HAYSTACK {
            found.push_str(part);
            found.push(' ');
        }
    };
    for part in [
        &fields.name,
        &fields.given,
        &fields.middle,
        &fields.family,
        &fields.nickname,
        &fields.phonetic_given,
        &fields.phonetic_family,
        &fields.file_as,
        &fields.company,
        &fields.department,
        &fields.job,
    ] {
        add(part);
    }
    for entry in fields.lists().into_iter().flatten() {
        add(&entry.value);
    }
    for entry in &fields.phones {
        add(&digits(&entry.value));
    }
    for part in fields.addresses.iter().flat_map(|entry| entry.parts()) {
        add(part);
    }
    fields.labels.iter().for_each(|label| add(label));
    add(&fields.birthday);
    add(&fields.notes);
    fold(text::cut(&found, MOST_HAYSTACK))
}

pub fn name_key(name: &str) -> Option<String> {
    let name = fold(name);
    let mut words: Vec<&str> = name.split_whitespace().collect();
    if words.len() < 2 {
        return None;
    }
    words.sort_unstable();
    Some(format!("n:{}", words.join(" ")))
}

pub fn same_number(a: &str, b: &str) -> bool {
    let end = |text: &str| {
        let number = digits(text);
        number[number.len().saturating_sub(SAME_DIGITS)..].to_owned()
    };
    end(a) == end(b)
}

pub fn keys(fields: &Fields) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for entry in &fields.emails {
        found.push(format!("e:{}", fold(entry.value.trim())));
    }
    for entry in &fields.phones {
        let number = digits(&entry.value);
        if number.len() >= SAME_DIGITS {
            found.push(format!("p:{}", &number[number.len() - SAME_DIGITS..]));
        }
    }
    found.extend(name_key(&fields.name));
    found.sort_unstable();
    found.dedup();
    found
}

fn first(list: &[vcard::Labeled]) -> String {
    list.first()
        .map(|entry| entry.value.clone())
        .unwrap_or_default()
}

fn nameless(place: &Place, object: &Entry) -> NewCard {
    let key = sort_key(&[]);
    NewCard {
        mirror: place.mirror,
        uid: object.uid.clone(),
        etag: object.etag.clone(),
        round: place.round,
        name: String::new(),
        letter_first: letter(&key),
        letter_last: letter(&key),
        first: key.clone(),
        last: key,
        company: String::new(),
        department: String::new(),
        job: String::new(),
        email: String::new(),
        phone: String::new(),
        city: String::new(),
        starred: false,
        photo: None,
        birthday: None,
        birth_year: None,
        labels: Json(Vec::new()),
        keys: Json(Vec::new()),
        haystack: String::new(),
        updated_at: place.now,
    }
}

fn of_fields(empty: NewCard, fields: Fields) -> NewCard {
    let is_company = vcard::composed(&fields).is_empty();
    let shown = match fields.name.trim() {
        "" => vcard::shown_name(&fields),
        name => name.to_owned(),
    };
    let is_filed = !fields.file_as.trim().is_empty();
    let first_key = if is_filed {
        sort_key(&[&fields.file_as])
    } else if is_company {
        sort_key(&[&shown])
    } else {
        sort_key(&[&fields.given, &fields.middle, &fields.family])
    };
    let last_key = if is_filed || is_company || fields.family.trim().is_empty() {
        first_key.clone()
    } else {
        sort_key(&[&fields.family, &fields.given, &fields.middle])
    };
    let born = Yearly::parse(&fields.birthday);
    NewCard {
        letter_first: letter(&first_key),
        letter_last: letter(&last_key),
        first: first_key,
        last: last_key,
        email: first(&fields.emails),
        phone: first(&fields.phones),
        city: fields
            .addresses
            .first()
            .map(|entry| entry.city.clone())
            .unwrap_or_default(),
        birthday: born.and_then(|day| i32::try_from(day.month * 100 + day.day).ok()),
        birth_year: born.and_then(|day| i32::try_from(day.year?).ok()),
        haystack: haystack(&fields),
        keys: Json(keys(&fields)),
        name: shown,
        company: fields.company,
        department: fields.department,
        job: fields.job,
        starred: fields.starred,
        labels: Json(fields.labels),
        ..empty
    }
}

pub fn is_person(node: &Node) -> bool {
    let kinds = ["KIND", "X-ADDRESSBOOKSERVER-KIND"];
    !kinds
        .iter()
        .any(|name| vcard::first_text(node, name).eq_ignore_ascii_case("group"))
}

pub fn read(place: &Place, object: &Entry) -> Result<Option<Record>> {
    let empty = nameless(place, object);
    let Ok(mut node) = vcard::parse(&object.data) else {
        return Ok(Some(Record {
            card: empty,
            data: String::new(),
        }));
    };
    let class = vcard::first_text(&node, "CLASS").to_uppercase();
    let is_hidden = !place.is_own && ["PRIVATE", "CONFIDENTIAL"].contains(&class.as_str());
    if is_hidden || !is_person(&node) {
        return Ok(None);
    }
    let photo = vcard::take_picture(&mut node)
        .map(|picture| photos::keep(&picture))
        .transpose()?;
    Ok(Some(Record {
        card: NewCard {
            photo,
            ..of_fields(empty, vcard::fields(&node))
        },
        data: node.render(),
    }))
}
