use acloud::db;
use acloud::prelude::*;

use super::events::etag;
use super::fault::{Fault, Outcome};
use super::tables::Event;
use super::write::{Found, Kept, advance, alike, check_room, forget, recall, whole};
use super::{Calendar, check_name, now};

pub struct Transfer<'a> {
    pub from: &'a Calendar,
    pub name: &'a str,
    pub to: &'a Calendar,
    pub new_name: &'a str,
    pub is_move: bool,
    pub may_replace: bool,
}

struct Turns {
    from: i64,
    to: i64,
}

fn lock(plan: &Transfer<'_>) -> Outcome<Turns> {
    let (from, to) = (plan.from.id, plan.to.id);
    if from == to {
        let first = advance(from)?;
        let second = if plan.is_move { advance(to)? } else { first };
        return Ok(Turns {
            from: first,
            to: second,
        });
    }
    if !plan.is_move {
        return Ok(Turns {
            from: 0,
            to: advance(to)?,
        });
    }
    if from < to {
        let first = advance(from)?;
        return Ok(Turns {
            from: first,
            to: advance(to)?,
        });
    }
    let second = advance(to)?;
    Ok(Turns {
        from: advance(from)?,
        to: second,
    })
}

fn target(plan: &Transfer<'_>, source: &Found) -> Outcome<Option<Id>> {
    let alike = alike(plan.to.id, plan.new_name, &source.uid)?;
    let existing = alike.iter().find(|found| found.name == plan.new_name);
    if existing.is_some() && !plan.may_replace {
        return Err(Fault::Changed);
    }
    let is_taken = alike.iter().any(|found| {
        found.name != plan.new_name
            && found.uid == source.uid
            && !(plan.is_move && found.id == source.id)
    });
    if is_taken {
        return Err(Fault::UidTaken(source.uid.clone()));
    }
    if existing.is_none() {
        check_room(plan.to.id)?;
    }
    Ok(existing.map(|found| found.id))
}

fn shift(plan: &Transfer<'_>, source: &Found, seq: i64) -> Result<()> {
    db::statement(
        r#"UPDATE "event" SET "calendar" = $2, "name" = $3, "seq" = $4, "changed" = $5
           WHERE "id" = $1"#,
    )
    .bind(source.id)
    .bind(plan.to.id)
    .bind(plan.new_name.to_owned())
    .bind(seq)
    .bind(now())
    .execute()
    .map(drop)
}

fn double(plan: &Transfer<'_>, source: &Found, seq: i64) -> Result<()> {
    db::statement(
        r#"INSERT INTO "event" ("calendar", "name", "seq", "changed", "uid", "kind", "class",
             "title", "starts", "ends", "repeats", "floats", "size", "rings", "data", "words", "reading")
           SELECT $2, $3, $4, $5, "uid", "kind", "class", "title", "starts", "ends", "repeats",
             "floats", "size", "rings", "data", "words", "reading" FROM "event" WHERE "id" = $1"#,
    )
    .bind(source.id)
    .bind(plan.to.id)
    .bind(plan.new_name.to_owned())
    .bind(seq)
    .bind(now())
    .execute()
    .map(drop)
}

pub fn transfer(plan: &Transfer<'_>) -> Outcome<Kept> {
    check_name(plan.new_name)?;
    if plan.from.id == plan.to.id && plan.name == plan.new_name {
        let reason = "the source and the target are the same";
        return Err(Fault::Invalid(reason.to_owned()));
    }
    whole(|| {
        let turns = lock(plan)?;
        let found = alike(plan.from.id, plan.name, "")?;
        let source = found.first().ok_or(Fault::NotFound)?;
        let kind = Event::find(source.id)?.ok_or(Fault::NotFound)?.kind;
        if !plan.to.takes(&kind) {
            return Err(Fault::Denied("This list takes only tasks"));
        }
        let replaced = target(plan, source)?;
        if let Some(id) = replaced {
            Event::delete(id)?;
        }
        if plan.is_move {
            shift(plan, source, turns.to)?;
            forget(plan.from.id, plan.name, turns.from)?;
        } else {
            double(plan, source, turns.to)?;
        }
        recall(plan.to.id, plan.new_name)?;
        super::trash::take_back(plan.to.id, vec![source.uid.clone()])?;
        Ok(Kept {
            etag: etag(plan.to.id, turns.to),
            is_new: replaced.is_none(),
        })
    })
}
