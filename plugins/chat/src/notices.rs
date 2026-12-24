use crate::messenger::{self as chat, Entry};
use acloud::prelude::*;

use crate::calls;
use crate::context::{Caller, shortened};
use crate::frame::RoomLine;
use crate::live;
use crate::tables::Notice;

const MOST_SHOWN: u32 = 200;
const KEPT_DAYS: i64 = 30;

#[data]
pub struct NoticeLine {
    pub id: Id,
    pub kind: String,
    pub room: String,
    pub room_name: String,
    pub direct: bool,
    pub event: String,
    pub root: Option<String>,
    pub name: String,
    pub sign: String,
    pub words: String,
    pub at: Timestamp,
    pub seen: bool,
}

pub struct Told<'a> {
    pub kind: &'a str,
    pub room: &'a str,
    pub event: &'a str,
    pub root: Option<&'a str>,
    pub sign: &'a str,
    pub words: &'a str,
}

pub fn tell(caller: &Caller, people: &[String], told: &Told<'_>) -> Result<()> {
    let others: Vec<String> = people
        .iter()
        .filter(|person| **person != caller.id)
        .cloned()
        .collect();
    if others.is_empty() {
        return Ok(());
    }
    acloud::db::statement(
        r#"INSERT INTO "notice" ("person", "room", "event", "root", "kind", "by", "name", "sign", "words", "at", "seen")
            SELECT value, $2, $3, $4, $5, $6, $7, $8, $9, $10, false FROM jsonb_array_elements_text($1::jsonb)
            ON CONFLICT ("person", "event", "kind", "by", "sign") DO NOTHING"#,
    )
    .bind(Json(others.clone()))
    .bind(told.room.to_owned())
    .bind(told.event.to_owned())
    .bind(told.root.map(str::to_owned))
    .bind(told.kind.to_owned())
    .bind(caller.id.clone())
    .bind(caller.name.clone())
    .bind(told.sign.to_owned())
    .bind(shortened(told.words, 160))
    .bind(Timestamp::now())
    .execute()?;
    for person in others {
        live::inbox_changed(&person)?;
    }
    Ok(())
}

pub fn reacted(caller: &Caller, entry: &Entry, sign: &str, on: bool) -> Result<()> {
    let author = &entry.person;
    if on {
        let told = Told {
            kind: "reaction",
            room: &entry.room,
            event: &entry.id,
            root: entry.thread.as_deref(),
            sign,
            words: entry.text(),
        };
        return tell(caller, std::slice::from_ref(author), &told);
    }
    acloud::db::statement(
        r#"DELETE FROM "notice" WHERE "event" = $1 AND "kind" = 'reaction' AND "by" = $2 AND "sign" = $3"#,
    )
    .bind(entry.id.clone())
    .bind(caller.id.clone())
    .bind(sign.to_owned())
    .execute()?;
    live::inbox_changed(author)
}

pub fn forget_event(event: &str) -> Result<()> {
    acloud::db::statement(r#"DELETE FROM "notice" WHERE "event" = $1"#)
        .bind(event.to_owned())
        .execute()
        .map(drop)
}

pub fn forget_old() -> Result<()> {
    let limit = Timestamp::now().unix_seconds() - KEPT_DAYS * 86_400;
    acloud::db::statement(r#"DELETE FROM "notice" WHERE "at" < $1"#)
        .bind(Timestamp::from_unix_seconds(limit))
        .execute()
        .map(drop)
}

pub fn lines(caller: &Caller, rooms: &[RoomLine]) -> Result<Vec<NoticeLine>> {
    let ringing = calls::ringing_events(&caller.id)?;
    let found = Notice::query()
        .filter(Notice::PERSON.eq(caller.id.as_str()))
        .order_by_desc("at")
        .page(Page {
            offset: 0,
            limit: MOST_SHOWN,
        })
        .all()?;
    let events: Vec<String> = found.iter().map(|one| one.event.clone()).collect();
    let hidden = chat::hidden(&events)?;
    Ok(found
        .into_iter()
        .filter(|notice| !ringing.contains(&notice.event) && !hidden.contains(&notice.event))
        .filter_map(|notice| {
            let room = rooms.iter().find(|room| room.id == notice.room)?;
            Some(NoticeLine {
                id: notice.id,
                kind: notice.kind,
                room_name: room.name.clone(),
                direct: !room.is_channel(),
                room: notice.room,
                event: notice.event,
                root: notice.root,
                name: notice.name,
                sign: notice.sign,
                words: notice.words,
                at: notice.at,
                seen: notice.seen,
            })
        })
        .collect())
}

pub fn seen_in(me: &str, rooms: &[String]) -> Result<()> {
    acloud::db::statement(
        r#"UPDATE "notice" SET "seen" = true WHERE "person" = $1 AND NOT "seen"
            AND "room" = ANY(ARRAY(SELECT jsonb_array_elements_text($2::jsonb)))"#,
    )
    .bind(me.to_owned())
    .bind(Json(rooms.to_vec()))
    .execute()
    .map(drop)
}

pub fn seen_all(caller: &Caller) -> Result<()> {
    acloud::db::statement(
        r#"UPDATE "notice" SET "seen" = true WHERE "person" = $1 AND NOT "seen""#,
    )
    .bind(caller.id.clone())
    .execute()?;
    live::inbox_changed(&caller.id)
}
