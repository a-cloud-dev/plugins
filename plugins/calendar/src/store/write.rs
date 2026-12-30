use acloud::db;
use acloud::prelude::*;
use acloud::search;

use super::events::etag;
use super::facts::{self, Facts};
use super::fault::{Fault, Outcome};
use super::found::READING;
use super::ringing;
use super::tables::{Event, NewEvent};
use crate::find;
use crate::schedule::own_address;

use super::{Calendar, LARGEST_EVENT, MOST_EVENTS, check_name, now, trash};

const PIECE: usize = 300 * 1024;

pub use acloud_dav::When as Condition;

pub struct Kept {
    pub etag: String,
    pub is_new: bool,
}

pub(super) struct Found {
    pub id: Id,
    pub name: String,
    pub uid: String,
    pub seq: i64,
}

pub fn whole<T>(work: impl FnOnce() -> Outcome<T>) -> Outcome<T> {
    let mut fault = None;
    let done = db::attempt(|| {
        work().map_err(|found| {
            fault = Some(found);
            Error::internal("undone")
        })
    });
    done.map_err(|error| fault.unwrap_or(Fault::Platform(error)))
}

pub(super) fn advance(calendar: Id) -> Outcome<i64> {
    let statement =
        db::statement(r#"UPDATE "calendar" SET "seq" = "seq" + 1 WHERE "id" = $1 RETURNING "seq""#);
    let seq = statement.bind(calendar).one::<(i64,)>()?;
    let seq = seq.map(|(seq,)| seq).ok_or(Fault::NotFound)?;
    find::queue(calendar)?;
    Ok(seq)
}

pub(super) fn alike(calendar: Id, name: &str, uid: &str) -> Result<Vec<Found>> {
    let rows = db::statement(
        r#"SELECT "id", "name", "uid", "seq" FROM "event"
           WHERE "calendar" = $1 AND ("name" = $2 OR "uid" = $3)"#,
    )
    .bind(calendar)
    .bind(name.to_owned())
    .bind(uid.to_owned())
    .rows::<(Id, String, String, i64)>()?;
    let found = rows
        .into_iter()
        .map(|(id, name, uid, seq)| Found { id, name, uid, seq });
    Ok(found.collect())
}

pub(super) fn check_room(calendar: Id) -> Outcome<()> {
    let count = Event::query()
        .filter(Event::CALENDAR.eq(calendar))
        .count()?;
    if count >= MOST_EVENTS {
        return Err(Fault::Full);
    }
    Ok(())
}

pub(super) fn forget(calendar: Id, name: &str, seq: i64) -> Result<()> {
    search::remove(&[find::entry_id(calendar, name)])?;
    db::statement(
        r#"INSERT INTO "gone" ("calendar", "name", "seq", "at") VALUES ($1, $2, $3, $4)
           ON CONFLICT ("calendar", "name")
           DO UPDATE SET "seq" = excluded."seq", "at" = excluded."at""#,
    )
    .bind(calendar)
    .bind(name.to_owned())
    .bind(seq)
    .bind(now())
    .execute()
    .map(drop)
}

pub(super) fn forget_all(calendar: Id, names: Vec<String>, seq: i64) -> Result<()> {
    db::statement(
        r#"INSERT INTO "gone" ("calendar", "name", "seq", "at")
           SELECT $1::bigint, "one", $3::bigint, $4::bigint
           FROM jsonb_array_elements_text($2) AS "one" WHERE true
           ON CONFLICT ("calendar", "name")
           DO UPDATE SET "seq" = excluded."seq", "at" = excluded."at""#,
    )
    .bind(calendar)
    .bind(Json(names))
    .bind(seq)
    .bind(now())
    .execute()
    .map(drop)
}

pub(super) fn recall(calendar: Id, name: &str) -> Result<()> {
    db::statement(r#"DELETE FROM "gone" WHERE "calendar" = $1 AND "name" = $2"#)
        .bind(calendar)
        .bind(name.to_owned())
        .execute()
        .map(drop)
}

fn check(condition: &Condition, calendar: Id, existing: Option<&Found>) -> Outcome<()> {
    let current = existing.map(|found| etag(calendar, found.seq));
    if condition.holds(current.as_deref()) {
        Ok(())
    } else {
        Err(Fault::Changed)
    }
}

fn pieces(data: &str) -> (&str, &str) {
    let mut at = data.len().min(PIECE);
    while !data.is_char_boundary(at) {
        at -= 1;
    }
    data.split_at(at)
}

pub(super) fn row(calendar: Id, name: &str, facts: Facts, seq: i64, data: &str) -> NewEvent {
    NewEvent {
        calendar,
        name: name.to_owned(),
        uid: facts.uid,
        kind: facts.kind.to_owned(),
        class: facts.class.to_owned(),
        title: facts.title,
        starts: facts.starts,
        ends: facts.ends,
        repeats: facts.repeats,
        floats: facts.floats,
        size: i32::try_from(data.len()).unwrap_or(i32::MAX),
        seq,
        changed: now(),
        rings: ringing::next(data, facts.ends, now()),
        data: pieces(data).0.to_owned(),
        own: String::new(),
        words: facts.words,
        reading: READING,
    }
}

fn replace(id: Id, new: NewEvent) -> Result<Id> {
    db::statement(
        r#"UPDATE "event" SET "uid" = $2, "kind" = $3, "class" = $4, "title" = $5, "starts" = $6,
             "ends" = $7, "repeats" = $8, "size" = $9, "seq" = $10, "changed" = $11, "rings" = $12, "data" = $13, "floats" = $14, "own" = $15,
             "words" = $16, "reading" = $17
           WHERE "id" = $1"#,
    )
    .bind(id)
    .bind(new.uid)
    .bind(new.kind)
    .bind(new.class)
    .bind(new.title)
    .bind(new.starts)
    .bind(new.ends)
    .bind(new.repeats)
    .bind(new.size)
    .bind(new.seq)
    .bind(new.changed)
    .bind(new.rings)
    .bind(new.data)
    .bind(new.floats)
    .bind(new.own)
    .bind(new.words)
    .bind(new.reading)
    .execute()?;
    Ok(id)
}

pub(super) fn finish(id: Id, data: &str) -> Result<()> {
    let mut rest = pieces(data).1;
    while !rest.is_empty() {
        let (piece, later) = pieces(rest);
        db::statement(r#"UPDATE "event" SET "data" = "data" || $2 WHERE "id" = $1"#)
            .bind(id)
            .bind(piece.to_owned())
            .execute()?;
        rest = later;
    }
    Ok(())
}

pub fn uid_of(data: &str) -> Outcome<String> {
    Ok(facts::read(data)?.uid)
}

pub fn is_over(data: &str, now: i64) -> bool {
    facts::read(data).is_ok_and(|facts| facts.ends <= now)
}

pub fn put(calendar: &Calendar, name: &str, data: &str, condition: &Condition) -> Outcome<Kept> {
    check_name(name)?;
    if data.len() > LARGEST_EVENT {
        return Err(Fault::TooLarge);
    }
    let facts = facts::read(data)?;
    if !calendar.takes(facts.kind) {
        return Err(Fault::Denied("This list takes only tasks"));
    }
    let own = own_address(data, &calendar.owner)?;
    let calendar = calendar.id;
    whole(|| {
        let seq = advance(calendar)?;
        let alike = alike(calendar, name, &facts.uid)?;
        let existing = alike.iter().find(|found| found.name == name);
        check(condition, calendar, existing)?;
        if alike
            .iter()
            .any(|found| found.name != name && found.uid == facts.uid)
        {
            return Err(Fault::UidTaken(facts.uid));
        }
        if facts.class != "PUBLIC" {
            search::remove(&[find::entry_id(calendar, name)])?;
        }
        let new = NewEvent {
            own,
            ..row(calendar, name, facts, seq, data)
        };
        let id = match existing {
            Some(found) => replace(found.id, new)?,
            None => {
                check_room(calendar)?;
                recall(calendar, name)?;
                trash::take_back(calendar, vec![new.uid.clone()])?;
                Event::insert(new)?.id
            }
        };
        finish(id, data)?;
        Ok(Kept {
            etag: etag(calendar, seq),
            is_new: existing.is_none(),
        })
    })
}

pub fn remove(calendar: &Calendar, name: &str, condition: &Condition) -> Outcome<()> {
    let calendar = calendar.id;
    whole(|| {
        let seq = advance(calendar)?;
        let alike = alike(calendar, name, "")?;
        let existing = alike.iter().find(|found| found.name == name);
        check(condition, calendar, existing)?;
        let found = existing.ok_or(Fault::NotFound)?;
        trash::throw(found.id)?;
        Event::delete(found.id)?;
        forget(calendar, name, seq)?;
        Ok(())
    })
}
