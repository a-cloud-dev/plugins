use acloud::db;
use acloud::prelude::*;

use super::fault::{Fault, Outcome};
use super::roles::Role;
use super::{Access, Calendar};

#[acloud::data]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Watched {
    pub added: bool,
    pub changed: bool,
    pub removed: bool,
    pub answered: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    Added,
    Changed,
    Removed,
    Answered,
}

type Row = (bool, bool, bool, bool);

impl Watched {
    const fn every(is_on: bool) -> Self {
        Self {
            added: is_on,
            changed: is_on,
            removed: is_on,
            answered: is_on,
        }
    }

    pub fn has(self, news: News) -> bool {
        match news {
            News::Added => self.added,
            News::Changed => self.changed,
            News::Removed => self.removed,
            News::Answered => self.answered,
        }
    }
}

pub fn watched_by(calendar: &Calendar, person: &str) -> Result<Watched> {
    let row = db::statement(
        r#"SELECT "added", "changed", "removed", "answered" FROM "watch"
           WHERE "calendar" = $1 AND "person" = $2"#,
    )
    .bind(calendar.id)
    .bind(person.to_owned())
    .one::<Row>()?;
    Ok(match row {
        Some((added, changed, removed, answered)) => Watched {
            added,
            changed,
            removed,
            answered,
        },
        None => Watched::every(calendar.owner == person),
    })
}

fn require_details(access: &Access) -> Outcome<()> {
    if access.role.sees_details() {
        return Ok(());
    }
    Err(Fault::Denied(
        "Who sees only free and busy hears of no event",
    ))
}

pub fn watched(access: &Access) -> Outcome<Watched> {
    require_details(access)?;
    Ok(watched_by(&access.calendar, &me()?.id)?)
}

pub fn watch(access: &Access, wanted: Watched) -> Outcome<()> {
    require_details(access)?;
    db::statement(
        r#"INSERT INTO "watch" ("person", "calendar", "added", "changed", "removed", "answered")
           VALUES ($1, $2, $3, $4, $5, $6)
           ON CONFLICT ("tenant", "person", "calendar") DO UPDATE SET
           "added" = excluded."added", "changed" = excluded."changed",
           "removed" = excluded."removed", "answered" = excluded."answered""#,
    )
    .bind(me()?.id)
    .bind(access.calendar.id)
    .bind(wanted.added)
    .bind(wanted.changed)
    .bind(wanted.removed)
    .bind(wanted.answered && access.role == Role::Owner)
    .execute()?;
    Ok(())
}

pub fn watchers(calendar: &Calendar, news: News, class: &str) -> Result<Vec<String>> {
    if class != "PUBLIC" {
        return Ok(Vec::new());
    }
    let rows = db::statement(
        r#"SELECT w."person", w."added", w."changed", w."removed", w."answered"
           FROM "watch" w JOIN "calendar" c ON c."id" = w."calendar"
           WHERE w."calendar" = $1 AND w."person" <> c."owner" AND (NOT c."offered" OR EXISTS (
             SELECT 1 FROM "listed" l WHERE l."calendar" = c."id" AND l."person" = w."person"))"#,
    )
    .bind(calendar.id)
    .rows::<(String, bool, bool, bool, bool)>()?;
    let wanting: Vec<String> = rows
        .into_iter()
        .filter(|(_, added, changed, removed, _)| match news {
            News::Added => *added,
            News::Changed => *changed,
            News::Removed => *removed,
            News::Answered => false,
        })
        .map(|(person, ..)| person)
        .collect();
    if wanting.is_empty() {
        return Ok(wanting);
    }
    let seeing = calendar.resource().people("view")?;
    Ok(wanting
        .into_iter()
        .filter(|person| seeing.contains(person))
        .collect())
}
