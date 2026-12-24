use std::collections::HashMap;

use acloud::blobs::Blob;
use acloud::prelude::*;

use super::names::{self, named};
use super::types::{Entry, Position, Reaction, Timeline};

const MOST: u32 = 100;
const SHORTEST: usize = 2;
const LONGEST: usize = 200;

type Row = (
    String,
    String,
    i64,
    String,
    String,
    Option<String>,
    String,
    Option<Json<Blob>>,
    bool,
    bool,
    Timestamp,
    Option<String>,
    Option<String>,
    Option<String>,
    i32,
    bool,
);

macro_rules! said {
    ($rest:literal) => {
        concat!(
            r#"SELECT s."event", s."room", s."position", s."person",
                CASE WHEN s."emote" THEN 'emote' ELSE s."kind" END, s."whom", s."text", s."file",
                s."edited", s."redacted", s."at", s."key", s."root", s."quoted", s."replies",
                EXISTS (SELECT 1 FROM "mention" n WHERE n."event" = s."event" AND n."person" = $1)
            FROM "said" s JOIN "membership" m ON m."room" = s."room" AND m."person" = $1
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
    r#"WHERE s."kind" = 'message' AND NOT s."redacted" AND s."position" < $3 AND s."text" ILIKE $2
        AND ($5::text IS NULL OR s."room" = $5) ORDER BY s."position" DESC LIMIT $4"#
);
const FILES: &str = said!(
    r#"WHERE s."room" = $2 AND s."kind" = 'message' AND s."blob" IS NOT NULL AND s."position" < $3
        ORDER BY s."position" DESC LIMIT $4"#
);

fn reactions(me: &str, entries: &[Entry]) -> Result<HashMap<String, Vec<Reaction>>> {
    let ids: Vec<String> = entries.iter().map(|entry| entry.id.clone()).collect();
    let rows: Vec<(String, String, String, String)> = acloud::db::statement(
        r#"SELECT "about", "text", "person", "event" FROM "said"
            WHERE "about" = ANY(ARRAY(SELECT jsonb_array_elements_text($1::jsonb)))
            AND "kind" = 'reaction' AND NOT "redacted" ORDER BY "position""#,
    )
    .bind(Json(ids))
    .rows()?;
    let mut found: HashMap<String, Vec<Reaction>> = HashMap::new();
    for (about, key, person, event) in rows {
        let given = found.entry(about).or_default();
        let at = given.iter().position(|one| one.key == key);
        let at = at.unwrap_or_else(|| {
            given.push(Reaction {
                key,
                count: 0,
                people: Vec::new(),
                mine: None,
            });
            given.len() - 1
        });
        if let Some(one) = given.get_mut(at) {
            one.count += 1;
            if person == me {
                one.mine = Some(event);
            }
            one.people.push(person);
        }
    }
    Ok(found)
}

fn entry(row: Row, me: &str) -> Entry {
    let mine = row.3 == me;
    Entry {
        id: row.0,
        room: row.1,
        cursor: u64::try_from(row.2).unwrap_or_default(),
        sender_name: String::new(),
        person: row.3,
        kind: row.4,
        whom: row.5,
        whom_name: String::new(),
        text: row.6,
        file: row.7.map(|file| file.0),
        edited: row.8,
        redacted: row.9,
        at: row.10,
        key: row.11.filter(|_| mine),
        thread: row.12,
        reply_to: row.13,
        replies: u32::try_from(row.14).unwrap_or_default(),
        to_me: row.15,
        reactions: Vec::new(),
    }
}

fn filled(rows: Vec<Row>, me: &str) -> Result<Vec<Entry>> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let mut entries: Vec<Entry> = rows.into_iter().map(|row| entry(row, me)).collect();
    let mut given = reactions(me, &entries)?;
    let people = entries
        .iter()
        .flat_map(|entry| std::iter::once(entry.person.as_str()).chain(entry.whom.as_deref()));
    let known = names::of(people)?;
    for entry in &mut entries {
        entry.sender_name = named(&known, &entry.person);
        entry.whom_name = entry
            .whom
            .as_ref()
            .map_or_else(String::new, |whom| named(&known, whom));
        entry.reactions = given.remove(&entry.id).unwrap_or_default();
    }
    Ok(entries)
}

pub fn events(ids: &[String]) -> Result<Vec<Entry>> {
    let me = me()?.id;
    let rows = acloud::db::statement(NAMED)
        .bind(me.clone())
        .bind(Json(ids.to_vec()))
        .rows()?;
    filled(rows, &me)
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

pub fn read(room: &str, thread: Option<&str>, position: &Position, limit: u32) -> Result<Timeline> {
    let me = super::access::joined(room)?.me;
    let limit = limit.clamp(1, MOST);
    let reading = Reading {
        me: &me,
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
    let edge = |row: Option<&Row>| row.map(|row| row.2.to_string());
    let previous = edge(rows.first()).filter(|_| earlier);
    let next = edge(rows.last()).filter(|_| later);
    Ok(Timeline {
        events: filled(rows, &me)?,
        previous,
        next,
    })
}

fn listed(rows: Vec<Row>, limit: u32, me: &str) -> Result<Timeline> {
    let mut rows = rows;
    let has_more = rows.len() > limit as usize;
    rows.truncate(limit as usize);
    let next = rows
        .last()
        .map(|row| row.2.to_string())
        .filter(|_| has_more);
    Ok(Timeline {
        events: filled(rows, me)?,
        previous: None,
        next,
    })
}

fn pattern(text: &str) -> String {
    let escaped = text
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

pub fn find(room: Option<&str>, text: &str, after: Option<&str>, limit: u32) -> Result<Timeline> {
    let length = text.chars().count();
    if !(SHORTEST..=LONGEST).contains(&length) {
        return Err(Error::invalid("problem.searchMore"));
    }
    let me = me()?.id;
    let limit = limit.clamp(1, MOST);
    let rows = acloud::db::statement(FOUND)
        .bind(me.clone())
        .bind(pattern(text))
        .bind(after.map_or(Ok(i64::MAX), cursor)?)
        .bind(i64::from(limit) + 1)
        .bind(room.map(str::to_owned))
        .rows()?;
    listed(rows, limit, &me)
}

pub fn files(room: &str, after: Option<&str>, limit: u32) -> Result<Timeline> {
    let me = super::access::joined(room)?.me;
    let limit = limit.clamp(1, MOST);
    let rows = acloud::db::statement(FILES)
        .bind(me.clone())
        .bind(room.to_owned())
        .bind(after.map_or(Ok(i64::MAX), cursor)?)
        .bind(i64::from(limit) + 1)
        .rows()?;
    listed(rows, limit, &me)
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
