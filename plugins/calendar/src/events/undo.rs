use acloud::prelude::*;

use super::commit::{Write, commit_after, unless_stale};
use super::{Changes, by_guest, found};
use crate::ical;
use crate::provider::Stored;
use crate::tables::{NewUndo, Undo};

const REMEMBERED: i64 = 50;

#[acloud::data]
#[derive(Clone)]
pub struct Kept {
    pub calendar: String,
    pub data: String,
}

#[acloud::data]
#[derive(Clone)]
pub struct Held {
    pub calendar: String,
    pub etag: String,
}

#[acloud::data]
#[derive(Clone)]
pub struct Step {
    pub uid: String,
    pub before: Option<Kept>,
    pub after: Option<Held>,
    #[serde(default)]
    pub by_guest: bool,
}

pub fn record(steps: Vec<Step>) -> Result<Id> {
    let person = me()?.id;
    let made = Undo::insert(NewUndo {
        person: person.clone(),
        steps: Json(steps),
        mails: Json(Vec::new()),
    })?;
    acloud::db::statement(
        r#"DELETE FROM "undo" WHERE "person" = $1 AND "id" NOT IN
           (SELECT "id" FROM "undo" WHERE "person" = $1 ORDER BY "id" DESC LIMIT $2)"#,
    )
    .bind(person)
    .bind(REMEMBERED)
    .execute()?;
    Ok(made.id)
}

pub fn remember(id: Id, mails: Vec<String>) -> Result<()> {
    acloud::db::statement(r#"UPDATE "undo" SET "mails" = $2 WHERE "id" = $1"#)
        .bind(id)
        .bind(Json(mails))
        .execute()
        .map(drop)
}

fn unchanged(step: &Step) -> Result<Option<Stored>> {
    let changed = || Error::conflict("somebody changed the event");
    match &step.after {
        Some(held) => found(&held.calendar, &step.uid)?
            .filter(|object| object.etag == held.etag)
            .map(Some)
            .ok_or_else(changed),
        None => Ok(None),
    }
}

fn backwards(step: Step) -> Result<Option<Write>> {
    let current = unchanged(&step)?;
    let Some(kept) = step.before else {
        return Ok(current.map(|object| Write::Remove { object }));
    };
    let last = current.as_ref().map(|object| object.data.as_str());
    let data = ical::renewed(&kept.data, last)?;
    Ok(Some(match current {
        None => Write::Add {
            calendar: kept.calendar,
            uid: step.uid,
            data,
        },
        Some(object) if object.key.calendar == kept.calendar => Write::Replace { object, data },
        Some(object) => Write::Relocate {
            object,
            calendar: kept.calendar,
            data,
        },
    }))
}

fn reverse(id: Id) -> Result<Changes> {
    let recorded = Undo::query()
        .filter(Undo::ID.eq(id))
        .filter(Undo::PERSON.eq(me()?.id))
        .first()?
        .ok_or_else(Error::not_found)?;
    let steps = recorded.steps.0;
    if steps.iter().any(|step| step.by_guest) {
        return by_guest::undone(steps);
    }
    let writes = steps
        .into_iter()
        .map(backwards)
        .collect::<Result<Vec<_>>>()?;
    let writes: Vec<Write> = writes.into_iter().flatten().collect();
    commit_after(&writes, &recorded.mails.0)
}

pub fn undo(id: Id) -> Result<Changes> {
    unless_stale(reverse(id))
}
