use acloud::collections::Object;
use acloud::prelude::*;

use super::commit::{Write, commit, unless_stale};
use super::{Changes, found};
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
}

pub fn record(steps: Vec<Step>) -> Result<String> {
    let person = me()?.id;
    let made = Undo::insert(NewUndo {
        person: person.clone(),
        steps: Json(steps),
    })?;
    acloud::db::statement(
        r#"DELETE FROM "undo" WHERE "person" = $1 AND "id" NOT IN
           (SELECT "id" FROM "undo" WHERE "person" = $1 ORDER BY "id" DESC LIMIT $2)"#,
    )
    .bind(person)
    .bind(REMEMBERED)
    .execute()?;
    Ok(made.id.to_string())
}

fn unchanged(step: &Step) -> Result<Option<Object>> {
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
    Ok(match (step.before.as_ref(), unchanged(&step)?) {
        (None, None) => None,
        (None, Some(object)) => Some(Write::Remove { object }),
        (Some(kept), None) => Some(Write::Add {
            calendar: kept.calendar.clone(),
            uid: step.uid.clone(),
            data: kept.data.clone(),
        }),
        (Some(kept), Some(object)) if object.key.collection == kept.calendar => {
            Some(Write::Replace {
                object,
                data: kept.data.clone(),
            })
        }
        (Some(kept), Some(object)) => Some(Write::Relocate {
            object,
            calendar: kept.calendar.clone(),
            data: kept.data.clone(),
        }),
    })
}

fn reverse(id: Id) -> Result<Changes> {
    let recorded = Undo::query()
        .filter(Undo::ID.eq(id))
        .filter(Undo::PERSON.eq(me()?.id))
        .first()?
        .ok_or_else(Error::not_found)?;
    let writes = recorded
        .steps
        .0
        .into_iter()
        .map(backwards)
        .collect::<Result<Vec<_>>>()?;
    commit(&writes.into_iter().flatten().collect::<Vec<_>>())
}

pub fn undo(id: Id) -> Result<Changes> {
    unless_stale(reverse(id))
}
