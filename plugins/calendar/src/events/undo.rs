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
    #[serde(default)]
    pub etag: String,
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
    #[serde(default)]
    pub left: Option<String>,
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

fn follows(step: &mut Step, undone: &[Step], renewed: &[Step]) -> bool {
    let Some(held) = &step.after else {
        return false;
    };
    let is_same = |kept: &Kept| kept.etag == held.etag;
    let is_back = undone
        .iter()
        .any(|old| old.uid == step.uid && old.before.as_ref().is_some_and(is_same));
    let now = renewed.iter().find(|new| new.uid == step.uid);
    match now.and_then(|new| new.after.clone()) {
        Some(now) if is_back => {
            step.after = Some(now);
            true
        }
        _ => false,
    }
}

fn carry_on(undone: &[Step], renewed: &[Step]) -> Result<()> {
    for older in Undo::query().filter(Undo::PERSON.eq(me()?.id)).all()? {
        let mut steps = older.steps.0;
        let mut is_moved = false;
        for step in &mut steps {
            is_moved |= follows(step, undone, renewed);
        }
        if is_moved {
            acloud::db::statement(r#"UPDATE "undo" SET "steps" = $2 WHERE "id" = $1"#)
                .bind(older.id)
                .bind(Json(steps))
                .execute()?;
        }
    }
    Ok(())
}

fn reverse(id: Id) -> Result<Changes> {
    let recorded = Undo::query()
        .filter(Undo::ID.eq(id))
        .filter(Undo::PERSON.eq(me()?.id))
        .first()?
        .ok_or_else(Error::not_found)?;
    let steps = recorded.steps.0;
    let undone = steps.clone();
    let changes = put_back(steps, &recorded.mails.0)?;
    let made = changes.change_id.as_deref().map(str::parse::<Id>);
    if let Some(Ok(made)) = made
        && let Some(made) = Undo::find(made)?
    {
        carry_on(&undone, &made.steps.0)?;
    }
    Ok(changes)
}

fn put_back(steps: Vec<Step>, mails: &[String]) -> Result<Changes> {
    if steps.iter().any(|step| step.by_guest) {
        return by_guest::undone(steps);
    }
    let writes = steps
        .into_iter()
        .map(backwards)
        .collect::<Result<Vec<_>>>()?;
    let writes: Vec<Write> = writes.into_iter().flatten().collect();
    commit_after(&writes, mails)
}

pub fn undo(id: Id) -> Result<Changes> {
    unless_stale(reverse(id))
}
