use acloud::blobs::Blob;
use acloud::prelude::*;

use super::log;
use crate::context::Caller;

const NEWEST: i64 = i64::MAX;

#[data]
pub struct Removed {
    pub event: String,
    pub person: String,
    pub at: i64,
}

#[data]
pub struct Line {
    pub event: String,
    pub person: String,
    pub kind: String,
    pub emote: bool,
    pub whom: Option<String>,
    pub whom_name: String,
    pub text: String,
    pub file: Option<Blob>,
    pub root: Option<String>,
    pub quoted: Option<String>,
    pub about: Option<String>,
    pub redacted: bool,
    pub key: Option<String>,
    pub mentions: Vec<String>,
    pub removed: Option<Removed>,
}

#[data]
pub struct Hall {
    pub room: String,
    pub name: String,
    pub topic: String,
    pub kind: String,
    pub sealed: bool,
    pub past: bool,
    pub least: i32,
    pub maker: String,
    pub made_at: i64,
    pub state: String,
    pub notify: String,
    pub last: i64,
    pub heard: i64,
    pub read: i64,
    pub unread: u32,
    pub mentions: u32,
    pub typing: Vec<String>,
}

#[data]
pub struct Read {
    pub person: String,
    pub event: String,
    pub at: i64,
}

pub struct Thread {
    pub root: String,
    pub last: i64,
    pub count: u32,
    pub mine: bool,
}

pub struct Lines {
    pub found: Vec<(i64, Timestamp, Line)>,
    pub more: bool,
}

#[derive(Clone, Copy)]
pub struct Reach {
    pub backward: bool,
    pub from: Option<i64>,
    pub limit: u32,
}

macro_rules! line {
    () => {
        r#"SELECT s."position", s."at", jsonb_build_object('event', s."event", 'person', s."person",
            'kind', s."kind", 'emote', s."emote", 'whom', s."whom", 'whom_name', coalesce((
                SELECT o."name" FROM "membership" o WHERE o."room" = s."room" AND o."person" = s."whom"), ''),
            'text', s."text", 'file', s."file", 'root', s."root", 'quoted', s."quoted", 'about', s."about",
            'redacted', s."redacted", 'key', CASE WHEN s."person" = $1 THEN s."key" END,
            'mentions', coalesce((SELECT jsonb_agg(n."person" ORDER BY n."id") FROM "mention" n
                WHERE n."event" = s."event"), '[]'::jsonb),
            'removed', CASE WHEN s."redacted" THEN (SELECT jsonb_build_object('event', r."event",
                'person', r."person", 'at', floor(extract(epoch FROM r."at") * 1000)::bigint)
                FROM "said" r WHERE r."about" = s."event" AND r."kind" = 'removal' LIMIT 1) END)
            FROM "said" s "#
    };
}

macro_rules! seen {
    ($rest:literal) => {
        concat!(
            line!(),
            r#"JOIN "membership" m ON m."room" = s."room" AND m."person" = $1
                AND m."state" = 'join' AND s."position" >= m."since" WHERE s."room" = $2 "#,
            $rest
        )
    };
}

const BEFORE: &str = seen!(r#"AND s."position" < $3 ORDER BY s."position" DESC LIMIT $4"#);
const AFTER: &str = seen!(r#"AND s."position" >= $3 ORDER BY s."position" LIMIT $4"#);
const ONE: &str = seen!(r#"AND s."event" = $3"#);
const ABOUT_BEFORE: &str = seen!(
    r#"AND (s."about" = $5 OR s."root" = $5) AND ($6 = '' OR s."kind" = $6 OR ($6 = 'edit' AND s."kind" = 'change'))
        AND s."position" < $3 ORDER BY s."position" DESC LIMIT $4"#
);
const ABOUT_AFTER: &str = seen!(
    r#"AND (s."about" = $5 OR s."root" = $5) AND ($6 = '' OR s."kind" = $6 OR ($6 = 'edit' AND s."kind" = 'change'))
        AND s."position" >= $3 ORDER BY s."position" LIMIT $4"#
);
const PARTING: &str = concat!(
    line!(),
    r#"JOIN "membership" m ON m."room" = s."room" AND m."person" = $1 AND m."state" = 'leave'
        WHERE s."room" = $2 AND s."position" = m."position""#
);
const HALLS: &str = r#"SELECT jsonb_build_object('room', t."room", 'name', t."name", 'topic', t."topic",
    'kind', t."kind", 'sealed', t."encrypted", 'past', t."past", 'least',
    CASE WHEN t."shut" THEN 101 WHEN t."led" THEN 50 ELSE 0 END, 'maker', t."person",
    'made_at', floor(extract(epoch FROM t."made_at") * 1000)::bigint,
    'state', m."state", 'notify', m."notify", 'last', t."last",
    'heard', floor(extract(epoch FROM t."heard") * 1000)::bigint,
    'read', (SELECT coalesce(sum(o."read"), 0) FROM "membership" o WHERE o."room" = t."room"),
    'unread', CASE WHEN m."state" = 'join' AND m."notify" = 'everything' THEN
        (SELECT count(*) FROM (SELECT 1 FROM "said" s WHERE s."room" = t."room"
            AND s."kind" IN ('message', 'encrypted') AND s."position" > m."read" AND s."person" <> $1
            AND NOT s."redacted" ORDER BY s."position" LIMIT 100) u) ELSE 0 END,
    'mentions', CASE WHEN m."state" = 'join' AND m."notify" <> 'nothing' THEN
        (SELECT count(*) FROM "mention" n WHERE n."person" = $1 AND n."room" = t."room"
            AND n."position" > m."read") ELSE 0 END,
    'typing', coalesce((SELECT jsonb_agg(w."person" ORDER BY w."person") FROM "typing" w
        WHERE w."room" = t."room" AND w."until" > now()), '[]'::jsonb))
    FROM "membership" m JOIN "conversation" t ON t."room" = m."room"
    WHERE m."person" = $1 AND m."state" IN ('join', 'invite') AND ($2 = '' OR m."room" = $2)
    ORDER BY t."room""#;
const READS: &str = r#"SELECT jsonb_build_object('person', o."person", 'event', o."read_event",
    'at', floor(extract(epoch FROM s."at") * 1000)::bigint)
    FROM "membership" o JOIN "said" s ON s."event" = o."read_event"
    WHERE o."room" = $2 AND o."state" = 'join' AND EXISTS (SELECT 1 FROM "membership" m
        WHERE m."room" = $2 AND m."person" = $1 AND m."state" = 'join') ORDER BY o."person""#;
const THREADS: &str = r#"SELECT s."root", max(s."position"), count(*),
    bool_or(s."person" = $1 OR r."person" = $1)
    FROM "said" s JOIN "said" r ON r."event" = s."root"
    JOIN "membership" m ON m."room" = s."room" AND m."person" = $1 AND m."state" = 'join'
        AND r."position" >= m."since"
    WHERE s."room" = $2 AND s."root" IS NOT NULL AND s."kind" IN ('message', 'encrypted') AND NOT s."redacted"
    GROUP BY s."root" HAVING max(s."position") < $3 ORDER BY 2 DESC LIMIT $4"#;

type Row = (i64, Timestamp, Json<Line>);

fn counted(rows: Vec<Row>, limit: u32) -> Lines {
    let limit = usize::try_from(limit).unwrap_or(usize::MAX);
    let more = rows.len() > limit;
    let found = rows
        .into_iter()
        .take(limit)
        .map(|(position, at, line)| (position, at, line.0))
        .collect();
    Lines { found, more }
}

fn start(reach: Reach) -> i64 {
    reach
        .from
        .unwrap_or(if reach.backward { NEWEST } else { 0 })
}

pub fn lines(caller: &Caller, room: &str, reach: Reach) -> Result<Lines> {
    let rows = acloud::db::statement(if reach.backward { BEFORE } else { AFTER })
        .bind(caller.id.clone())
        .bind(room.to_owned())
        .bind(start(reach))
        .bind(i64::from(reach.limit) + 1)
        .rows()?;
    Ok(counted(rows, reach.limit))
}

pub fn about(
    caller: &Caller,
    room: &str,
    (event, kind): (&str, &str),
    reach: Reach,
) -> Result<Lines> {
    let statement = if reach.backward {
        ABOUT_BEFORE
    } else {
        ABOUT_AFTER
    };
    let rows = acloud::db::statement(statement)
        .bind(caller.id.clone())
        .bind(room.to_owned())
        .bind(start(reach))
        .bind(i64::from(reach.limit) + 1)
        .bind(event.to_owned())
        .bind(kind.to_owned())
        .rows()?;
    Ok(counted(rows, reach.limit))
}

fn single(row: Option<Row>) -> Option<(i64, Timestamp, Line)> {
    row.map(|(position, at, line)| (position, at, line.0))
}

pub fn line(caller: &Caller, room: &str, event: &str) -> Result<(i64, Timestamp, Line)> {
    let row = acloud::db::statement(ONE)
        .bind(caller.id.clone())
        .bind(room.to_owned())
        .bind(event.to_owned())
        .one()?;
    single(row).ok_or_else(Error::not_found)
}

pub fn parting(caller: &Caller, room: &str) -> Result<Option<(i64, Timestamp, Line)>> {
    let row = acloud::db::statement(PARTING)
        .bind(caller.id.clone())
        .bind(room.to_owned())
        .one()?;
    Ok(single(row))
}

pub fn halls(caller: &Caller, room: &str) -> Result<Vec<Hall>> {
    let rows: Vec<(Json<Hall>,)> = acloud::db::statement(HALLS)
        .bind(caller.id.clone())
        .bind(room.to_owned())
        .rows()?;
    Ok(rows.into_iter().map(|(hall,)| hall.0).collect())
}

pub fn reads(caller: &Caller, room: &str) -> Result<Vec<Read>> {
    let rows: Vec<(Json<Read>,)> = acloud::db::statement(READS)
        .bind(caller.id.clone())
        .bind(room.to_owned())
        .rows()?;
    Ok(rows.into_iter().map(|(read,)| read.0).collect())
}

pub fn threads(caller: &Caller, room: &str, reach: Reach) -> Result<(Vec<Thread>, bool)> {
    let limit = usize::try_from(reach.limit).unwrap_or(usize::MAX);
    let rows: Vec<(String, i64, i64, bool)> = acloud::db::statement(THREADS)
        .bind(caller.id.clone())
        .bind(room.to_owned())
        .bind(reach.from.unwrap_or(NEWEST))
        .bind(i64::from(reach.limit) + 1)
        .rows()?;
    let more = rows.len() > limit;
    let shown = rows.into_iter().take(limit);
    let found = shown.map(|(root, last, count, mine)| Thread {
        root,
        last,
        count: u32::try_from(count).unwrap_or(u32::MAX),
        mine,
    });
    Ok((found.collect(), more))
}

pub fn near(caller: &Caller) -> Result<Vec<String>> {
    let rows: Vec<(String,)> = acloud::db::statement(
        r#"SELECT DISTINCT o."person" FROM "membership" m
            JOIN "conversation" t ON t."room" = m."room" AND t."encrypted"
            JOIN "membership" o ON o."room" = m."room" AND o."state" IN ('join', 'invite')
            WHERE m."person" = $1 AND m."state" = 'join'"#,
    )
    .bind(caller.id.clone())
    .rows()?;
    Ok(rows.into_iter().map(|(person,)| person).collect())
}

pub fn reachable(caller: &Caller, people: &[String]) -> Result<Vec<String>> {
    let rows: Vec<(String,)> = acloud::db::statement(
        r#"SELECT p.person FROM jsonb_array_elements_text($2::jsonb) AS p(person)
            WHERE p.person = $1 OR EXISTS (SELECT 1 FROM "membership" m
                JOIN "membership" o ON o."room" = m."room" AND o."state" IN ('join', 'invite')
                WHERE m."person" = $1 AND m."state" IN ('join', 'invite') AND o."person" = p.person)
            ORDER BY p.person"#,
    )
    .bind(caller.id.clone())
    .bind(Json(people.to_vec()))
    .rows()?;
    Ok(rows.into_iter().map(|(person,)| person).collect())
}

pub fn written(caller: &Caller, key: &str) -> Result<Option<String>> {
    log::known(&caller.id, key)
}

pub fn read_quietly(caller: &Caller, room: &str, event: &str) -> Result<()> {
    let (position, _, _) = line(caller, room, event)?;
    acloud::db::statement(
        r#"UPDATE "membership" SET "read" = $3 WHERE "room" = $1 AND "person" = $2 AND "read" < $3"#,
    )
    .bind(room.to_owned())
    .bind(caller.id.clone())
    .bind(position)
    .execute()
    .map(drop)
}

pub fn may_read(caller: &Caller, blob: &str) -> Result<bool> {
    let found: Option<(bool,)> = acloud::db::statement(
        r#"SELECT EXISTS (SELECT 1 FROM "said" s JOIN "membership" m ON m."room" = s."room"
            AND m."person" = $1 AND m."state" = 'join' AND s."position" >= m."since"
            WHERE s."blob" = $2)"#,
    )
    .bind(caller.id.clone())
    .bind(blob.to_owned())
    .one()?;
    Ok(found.is_some_and(|(is_seen,)| is_seen))
}
