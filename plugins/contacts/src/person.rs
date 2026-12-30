use std::collections::BTreeSet;

use acloud::ErrorKind;
use acloud::prelude::*;
use acloud::serde_json::{Map, Value, to_value};
use serde::{Deserialize, Serialize};

use crate::books::Books;
use crate::change::{self, Plan, Reached, new_uid};
use crate::hidden;
use crate::history;
use crate::journal::Step;
use crate::language::refuse;
use crate::photos::{self, MOST_BYTES};
use crate::shelf::Held;
use crate::vcard::{self, Fields, Node, Patch, Picture};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Edit {
    pub patch: Patch,
    pub photo: Option<String>,
    pub version: String,
    pub force: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Draft {
    pub fields: Fields,
    pub photo: Option<String>,
    pub book: String,
}

pub enum Saved {
    Done,
    Clash(Vec<String>),
}

#[acloud::data]
pub struct Shown {
    pub id: Id,
    pub version: String,
    pub book: String,
    pub book_name: String,
    pub can_write: bool,
    pub fields: Value,
    pub photo: bool,
    pub updated_at: Timestamp,
    pub reference: String,
    pub damaged: bool,
    pub hidden: bool,
}

impl Shown {
    pub fn addresses(&self) -> Vec<String> {
        let emails = self.fields["emails"].as_array().into_iter().flatten();
        let values = emails.filter_map(|one| one["value"].as_str());
        values.map(str::to_owned).collect()
    }
}

fn take_photo(node: &mut Node, address: &str) -> Result<()> {
    if address.is_empty() {
        vcard::set_picture(node, None);
        return Ok(());
    }
    let picture = Picture::from_address(address).filter(|one| one.bytes.len() <= MOST_BYTES);
    let picture = picture.ok_or_else(|| {
        refuse(
            "Use a JPEG, PNG, GIF or WebP picture of at most 600 KB",
            "Nimm ein Bild als JPEG, PNG, GIF oder WebP mit höchstens 600 KB",
        )
    })?;
    vcard::set_picture(node, Some(&picture));
    Ok(())
}

pub fn find(books: &Books, id: Id) -> Result<Option<Shown>> {
    match show(books, id) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        shown => shown.map(Some),
    }
}

pub fn show(books: &Books, id: Id) -> Result<Shown> {
    let card = change::card(books, id)?;
    let held = change::one(books, id)?;
    let book = books.by_scope(card.scope)?;
    let node = held.node().ok();
    let fields = node.as_ref().map_or_else(
        || Fields {
            name: card.name.clone(),
            ..Fields::default()
        },
        vcard::fields,
    );
    Ok(Shown {
        id,
        version: card.etag,
        book: book.held.id.clone(),
        book_name: book.held.name.clone(),
        can_write: book.can_write() && node.is_some(),
        fields: to_value(fields)?,
        photo: card.photo.is_some(),
        updated_at: card.changed_at,
        reference: reference(&book.held.id, &held.uid),
        damaged: node.is_none(),
        hidden: hidden::is_hidden(&me()?.id, id)?,
    })
}

pub fn reference(book: &str, uid: &str) -> String {
    let mut out = format!("/person?book={book}&uid=");
    for byte in uid.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn as_map(fields: &Fields) -> Result<Map<String, Value>> {
    match to_value(fields)? {
        Value::Object(map) => Ok(map),
        _ => Err(Error::internal("fields are an object")),
    }
}

fn clashes(held: &Held, now: &Fields, edit: &Edit) -> Result<Vec<String>> {
    if edit.force || edit.version.is_empty() || edit.version == held.etag {
        return Ok(Vec::new());
    }
    let wanted = as_map(&edit.patch.clone().onto(now.clone()))?;
    let now = as_map(now)?;
    let Some(seen) = history::version(held.scope, &held.uid, &edit.version)? else {
        let differ = now
            .iter()
            .filter(|(name, value)| wanted.get(*name) != Some(value));
        return Ok(differ.map(|(name, _)| name.clone()).collect());
    };
    let seen = as_map(&vcard::fields(&seen))?;
    let found = now
        .iter()
        .filter(|(name, value)| wanted.get(*name) != Some(value) && seen.get(*name) != Some(value));
    Ok(found.map(|(name, _)| name.clone()).collect())
}

fn named(patch: Patch) -> Patch {
    let parts = [&patch.given, &patch.family, &patch.middle];
    let Some(name) = patch
        .name
        .clone()
        .filter(|_| parts.iter().all(|one| one.is_none()))
    else {
        return patch;
    };
    let (given, family) = vcard::split(&name);
    Patch {
        prefix: Some(String::new()),
        given: Some(given),
        middle: Some(String::new()),
        family: Some(family),
        suffix: Some(String::new()),
        ..patch
    }
}

fn try_edit(books: &Books, id: Id, edit: &Edit) -> Result<Saved> {
    let held = change::one(books, id)?;
    let book = books.by_scope(held.scope)?;
    book.require_write()?;
    let mut node = held.node()?;
    let clashes = clashes(&held, &vcard::fields(&node), edit)?;
    if !clashes.is_empty() {
        return Ok(Saved::Clash(clashes));
    }
    vcard::apply(&mut node, named(edit.patch.clone()), Timestamp::now())?;
    let data = match &edit.photo {
        Some(address) => {
            take_photo(&mut node, address)?;
            node.render()
        }
        None => change::whole(&node, held.photo)?,
    };
    let mut plan = Plan::new();
    plan.replace(book, &held, data)?;
    plan.apply(&Step::new("changed")?)?;
    Ok(Saved::Done)
}

pub fn edit(books: &Books, id: Id, edit: &Edit) -> Result<Saved> {
    change::until_free(|| try_edit(books, id, edit))
}

pub fn create(books: &Books, draft: &Draft) -> Result<Id> {
    let book = books.writable(Some(&draft.book))?;
    let uid = new_uid();
    let mut node = vcard::new_card(&uid, draft.fields.clone(), Timestamp::now())?;
    if let Some(address) = draft.photo.as_deref().filter(|one| !one.is_empty()) {
        take_photo(&mut node, address)?;
    }
    let mut plan = Plan::new();
    plan.add(book, &uid, node.render())?;
    plan.apply(&Step::new("created")?)?;
    change::by_uid(books, &book.held.id, &uid)
}

fn read_line(line: &str) -> Option<Fields> {
    let line = line.trim();
    if line.is_empty() {
        return None;
    }
    let mut fields = Fields::default();
    let mut name = Vec::new();
    for part in line.split(['<', '>', ',', ';', '\t']) {
        let part = part.trim();
        let digits = part.chars().filter(char::is_ascii_digit).count();
        let is_number = digits >= 3
            && part
                .chars()
                .all(|c| c.is_ascii_digit() || " +()-/.".contains(c));
        if part.contains('@') && !part.contains(' ') {
            fields.emails.push(vcard::Labeled::new("other", part));
        } else if is_number {
            fields.phones.push(vcard::Labeled::new("mobile", part));
        } else if !part.is_empty() {
            name.push(part);
        }
    }
    if name.is_empty()
        && let Some(address) = fields.emails.first()
    {
        fields.name = name_in(&address.value);
    } else {
        fields.name = name.join(" ");
    }
    Some(fields)
}

pub fn name_in(address: &str) -> String {
    let words = address.split('@').next().unwrap_or_default();
    let words = words.split(['.', '_', '-']).filter(|one| !one.is_empty());
    words.map(capital).collect::<Vec<_>>().join(" ")
}

fn capital(word: &str) -> String {
    let mut letters = word.chars();
    let first = letters.next().map(|c| c.to_uppercase().to_string());
    first.unwrap_or_default() + letters.as_str()
}

pub fn create_many(books: &Books, book: &str, text: &str, labels: &[String]) -> Result<usize> {
    let book = books.writable(Some(book))?;
    let found: Vec<Fields> = text.lines().filter_map(read_line).collect();
    if found.is_empty() || found.len() > 200 {
        return Err(refuse(
            "Write 1 to 200 people, one on each line",
            "Schreib 1 bis 200 Personen, eine pro Zeile",
        ));
    }
    let count = found.len();
    let mut plan = Plan::new();
    for mut fields in found {
        fields.labels = labels.to_vec();
        let uid = new_uid();
        let node = vcard::new_card(&uid, fields, Timestamp::now())?;
        plan.add(book, &uid, node.render())?;
    }
    plan.apply(&Step::new("created")?)?;
    Ok(count)
}

pub fn star(books: &Books, step: &Step, ids: &[Id], on: bool) -> Result<Reached> {
    let now = Timestamp::now();
    change::each(books, step, ids, |plan, book, held| {
        let mut node = held.node()?;
        if vcard::fields(&node).starred == on {
            return Ok(());
        }
        let patch = Patch {
            starred: Some(on),
            ..Patch::default()
        };
        vcard::apply(&mut node, patch, now)?;
        plan.save(book, held, &node)
    })
}

pub fn delete(books: &Books, step: &Step, ids: &[Id]) -> Result<Reached> {
    change::each(books, step, ids, |plan, book, held| plan.remove(book, held))
}

pub fn relocate(
    books: &Books,
    step: &Step,
    ids: &[Id],
    target: &str,
    copy: bool,
) -> Result<Reached> {
    let to = books.writable(Some(target))?;
    change::each(books, step, ids, |plan, book, held| {
        if copy {
            let mut node = held.node()?;
            let uid = new_uid();
            vcard::set_uid(&mut node, &uid);
            return plan.add(to, &uid, change::whole(&node, held.photo)?);
        }
        if book.held.id == to.held.id {
            return Ok(());
        }
        if book.held.owner == to.held.owner {
            return plan.relocate(book, held, to);
        }
        let node = held.node()?;
        plan.add(to, &held.uid, change::whole(&node, held.photo)?)?;
        plan.remove(book, held)
    })
}

pub fn same_people(ids: &[Id]) -> Vec<Id> {
    let unique: BTreeSet<Id> = ids.iter().copied().collect();
    unique.into_iter().collect()
}

pub fn photo(books: &Books, id: Id) -> Result<Option<acloud::blobs::Blob>> {
    let card = change::card(books, id)?;
    card.photo.map(photos::blob).transpose()
}
