use acloud::prelude::*;

use crate::dates::Yearly;
use crate::tables::NewCard;
use crate::text::{MOST_INDEXED, digits, fold, letter, sort_key};
use crate::vcard::{self, Fields, Node};
use crate::{numbers, photos, text};

const MOST_HAYSTACK: usize = 6_000;
const SAME_DIGITS: usize = 7;

pub struct Place {
    pub book: Id,
    pub uid: String,
    pub etag: String,
    pub turn: i64,
    pub now: Timestamp,
}

pub fn haystack(fields: &Fields) -> String {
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
        add(&numbers::marked(&entry.value));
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
    found.retain(|key| key.len() <= MOST_INDEXED);
    found.sort_unstable();
    found.dedup();
    found
}

fn first(list: &[vcard::Labeled]) -> String {
    list.first()
        .map(|entry| entry.value.clone())
        .unwrap_or_default()
}

fn of_fields(place: Place, fields: Fields) -> NewCard {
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
    let known = fields.labels.iter().filter(|name| vcard::is_label(name));
    let labels = known.cloned().collect();
    let born = Yearly::parse(&fields.birthday);
    NewCard {
        book: place.book,
        scope: place.book.get(),
        uri: String::new(),
        uid: place.uid,
        etag: place.etag,
        turn: place.turn,
        private: false,
        size: 0,
        data: String::new(),
        picture_at: 0,
        picture_size: 0,
        photo: None,
        changed_at: place.now,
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
        labels: Json(labels),
    }
}

pub fn is_person(node: &Node) -> bool {
    let kinds = ["KIND", "X-ADDRESSBOOKSERVER-KIND"];
    !kinds
        .iter()
        .any(|name| vcard::first_text(node, name).eq_ignore_ascii_case("group"))
}

fn number(count: usize) -> Result<i32> {
    i32::try_from(count).map_err(|_| Error::invalid("this contact is too large"))
}

pub fn read(place: Place, mut node: Node, data: String) -> Result<NewCard> {
    let size = number(data.len())?;
    let private = vcard::is_private(&node);
    let scope = match (is_person(&node), private) {
        (false, _) => 0,
        (true, true) => -place.book.get(),
        (true, false) => place.book.get(),
    };
    let picture = vcard::take_picture(&mut node);
    let cut = picture
        .as_ref()
        .and_then(|_| vcard::picture_place(&data, &node));
    let (picture_at, picture_size) = cut.unwrap_or_default();
    Ok(NewCard {
        scope,
        private,
        size,
        data,
        picture_at: number(picture_at)?,
        picture_size: number(picture_size)?,
        photo: picture.as_ref().map(photos::keep).transpose()?,
        ..of_fields(place, vcard::fields(&node))
    })
}
