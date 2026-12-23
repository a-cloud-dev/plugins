use acloud::db::statement;
use acloud::prelude::*;

use crate::books::Books;
use crate::change::{self, Step};
use crate::list::{self, ListQuery};
use crate::mirror::ids_json;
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
           SELECT l.value AS name, count(*) AS count
           FROM card c, jsonb_array_elements_text(c.labels) l
           WHERE c.mirror IN (SELECT value::bigint FROM jsonb_array_elements_text($1))
           GROUP BY l.value
           UNION ALL SELECT name, 0 FROM label WHERE person = $2) found
         GROUP BY name ORDER BY lower(name), name LIMIT $3",
    )
    .bind(ids_json(&books.mirrors()))
    .bind(person.to_owned())
    .bind(MOST_LABELS)
    .rows()?;
    let shown = rows
        .into_iter()
        .map(|(name, count)| LabelRow { name, count });
    Ok(shown.collect())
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
) -> Result<usize> {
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
            ..ListQuery::default()
        },
    )
}

pub fn rename(books: &Books, person: &str, from: &str, to: &str) -> Result<()> {
    vcard::check_label(to)?;
    let step = Step::new("label_renamed")?;
    let to = to.trim().to_owned();
    if from == to {
        return Ok(());
    }
    loop {
        let ids = writable_with(books, from)?;
        if ids.is_empty() {
            break;
        }
        put(
            books,
            &step,
            &ids,
            std::slice::from_ref(&to),
            &[from.to_owned()],
        )?;
    }
    forget(person, from)?;
    create(person, &to)
}

pub fn delete(books: &Books, person: &str, name: &str, with_contacts: bool) -> Result<()> {
    let step = Step::new(if with_contacts {
        "deleted"
    } else {
        "label_deleted"
    })?;
    loop {
        let ids = writable_with(books, name)?;
        if ids.is_empty() {
            break;
        }
        if with_contacts {
            change::each(books, &step, &ids, |plan, book, held| {
                plan.remove(book, held)
            })?;
        } else {
            put(books, &step, &ids, &[], &[name.to_owned()])?;
        }
    }
    forget(person, name)
}
