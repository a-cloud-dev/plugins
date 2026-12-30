use std::collections::{BTreeMap, BTreeSet};

use acloud::db::statement;
use acloud::prelude::*;
use acloud::search::{self, Batch, Entry};

use crate::jobs::work::{BookFrom, Cards, INDEX_BOOK, INDEX_CARDS};
use crate::numbers;
use crate::tables::{AddressBook, PrivateSide};
use crate::text::{cut, id_list};

const AT_ONCE: usize = 300;
const MOST_BYTES: usize = 600 * 1024;
const MOST_TEXT: usize = 12 * 1024;
const MOST_TITLE: usize = 300;

type Row = (
    Id,
    Id,
    Option<Id>,
    String,
    String,
    String,
    String,
    String,
    Json<Vec<String>>,
    String,
    Timestamp,
);

struct Found {
    id: Id,
    book: Id,
    private_side: Option<Id>,
    name: String,
    company: String,
    job: String,
    email: String,
    phone: String,
    labels: Json<Vec<String>>,
    haystack: String,
    changed_at: Timestamp,
}

impl From<Row> for Found {
    fn from(row: Row) -> Self {
        let (
            id,
            book,
            private_side,
            name,
            company,
            job,
            email,
            phone,
            labels,
            haystack,
            changed_at,
        ) = row;
        Self {
            id,
            book,
            private_side,
            name,
            company,
            job,
            email,
            phone,
            labels,
            haystack,
            changed_at,
        }
    }
}

fn worded(haystack: &str, usual: Option<&str>) -> String {
    let mut text = haystack.to_owned();
    let addresses = haystack
        .split_whitespace()
        .filter_map(|word| word.split_once('@'));
    for (name, host) in addresses {
        text.push_str(&format!(" {name} {host}"));
    }
    for number in numbers::marked_in(haystack) {
        text.push(' ');
        text.push_str(&numbers::ways_to_write(number, usual).join(" "));
    }
    text
}

fn usual_country(book: Id) -> Result<Option<String>> {
    let rows: Vec<(String,)> = statement(
        "SELECT phone FROM (SELECT phone FROM card WHERE book = $1 LIMIT 2000) newest
         WHERE phone LIKE '%+%' OR phone LIKE '00%'",
    )
    .bind(book)
    .rows()?;
    Ok(numbers::usual_country(
        rows.iter().map(|(phone,)| phone.as_str()),
    ))
}

fn countries(found: &[Found]) -> Result<BTreeMap<Id, Option<String>>> {
    let unclear =
        |one: &&Found| numbers::marked_in(&one.haystack).any(|number| !number.starts_with('+'));
    let books: BTreeSet<Id> = found.iter().filter(unclear).map(|one| one.book).collect();
    let known = books
        .into_iter()
        .map(|book| Ok((book, usual_country(book)?)));
    known.collect()
}

fn entry(found: Found, usual: Option<&str>, most: usize) -> Entry {
    let known = [
        found.name.clone(),
        found.job,
        found.company,
        found.email,
        found.phone,
        found.labels.0.join(", "),
    ];
    let known: Vec<String> = known.into_iter().filter(|one| !one.is_empty()).collect();
    let text = format!(
        "{}\n\n{}",
        known.join(" · "),
        worded(&found.haystack, usual)
    );
    let about = match found.private_side {
        Some(side) => (&PrivateSide::item(side)).into(),
        None => (&AddressBook::item(found.book)).into(),
    };
    Entry {
        id: found.id.to_string(),
        about: vec![about],
        title: cut(&found.name, MOST_TITLE).to_owned(),
        text: cut(&text, most).to_owned(),
        path: format!("/c/{}", found.id),
        changed_at: found.changed_at,
    }
}

fn entries(ids: &[Id]) -> Result<Vec<Entry>> {
    let most = MOST_TEXT.min(MOST_BYTES / ids.len().max(1));
    let rows: Vec<Row> = statement(
        "SELECT c.id, c.book, p.id, c.name, c.company, c.job, c.email, c.phone, c.labels,
           left(c.haystack, 6000), c.changed_at
         FROM card c LEFT JOIN private_side p ON p.book = c.book AND p.ready AND c.scope < 0
         WHERE c.id = ANY(cast(cast($1 AS text) AS bigint[]))
           AND (c.scope > 0 OR p.id IS NOT NULL) ORDER BY c.id",
    )
    .bind(id_list(ids))
    .rows()?;
    let found: Vec<Found> = rows.into_iter().map(Found::from).collect();
    let usual = countries(&found)?;
    let entries = found.into_iter().map(|one| {
        let usual = usual.get(&one.book).cloned().flatten();
        entry(one, usual.as_deref(), most)
    });
    Ok(entries.collect())
}

pub fn write(ids: &[Id]) -> Result<()> {
    let found = entries(ids)?;
    let gone: Vec<String> = ids
        .iter()
        .map(Id::to_string)
        .filter(|id| found.iter().all(|entry| entry.id != *id))
        .collect();
    if !gone.is_empty() {
        search::remove(&gone)?;
    }
    if !found.is_empty() {
        search::put(&found)?;
    }
    Ok(())
}

pub fn refresh(ids: &[Id]) -> Result<()> {
    let (now, later) = ids.split_at(ids.len().min(AT_ONCE));
    if !later.is_empty() {
        let ids = later.to_vec();
        INDEX_CARDS.enqueue(&Cards { ids })?;
    }
    if now.is_empty() { Ok(()) } else { write(now) }
}

pub fn refresh_book(book: Id) -> Result<()> {
    INDEX_BOOK.enqueue(&BookFrom { book, after: 0 })
}

pub fn proceed(from: &BookFrom) -> Result<()> {
    let rows: Vec<(Id,)> =
        statement("SELECT id FROM card WHERE book = $1 AND id > $2 ORDER BY id LIMIT $3")
            .bind(from.book)
            .bind(from.after)
            .bind(i64::try_from(AT_ONCE)?)
            .rows()?;
    let ids: Vec<Id> = rows.into_iter().map(|(id,)| id).collect();
    let Some(last) = ids.last() else {
        return Ok(());
    };
    write(&ids)?;
    INDEX_BOOK.enqueue(&BookFrom {
        book: from.book,
        after: last.get(),
    })
}

#[acloud::search_source]
fn everything(after: Option<String>, limit: u32) -> Result<Batch> {
    let after: i64 = after.and_then(|id| id.parse().ok()).unwrap_or(0);
    let limit = usize::try_from(limit)?.min(AT_ONCE);
    let rows: Vec<(Id,)> =
        statement("SELECT id FROM card WHERE id > $1 AND scope <> 0 ORDER BY id LIMIT $2")
            .bind(after)
            .bind(i64::try_from(limit)?)
            .rows()?;
    let ids: Vec<Id> = rows.into_iter().map(|(id,)| id).collect();
    Ok(Batch {
        entries: entries(&ids)?,
        next: ids.last().filter(|_| ids.len() == limit).map(Id::to_string),
    })
}
