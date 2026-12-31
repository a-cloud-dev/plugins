use acloud::db::statement;
use acloud::prelude::*;

use crate::books::Books;
use crate::change::{self, Reached};
use crate::journal::Step;
use crate::list::{self, ListQuery};
use crate::text::counted_key;
use crate::text::id_list;
use crate::vcard::{self, Patch};

const MOST_LABELS: i64 = 500;

#[data]
pub struct LabelRow {
    pub name: String,
    pub count: i64,
}

pub fn all(books: &Books, person: &str) -> Result<Vec<LabelRow>> {
    let rows: Vec<(String, i64)> = statement(
        "SELECT name, sum(count)::bigint FROM (
           SELECT name, count FROM tally WHERE kind = 'label'
             AND scope = ANY(cast(cast($1 AS text) AS bigint[]))
           UNION ALL SELECT name, 0 FROM label WHERE person = $2) found
         GROUP BY name ORDER BY lower(name) COLLATE \"C\", name COLLATE \"C\" LIMIT $3",
    )
    .bind(id_list(&books.scopes()))
    .bind(person.to_owned())
    .bind(MOST_LABELS)
    .rows()?;
    let mut shown: Vec<LabelRow> = rows
        .into_iter()
        .map(|(name, count)| LabelRow { name, count })
        .collect();
    shown.sort_by_cached_key(|row| counted_key(&row.name));
    Ok(shown)
}

pub fn create(person: &str, name: &str) -> Result<()> {
    vcard::check_label(name)?;
    statement("INSERT INTO label (person, name) VALUES ($1, $2) ON CONFLICT DO NOTHING")
        .bind(person.to_owned())
        .bind(name.trim().to_owned())
        .execute()?;
    Ok(())
}

fn forget(person: &str, name: &str) -> Result<()> {
    statement("DELETE FROM label WHERE person = $1 AND name = $2")
        .bind(person.to_owned())
        .bind(name.to_owned())
        .execute()?;
    Ok(())
}

pub fn put(
    books: &Books,
    step: &Step,
    ids: &[Id],
    add: &[String],
    remove: &[String],
) -> Result<Reached> {
    add.iter().try_for_each(|name| vcard::check_label(name))?;
    let now = Timestamp::now();
    change::each(books, step, ids, |plan, book, held| {
        let mut node = held.node()?;
        let before = vcard::fields(&node).labels;
        let mut labels = before.clone();
        labels.retain(|name| !remove.contains(name));
        for name in add.iter().map(|name| name.trim()) {
            if !labels.iter().any(|known| known == name) {
                labels.push(name.to_owned());
            }
        }
        if labels == before {
            return Ok(());
        }
        let patch = Patch {
            labels: Some(labels),
            ..Patch::default()
        };
        vcard::apply(&mut node, patch, now)?;
        plan.save(book, held, &node)
    })
}

const LABELLED_AT_ONCE: usize = 1_000;

fn writable_with(books: &Books, name: &str) -> Result<Vec<Id>> {
    let own = Books {
        all: books
            .all
            .iter()
            .filter(|book| book.can_write())
            .cloned()
            .collect(),
    };
    list::ids(
        &own,
        &ListQuery {
            label: name.to_owned(),
            view: list::EVERYONE.to_owned(),
            ..ListQuery::default()
        },
        LABELLED_AT_ONCE,
    )
}

fn goes_on(ids: &[Id], done: &Reached) -> bool {
    done.count > 0 && (!done.left.is_empty() || ids.len() >= LABELLED_AT_ONCE)
}

pub fn rename(books: &Books, step: &Step, from: &str, to: &str) -> Result<bool> {
    vcard::check_label(to)?;
    let to = to.trim().to_owned();
    if from == to {
        return Ok(true);
    }
    let ids = writable_with(books, from)?;
    let gone = [from.to_owned()];
    let done = put(books, step, &ids, std::slice::from_ref(&to), &gone)?;
    if goes_on(&ids, &done) {
        return Ok(false);
    }
    forget(&step.person, from)?;
    create(&step.person, &to)?;
    Ok(true)
}

pub fn delete(books: &Books, step: &Step, name: &str, with_contacts: bool) -> Result<bool> {
    let ids = writable_with(books, name)?;
    let done = if with_contacts {
        crate::person::delete(books, step, &ids)?
    } else {
        put(books, step, &ids, &[], &[name.to_owned()])?
    };
    if goes_on(&ids, &done) {
        return Ok(false);
    }
    forget(&step.person, name)?;
    Ok(true)
}
