use acloud::blobs::Blob;
use acloud::prelude::*;

use super::types::{Entry, Given, Position, Reaction, Timeline};
use crate::context::Caller;

const MOST: u32 = 100;
const SHORTEST: usize = 2;
const LONGEST: usize = 200;

type Row = (i64, Timestamp, Json<Entry>);

macro_rules! entry {
    () => {
        r#"jsonb_build_object('id', s."event", 'room', s."room", 'person', s."person",
            'kind', CASE WHEN s."emote" THEN 'emote' ELSE s."kind" END, 'whom', s."whom",
            'text', s."text", 'file', s."file", 'edited', s."edited", 'redacted', s."redacted",
            'thread', s."root", 'reply_to', s."quoted", 'replies', s."replies",
            'key', CASE WHEN s."person" = $1 THEN s."key" END,
            'to_me', EXISTS (SELECT 1 FROM "mention" n WHERE n."event" = s."event" AND n."person" = $1),
            'sender_name', coalesce((SELECT o."name" FROM "membership" o
                WHERE o."room" = s."room" AND o."person" = s."person"), ''),
            'whom_name', coalesce((SELECT o."name" FROM "membership" o
                WHERE o."room" = s."room" AND o."person" = s."whom"), ''),
            'given', coalesce((SELECT jsonb_agg(jsonb_build_object(
                    'key', r."text", 'person', r."person", 'event', r."event") ORDER BY r."position")
                FROM "said" r WHERE r."about" = s."event" AND r."kind" = 'reaction' AND NOT r."redacted"),
                '[]'::jsonb))"#
    };
}
pub(super) use entry;

macro_rules! said {
    ($rest:literal) => {
        said!("position", $rest)
    };
    ($cursor:literal, $rest:literal) => {
        concat!(
            "SELECT s.\"",
            $cursor,
            r#"", s."at", "#,
            entry!(),
            r#" FROM "said" s JOIN "membership" m ON m."room" = s."room" AND m."person" = $1
                AND m."state" = 'join' AND s."position" >= m."since" "#,
            $rest
        )
    };
}

const BEFORE: &str = said!(
    r#"WHERE s."room" = $2 AND s."shown" AND s."position" < $3 ORDER BY s."position" DESC LIMIT $4"#
);
const AFTER: &str = said!(
    r#"WHERE s."room" = $2 AND s."shown" AND s."position" > $3 ORDER BY s."position" LIMIT $4"#
);
const THREAD_BEFORE: &str = said!(
    r#"WHERE s."room" = $2 AND s."root" = $5 AND s."position" < $3 ORDER BY s."position" DESC LIMIT $4"#
);
const THREAD_AFTER: &str = said!(
    r#"WHERE s."room" = $2 AND s."root" = $5 AND s."position" > $3 ORDER BY s."position" LIMIT $4"#
);
const NAMED: &str = said!(
    r#"WHERE s."event" = ANY(ARRAY(SELECT jsonb_array_elements_text($2::jsonb)))
        AND s."kind" IN ('message', 'encrypted')"#
);
const FOUND: &str = said!(
    "id",
    r#"WHERE s."kind" = 'message' AND NOT s."redacted" AND s."id" < $3 AND s."text" ILIKE $2
        AND ($5::text IS NULL OR s."room" = $5) ORDER BY s."id" DESC LIMIT $4"#
);
const FILES: &str = said!(
    r#"WHERE s."room" = $2 AND s."kind" = 'message' AND s."blob" IS NOT NULL AND s."position" < $3
        ORDER BY s."position" DESC LIMIT $4"#
);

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
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = acloud::db::statement(NAMED)
        .bind(caller.id.clone())
        .bind(Json(ids.to_vec()))
        .rows()?;
    Ok(all(&caller.id, rows))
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
        let mut rows: Vec<Row> = asked.rows()?;
        let has_more = rows.len() > limit as usize;
        rows.truncate(limit as usize);
        if !later {
            rows.reverse();
        }
        Ok((rows, has_more))
    }
}

fn cursor(text: &str) -> Result<i64> {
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

fn listed(mut rows: Vec<Row>, limit: u32, me: &str) -> Timeline {
    let has_more = rows.len() > limit as usize;
    rows.truncate(limit as usize);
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

fn pattern(text: &str) -> String {
    let escaped = text
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

pub fn find(
    caller: &Caller,
    room: Option<&str>,
    text: &str,
    after: Option<&str>,
    limit: u32,
) -> Result<Timeline> {
    let length = text.chars().count();
    if !(SHORTEST..=LONGEST).contains(&length) {
        return Err(Error::invalid("problem.searchMore"));
    }
    let limit = limit.clamp(1, MOST);
    let rows = acloud::db::statement(FOUND)
        .bind(caller.id.clone())
        .bind(pattern(text))
        .bind(after.map_or(Ok(i64::MAX), cursor)?)
        .bind(i64::from(limit) + 1)
        .bind(room.map(str::to_owned))
        .rows()?;
    Ok(listed(rows, limit, &caller.id))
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
        r#"SELECT DISTINCT ON ("blob") "blob", "file" FROM "said"
            WHERE "blob" = ANY(ARRAY(SELECT jsonb_array_elements_text($1::jsonb)))"#,
    )
    .bind(Json(ids))
    .rows()?;
    Ok(found.into_iter().map(|(_, blob)| blob.0).collect())
}
