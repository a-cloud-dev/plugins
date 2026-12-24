use std::collections::HashMap;

use acloud::prelude::*;

use super::access::{self, MANAGES};
use super::entries;
use super::names::{self, named};
use super::tables::{Membership, Typing};
use super::types::{Details, Entry, Member, Notify, Receipt, Room, RoomPage};

const MOST: u32 = 100;

type Row = (
    String,
    String,
    String,
    String,
    bool,
    String,
    i64,
    i64,
    i64,
    Option<String>,
);

macro_rules! rooms {
    ($rest:literal) => {
        concat!(
            r#"SELECT t."room", t."kind", t."name", t."topic", t."encrypted", m."state",
                CASE WHEN m."state" = 'join' THEN t."last" ELSE m."position" END,
                CASE WHEN m."state" = 'join' AND m."notify" = 'everything' THEN
                    (SELECT count(*) FROM (SELECT 1 FROM "said" s WHERE s."room" = t."room"
                        AND s."kind" = 'message' AND s."position" > m."read" AND s."person" <> $1
                        AND NOT s."redacted" LIMIT 100) u) ELSE 0 END,
                CASE WHEN m."state" = 'join' AND m."notify" <> 'nothing' THEN
                    (SELECT count(*) FROM "mention" n WHERE n."person" = $1 AND n."room" = t."room"
                        AND n."position" > m."read") ELSE 0 END,
                CASE WHEN m."state" = 'join' THEN
                    (SELECT s."event" FROM "said" s WHERE s."room" = t."room" AND s."kind" = 'message'
                        AND NOT s."redacted" AND s."position" >= m."since"
                        ORDER BY s."position" DESC LIMIT 1) END
            FROM "membership" m JOIN "conversation" t ON t."room" = m."room"
            WHERE m."person" = $1 AND m."state" IN ('join', 'invite') "#,
            $rest
        )
    };
}

const LISTED: &str = rooms!(
    r#"AND CASE WHEN m."state" = 'join' THEN t."last" ELSE m."position" END < $2
        ORDER BY 7 DESC LIMIT $3"#
);
const CHOSEN: &str =
    rooms!(r#"AND m."room" = ANY(ARRAY(SELECT jsonb_array_elements_text($2::jsonb)))"#);

fn others(me: &str, rooms: Vec<String>) -> Result<HashMap<String, String>> {
    if rooms.is_empty() {
        return Ok(HashMap::new());
    }
    let found: Vec<(String, String)> = acloud::db::statement(
        r#"SELECT "room", "person" FROM (
                SELECT m."room", m."person", row_number() OVER (PARTITION BY m."room" ORDER BY m."id") AS "turn"
                FROM "membership" m JOIN "conversation" t ON t."room" = m."room"
                WHERE m."room" = ANY(ARRAY(SELECT jsonb_array_elements_text($2::jsonb)))
                AND m."person" <> $1 AND (t."kind" = 'dm' OR m."state" IN ('join', 'invite'))
            ) o WHERE "turn" <= 4 ORDER BY "turn""#,
    )
    .bind(me.to_owned())
    .bind(Json(rooms))
    .rows()?;
    let known = names::of(found.iter().map(|(_, person)| person.as_str()))?;
    let mut titles: HashMap<String, Vec<String>> = HashMap::new();
    for (room, person) in found {
        titles.entry(room).or_default().push(named(&known, &person));
    }
    Ok(titles
        .into_iter()
        .map(|(room, names)| (room, names.join(", ")))
        .collect())
}

fn count(number: i64) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}

fn shown(me: &str, rows: Vec<Row>) -> Result<Vec<Room>> {
    let unnamed = rows.iter().filter(|row| row.2.is_empty());
    let mut titles = others(me, unnamed.map(|row| row.0.clone()).collect())?;
    let latest: Vec<String> = rows.iter().filter_map(|row| row.9.clone()).collect();
    let mut latest: HashMap<String, Entry> = if latest.is_empty() {
        HashMap::new()
    } else {
        entries::events(&latest)?
            .into_iter()
            .map(|entry| (entry.room.clone(), entry))
            .collect()
    };
    Ok(rows
        .into_iter()
        .map(|row| Room {
            latest: latest.remove(&row.0),
            name: if row.2.is_empty() {
                titles.remove(&row.0).unwrap_or_default()
            } else {
                row.2
            },
            id: row.0,
            kind: row.1,
            topic: row.3,
            encrypted: row.4,
            invited: row.5 == "invite",
            unread: count(row.7).max(count(row.8)),
            mentions: count(row.8),
        })
        .collect())
}

pub fn rooms(after: Option<&str>, limit: u32) -> Result<RoomPage> {
    let me = me()?.id;
    let limit = limit.clamp(1, MOST);
    let before = match after {
        Some(text) => text.parse().map_err(|_| Error::invalid("problem.state"))?,
        None => i64::MAX,
    };
    let mut rows: Vec<Row> = acloud::db::statement(LISTED)
        .bind(me.clone())
        .bind(before)
        .bind(i64::from(limit) + 1)
        .rows()?;
    let has_more = rows.len() > limit as usize;
    rows.truncate(limit as usize);
    let next = rows
        .last()
        .map(|row| row.6.to_string())
        .filter(|_| has_more);
    Ok(RoomPage {
        items: shown(&me, rows)?,
        next,
    })
}

pub fn summaries(rooms: &[String]) -> Result<Vec<Room>> {
    let me = me()?.id;
    let rows = acloud::db::statement(CHOSEN)
        .bind(me.clone())
        .bind(Json(rooms.to_vec()))
        .rows()?;
    shown(&me, rows)
}

fn typing(room: &str) -> Result<Vec<String>> {
    let found = Typing::query()
        .filter(Typing::ROOM.eq(room))
        .filter(Typing::UNTIL.gt(Timestamp::now()))
        .all()?;
    Ok(found.into_iter().map(|one| one.person).collect())
}

pub fn open(room: &str) -> Result<Details> {
    let access = access::known(room)?;
    let summary = summaries(&[room.to_owned()])?
        .pop()
        .ok_or_else(Error::not_found)?;
    let found = Membership::query()
        .filter(Membership::ROOM.eq(room))
        .filter(Membership::STATE.is_in(["join", "invite"]))
        .all()?;
    let known = names::of(found.iter().map(|one| one.person.as_str()))?;
    let is_inside = access.own.state == "join";
    let receipts = found
        .iter()
        .filter(|one| one.state == "join")
        .filter_map(|one| {
            Some(Receipt {
                person: one.person.clone(),
                event: one.read_event.clone()?,
            })
        })
        .collect();
    let members = found
        .into_iter()
        .map(|one| Member {
            name: named(&known, &one.person),
            person: one.person,
            membership: one.state,
            power: one.power,
        })
        .collect();
    Ok(Details {
        room: summary,
        members,
        can_send: is_inside && !access.talk.encrypted,
        can_invite: is_inside && access.talk.kind != "dm",
        can_manage: is_inside && access.own.power >= MANAGES,
        notify: Notify::named(&access.own.notify),
        receipts,
        typing: typing(room)?,
    })
}
