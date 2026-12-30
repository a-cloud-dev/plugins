use acloud::db::statement;
use acloud::prelude::*;
use acloud::search::{self, Batch, Entry};

use crate::jobs::work::{BookFrom, Cards, INDEX_BOOK, INDEX_CARDS};
use crate::numbers;
use crate::tables::AddressBook;
use crate::text::{cut, id_list};

const AT_ONCE: usize = 300;
const MOST_BYTES: usize = 600 * 1024;
const MOST_TEXT: usize = 12 * 1024;
const MOST_TITLE: usize = 300;

type Row = (
    Id,
    Id,
    String,
    String,
    String,
    Json<Vec<String>>,
    String,
    Timestamp,
);

fn worded(haystack: &str) -> String {
    let mut text = haystack.to_owned();
    for word in haystack.split_whitespace() {
        let ways = if numbers::is_plain(word) {
            numbers::ways_to_write(word)
        } else if let Some((name, host)) = word.split_once('@') {
            vec![name.to_owned(), host.to_owned()]
        } else {
            continue;
        };
        text.push(' ');
        text.push_str(&ways.join(" "));
    }
    text
}

fn entry(row: Row, most: usize) -> Entry {
    let (id, book, name, company, job, labels, haystack, changed_at) = row;
    let known = [job, company, labels.0.join(", ")];
    let known: Vec<String> = known.into_iter().filter(|one| !one.is_empty()).collect();
    let text = format!("{}\n\n{}", known.join(" · "), worded(&haystack));
    Entry {
        id: id.to_string(),
        about: vec![(&AddressBook::item(book)).into()],
        title: cut(&name, MOST_TITLE).to_owned(),
        text: cut(&text, most).to_owned(),
        path: format!("/c/{id}"),
        changed_at,
    }
}

fn entries(ids: &[Id]) -> Result<Vec<Entry>> {
    let most = MOST_TEXT.min(MOST_BYTES / ids.len().max(1));
    let rows: Vec<Row> = statement(
        "SELECT id, book, name, company, job, labels, left(haystack, 6000), changed_at FROM card
         WHERE id = ANY(cast(cast($1 AS text) AS bigint[])) AND scope > 0 ORDER BY id",
    )
    .bind(id_list(ids))
    .rows()?;
    Ok(rows.into_iter().map(|row| entry(row, most)).collect())
}

fn write(ids: &[Id]) -> Result<()> {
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
        statement("SELECT id FROM card WHERE id > $1 AND scope > 0 ORDER BY id LIMIT $2")
            .bind(after)
            .bind(i64::try_from(limit)?)
            .rows()?;
    let ids: Vec<Id> = rows.into_iter().map(|(id,)| id).collect();
    Ok(Batch {
        entries: entries(&ids)?,
        next: ids.last().filter(|_| ids.len() == limit).map(Id::to_string),
    })
}
