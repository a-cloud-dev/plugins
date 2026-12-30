use acloud::blobs::Blob;
use acloud::prelude::*;

use super::queries::{AFTER, BEFORE, CHANGED, FILES, NAMED, PLACED, THREAD_AFTER, THREAD_BEFORE};
use super::types::{Entry, Given, Position, Reaction, Timeline};
use super::weight::{Weighed, fitting};
use crate::context::Caller;

const MOST: u32 = 100;

type Row = (i64, Timestamp, Json<Entry>);
fn folded(me: &str, given: Vec<Given>) -> Vec<Reaction> {
    let mut found: Vec<Reaction> = Vec::new();
    for one in given {
        let at = found.iter().position(|known| known.key == one.key);
        let at = at.unwrap_or_else(|| {
            found.push(Reaction {
                key: one.key,
                count: 0,
                people: Vec::new(),
                mine: None,
            });
            found.len() - 1
        });
        if let Some(known) = found.get_mut(at) {
            known.count += 1;
            if one.person == me {
                known.mine = Some(one.event);
            }
            known.people.push(one.person);
        }
    }
    found
}

pub fn filled(me: &str, (position, at, entry): Row) -> Entry {
    let mut entry = entry.0;
    entry.cursor = u64::try_from(position).unwrap_or_default();
    entry.at = at;
    entry.reactions = folded(me, std::mem::take(&mut entry.given));
    entry
}

fn all(me: &str, rows: Vec<Row>) -> Vec<Entry> {
    rows.into_iter().map(|row| filled(me, row)).collect()
}

pub fn events(caller: &Caller, ids: &[String]) -> Result<Vec<Entry>> {
    named(caller, ids, |entry| entry)
}

pub fn named<T>(caller: &Caller, ids: &[String], kept: impl Fn(Entry) -> T) -> Result<Vec<T>> {
    let mut wanted = ids.to_vec();
    let mut found = Vec::new();
    while !wanted.is_empty() {
        let rows = acloud::db::statement(NAMED)
            .bind(caller.id.clone())
            .bind(Json(wanted.clone()))
            .rows()?;
        let (rows, has_more) = fitting(rows, u32::MAX);
        let got = all(&caller.id, rows);
        wanted.retain(|id| has_more && !got.iter().any(|entry| entry.id == *id));
        found.extend(got.into_iter().map(&kept));
    }
    Ok(found)
}

pub fn placed(caller: &Caller, room: &str, places: Vec<i64>) -> Result<(Vec<Entry>, bool)> {
    let rows = acloud::db::statement(PLACED)
        .bind(caller.id.clone())
        .bind(room.to_owned())
        .bind(Json(places))
        .rows()?;
    let (rows, has_more) = fitting(rows, MOST);
    Ok((all(&caller.id, rows), has_more))
}

pub fn changed(caller: &Caller, room: &str, after: i64) -> Result<(Vec<Entry>, bool)> {
    let rows = acloud::db::statement(CHANGED)
        .bind(caller.id.clone())
        .bind(room.to_owned())
        .bind(after)
        .bind(i64::from(MOST) + 1)
        .rows()?;
    let (rows, has_more) = fitting(rows, MOST);
    Ok((all(&caller.id, rows), has_more))
}

pub fn in_turn(caller: &Caller, ids: &[String]) -> Result<Vec<Entry>> {
    let mut found = events(caller, ids)?;
    found.sort_by_key(|entry| ids.iter().position(|id| *id == entry.id));
    Ok(found)
}

struct Reading<'a> {
    me: &'a str,
    room: &'a str,
    thread: Option<&'a str>,
}

impl Reading<'_> {
    fn rows(&self, later: bool, from: i64, limit: u32) -> Result<(Vec<Row>, bool)> {
        let text = match (self.thread, later) {
            (None, false) => BEFORE,
            (None, true) => AFTER,
            (Some(_), false) => THREAD_BEFORE,
            (Some(_), true) => THREAD_AFTER,
        };
        let mut asked = acloud::db::statement(text)
            .bind(self.me.to_owned())
            .bind(self.room.to_owned())
            .bind(from)
            .bind(i64::from(limit) + 1);
        if let Some(root) = self.thread {
            asked = asked.bind(root.to_owned());
        }
        let (mut rows, has_more) = fitting(asked.rows()?, limit);
        if !later {
            rows.reverse();
        }
        Ok((rows, has_more))
    }
}

pub fn cursor(text: &str) -> Result<i64> {
    text.parse().map_err(|_| Error::invalid("problem.state"))
}

fn place_of(room: &str, event: &str) -> Result<i64> {
    let found: Option<(i64,)> = acloud::db::statement(
        r#"SELECT "position" FROM "said" WHERE "event" = $1 AND "room" = $2"#,
    )
    .bind(event.to_owned())
    .bind(room.to_owned())
    .one()?;
    found.map(|(place,)| place).ok_or_else(Error::not_found)
}

pub fn read(
    caller: &Caller,
    room: &str,
    thread: Option<&str>,
    position: &Position,
    limit: u32,
) -> Result<Timeline> {
    let limit = limit.clamp(1, MOST);
    let reading = Reading {
        me: &caller.id,
        room,
        thread,
    };
    let (rows, earlier, later) = match position {
        Position::Newest => {
            let (rows, more) = reading.rows(false, i64::MAX, limit)?;
            (rows, more, false)
        }
        Position::Before(from) => {
            let (rows, more) = reading.rows(false, cursor(from)?, limit)?;
            (rows, more, true)
        }
        Position::After(from) => {
            let (rows, more) = reading.rows(true, cursor(from)?, limit)?;
            (rows, true, more)
        }
        Position::Around(event) => {
            let place = place_of(room, event)?;
            let (mut rows, earlier) = reading.rows(false, place, limit / 2)?;
            let (after, later) = reading.rows(true, place - 1, limit - limit / 2)?;
            rows.extend(after);
            (rows, earlier, later)
        }
    };
    let edge = |row: Option<&Row>| row.map(|row| row.0.to_string());
    let previous = edge(rows.first()).filter(|_| earlier);
    let next = edge(rows.last()).filter(|_| later);
    Ok(Timeline {
        events: all(&caller.id, rows),
        previous,
        next,
    })
}

fn listed(rows: Vec<Weighed<Entry>>, limit: u32, me: &str) -> Timeline {
    let (rows, has_more) = fitting(rows, limit);
    let next = rows
        .last()
        .map(|row| row.0.to_string())
        .filter(|_| has_more);
    Timeline {
        events: all(me, rows),
        previous: None,
        next,
    }
}

pub fn files(caller: &Caller, room: &str, after: Option<&str>, limit: u32) -> Result<Timeline> {
    let limit = limit.clamp(1, MOST);
    let rows = acloud::db::statement(FILES)
        .bind(caller.id.clone())
        .bind(room.to_owned())
        .bind(after.map_or(Ok(i64::MAX), cursor)?)
        .bind(i64::from(limit) + 1)
        .rows()?;
    Ok(listed(rows, limit, &caller.id))
}

pub fn answered_by(
    caller: &Caller,
    room: &str,
    roots: Vec<String>,
) -> Result<Vec<(String, String)>> {
    if roots.is_empty() {
        return Ok(Vec::new());
    }
    acloud::db::statement(
        r#"SELECT s."root", o."name" FROM "said" s
            JOIN "membership" m ON m."room" = s."room" AND m."person" = $1 AND m."state" = 'join'
            JOIN "membership" o ON o."room" = s."room" AND o."person" = s."person"
            WHERE s."room" = $2 AND s."root" = ANY(ARRAY(SELECT jsonb_array_elements_text($3::jsonb)))
                AND s."kind" = 'message' AND NOT s."redacted" AND s."position" >= m."since"
            GROUP BY s."root", o."id", o."name" ORDER BY max(s."position") DESC"#,
    )
    .bind(caller.id.clone())
    .bind(room.to_owned())
    .bind(Json(roots))
    .rows()
}

pub fn blobs(ids: Vec<String>) -> Result<Vec<Blob>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let found: Vec<(String, Json<Blob>)> = acloud::db::statement(
        r#"SELECT DISTINCT ON (f."blob") f."blob", f."file" FROM (
                SELECT "blob", "file" FROM "said" UNION ALL
                SELECT "blob", "file" FROM "brought" WHERE "event" IS NOT NULL AND "file" IS NOT NULL
            ) f WHERE f."blob" = ANY(ARRAY(SELECT jsonb_array_elements_text($1::jsonb)))"#,
    )
    .bind(Json(ids))
    .rows()?;
    Ok(found.into_iter().map(|(_, blob)| blob.0).collect())
}
