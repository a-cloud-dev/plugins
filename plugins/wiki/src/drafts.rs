use std::collections::BTreeSet;
use std::time::Duration;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use crate::tables::{Draft, NewDraft, WikiPage};

pub const SHARED: &str = "";
const KEPT: Duration = Duration::from_secs(86_400);

pub fn own(page: Id, person: &str) -> Result<Option<Draft>> {
    let held = row(page, person)?;
    Ok(held.filter(|draft| draft.discarded_at.is_none()))
}

fn row(page: Id, person: &str) -> Result<Option<Draft>> {
    Draft::query()
        .filter(Draft::PAGE.eq(page))
        .filter(Draft::PERSON.eq(person))
        .first()
}

pub fn others(page: Id, me: &str) -> Result<Vec<(String, Timestamp)>> {
    statement(
        "SELECT person, updated_at FROM draft WHERE page = $1 AND person NOT IN ($2, '') AND discarded_at IS NULL
         ORDER BY updated_at DESC LIMIT 10",
    )
    .bind(page)
    .bind(me.to_owned())
    .rows()
}

pub fn keeper(page: &WikiPage) -> &str {
    if page.published.is_some() {
        SHARED
    } else {
        &page.owner
    }
}

pub fn holder(page: Id, me: &str) -> Result<&str> {
    Ok(if own(page, SHARED)?.is_some() {
        SHARED
    } else {
        me
    })
}

pub fn hand_over(page: &WikiPage, me: &str) -> Result<()> {
    statement(
        "UPDATE draft SET person = $3, writers = $4 WHERE page = $1 AND person = $2 AND base_number = $5
         AND discarded_at IS NULL AND NOT EXISTS (SELECT 1 FROM draft d WHERE d.page = $1 AND d.person = $3)",
    )
    .bind(page.id)
    .bind(me.to_owned())
    .bind(SHARED.to_owned())
    .bind(Json(json!([me])))
    .bind(page.published.unwrap_or(0))
    .execute()?;
    Ok(())
}

pub fn add_writers(page: &WikiPage, people: Vec<String>) -> Result<()> {
    let Some(draft) = own(page.id, keeper(page))? else {
        return Ok(());
    };
    let known = draft.writers.map(|held| held.0).unwrap_or_default();
    let all: BTreeSet<String> = known.into_iter().chain(people).collect();
    statement("UPDATE draft SET writers = $2 WHERE id = $1")
        .bind(draft.id)
        .bind(Json(json!(all)))
        .execute()?;
    Ok(())
}

pub fn writers(page: Id, holder: &str, me: &str) -> Result<Vec<String>> {
    let writers = own(page, holder)?.and_then(|draft| draft.writers);
    let mut writers = writers.map(|held| held.0).unwrap_or_default();
    writers.retain(|person| person != me);
    writers.sort();
    writers.dedup();
    Ok(writers)
}

pub fn put(page: Id, person: &str, title: String, doc: Value, base: i32) -> Result<Timestamp> {
    let now = Timestamp::now();
    let Some(draft) = row(page, person)? else {
        Draft::insert(NewDraft {
            page,
            person: person.to_owned(),
            title,
            doc: Json(doc),
            base_number: base,
            updated_at: now,
            publish_at: None,
            writers: None,
            discarded_at: None,
        })?;
        return Ok(now);
    };
    let is_new = draft.discarded_at.is_some();
    Draft {
        title,
        doc: Json(doc),
        updated_at: now,
        base_number: if is_new { base } else { draft.base_number },
        writers: draft.writers.filter(|_| !is_new),
        discarded_at: None,
        ..draft
    }
    .update()?;
    Ok(now)
}

pub fn clear(page: Id, person: &str) -> Result<()> {
    statement("DELETE FROM draft WHERE page = $1 AND person = $2")
        .bind(page)
        .bind(person.to_owned())
        .execute()?;
    Ok(())
}

pub fn discard(page: Id, person: &str) -> Result<()> {
    statement(
        "UPDATE draft SET discarded_at = $3, publish_at = NULL
         WHERE page = $1 AND person = $2 AND discarded_at IS NULL",
    )
    .bind(page)
    .bind(person.to_owned())
    .bind(Timestamp::now())
    .execute()?;
    Ok(())
}

pub fn discarded(page: Id, person: &str) -> Result<Option<Timestamp>> {
    let thrown = row(page, person)?.and_then(|draft| draft.discarded_at);
    Ok(thrown.filter(|at| *at > Timestamp::now().minus(KEPT)))
}

pub fn thrown_by(page: Id, me: &str) -> Result<&str> {
    Ok(if discarded(page, SHARED)?.is_some() {
        SHARED
    } else {
        me
    })
}

pub fn bring_back(page: Id, person: &str) -> Result<()> {
    if discarded(page, person)?.is_none() {
        return Err(Error::not_found());
    }
    statement("UPDATE draft SET discarded_at = NULL WHERE page = $1 AND person = $2")
        .bind(page)
        .bind(person.to_owned())
        .execute()?;
    Ok(())
}

pub fn forget_discarded() -> Result<()> {
    statement("DELETE FROM draft WHERE discarded_at < $1")
        .bind(Timestamp::now().minus(KEPT))
        .execute()?;
    Ok(())
}
