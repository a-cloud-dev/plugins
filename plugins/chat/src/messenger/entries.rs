use acloud::blobs::Blob;
use acloud::prelude::*;

use super::types::{Entry, Given, Position, Reaction, Timeline};
use crate::context::Caller;

const MOST: u32 = 100;

type Row = (i64, Timestamp, Json<Entry>);

macro_rules! entry {
    () => {
        r#"jsonb_build_object('id', s."event", 'room', s."room", 'person', s."person",
            'kind', CASE WHEN s."emote" THEN 'emote' ELSE s."kind" END, 'whom', s."whom",
            'text', s."text", 'file', coalesce(s."file", (SELECT b."file" FROM "brought" b
                WHERE b."event" = s."event" AND s."kind" = 'encrypted' AND NOT s."redacted"
                ORDER BY (b."file" ->> 'size')::bigint DESC NULLS LAST LIMIT 1)), 'node', s."node",
            'change', CASE WHEN s."kind" = 'encrypted' THEN (SELECT jsonb_build_object('id', c."event", 'cursor',
                c."position", 'at', floor(extract(epoch FROM c."at") * 1000)::bigint, 'sealed', c."text")
                FROM "said" c WHERE c."about" = s."event" AND c."kind" = 'change' AND NOT c."redacted"
                ORDER BY c."position" DESC LIMIT 1) END, 'edited', s."edited", 'redacted', s."redacted",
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

macro_rules! said {
    ($rest:literal) => {
        concat!(
            r#"SELECT s."position", s."at", "#,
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
const PLACED: &str = said!(
    r#"WHERE s."room" = $2 AND s."kind" = 'encrypted' AND NOT s."redacted"
        AND s."position" = ANY(ARRAY(SELECT jsonb_array_elements_text($3::jsonb)::bigint))"#
);
const CHANGED: &str = said!(
    r#"JOIN (SELECT c."about", max(c."position") AS "last" FROM "said" c WHERE c."room" = $2 AND c."kind" = 'change'
            AND NOT c."redacted" AND c."position" > $3 GROUP BY c."about") n ON n."about" = s."event"
        WHERE s."room" = $2 AND NOT s."redacted" ORDER BY n."last" LIMIT $4"#
);
const FILES: &str = said!(
    r#"WHERE s."room" = $2 AND s."kind" = 'message' AND (s."blob" IS NOT NULL OR s."node" IS NOT NULL) AND s."position" < $3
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

pub fn placed(caller: &Caller, room: &str, places: Vec<i64>) -> Result<Vec<Entry>> {
    let rows = acloud::db::statement(PLACED)
        .bind(caller.id.clone())
        .bind(room.to_owned())
        .bind(Json(places))
        .rows()?;
    Ok(all(&caller.id, rows))
}

pub fn changed(caller: &Caller, room: &str, after: i64) -> Result<Vec<Entry>> {
    let rows = acloud::db::statement(CHANGED)
        .bind(caller.id.clone())
        .bind(room.to_owned())
        .bind(after)
        .bind(i64::from(MOST))
        .rows()?;
    Ok(all(&caller.id, rows))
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
        let mut rows: Vec<Row> = asked.rows()?;
        let has_more = rows.len() > limit as usize;
        rows.truncate(limit as usize);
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
