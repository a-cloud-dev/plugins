use std::time::Duration;

use acloud::prelude::*;

use super::access::{self, MANAGES};
use super::tables::{Membership, Typing};
use super::types::{Details, Latest, Member, Notify, Receipt, Room, RoomPage};
use crate::context::Caller;

const MOST: u32 = 250;
const AHEAD: Duration = Duration::from_secs(86400);

type Row = (
    String,
    String,
    String,
    String,
    bool,
    String,
    Timestamp,
    i64,
    i64,
    Option<Timestamp>,
    Option<Json<Latest>>,
);

macro_rules! rooms {
    ($topic:literal, $rest:literal) => {
        concat!(
            r#"SELECT t."room", t."kind",
                CASE WHEN t."name" <> '' THEN t."name" ELSE coalesce((
                    SELECT string_agg(o."name", ', ' ORDER BY o."id") FROM (
                        SELECT o."id", o."name" FROM "membership" o
                        WHERE o."room" = t."room" AND o."person" <> $1
                            AND (t."kind" = 'dm' OR o."state" IN ('join', 'invite'))
                        ORDER BY o."id" LIMIT 4) o), CASE WHEN t."kind" = 'dm' THEN m."name" ELSE '' END) END,
                "#,
            $topic,
            r#", t."encrypted", m."state",
                t."heard",
                CASE WHEN m."state" = 'join' AND m."notify" = 'everything' THEN
                    (SELECT count(*) FROM (SELECT 1 FROM "said" s WHERE s."room" = t."room"
                        AND s."kind" IN ('message', 'encrypted') AND s."position" > m."read" AND s."person" <> $1
                        AND NOT s."redacted" ORDER BY s."position" LIMIT 100) u) ELSE 0 END,
                CASE WHEN m."state" = 'join' AND m."notify" <> 'nothing' THEN
                    (SELECT count(*) FROM "mention" n WHERE n."person" = $1 AND n."room" = t."room"
                        AND n."position" > m."read") ELSE 0 END,
                s."at", CASE WHEN s."event" IS NOT NULL THEN jsonb_build_object(
                    'id', s."event", 'person', s."person",
                    'text', CASE WHEN s."kind" <> 'message' THEN '' WHEN s."text" = '' AND s."file" IS NOT NULL
                        THEN s."file" ->> 'name' ELSE left(s."text", 300) END, 'carries', s."node" IS NOT NULL,
                    'sender_name', coalesce((SELECT o."name" FROM "membership" o
                        WHERE o."room" = s."room" AND o."person" = s."person"), '')) END FROM "membership" m JOIN "conversation" t ON t."room" = m."room"
            LEFT JOIN LATERAL (SELECT * FROM "said" s WHERE s."room" = t."room"
                AND s."kind" IN ('message', 'encrypted') AND NOT s."redacted" AND s."position" >= m."since"
                AND m."state" = 'join' ORDER BY s."position" DESC LIMIT 1) s ON true
            WHERE m."person" = $1 AND m."state" IN ('join', 'invite') "#,
            $rest
        )
    };
}

const LISTED: &str = rooms!(
    r#"left(t."topic", 200)"#,
    r#"AND (t."heard", t."room") < ($2, $3) ORDER BY t."heard" DESC, t."room" DESC LIMIT $4"#
);
const CHOSEN: &str = rooms!(
    r#"t."topic""#,
    r#"AND m."room" = ANY(ARRAY(SELECT jsonb_array_elements_text($2::jsonb)))"#
);

fn count(number: i64) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}

fn shown(row: Row) -> Room {
    let latest = row.9.zip(row.10);
    Room {
        id: row.0,
        kind: row.1,
        name: row.2,
        topic: row.3,
        encrypted: row.4,
        invited: row.5 == "invite",
        unread: count(row.7).max(count(row.8)),
        mentions: count(row.8),
        latest: latest.map(|(at, said)| Latest { at, ..said.0 }),
    }
}

fn place(text: &str) -> Option<(Timestamp, &str)> {
    let (heard, room) = text.split_once(' ')?;
    Some((Timestamp::from_unix_micros(heard.parse().ok()?), room))
}

pub fn rooms(caller: &Caller, after: Option<&str>, limit: u32) -> Result<RoomPage> {
    let limit = limit.clamp(1, MOST);
    let (heard, room) = match after {
        Some(text) => place(text).ok_or_else(|| Error::invalid("problem.state"))?,
        None => (Timestamp::now().plus(AHEAD), ""),
    };
    let mut rows: Vec<Row> = acloud::db::statement(LISTED)
        .bind(caller.id.clone())
        .bind(heard)
        .bind(room.to_owned())
        .bind(i64::from(limit) + 1)
        .rows()?;
    let has_more = rows.len() > limit as usize;
    rows.truncate(limit as usize);
    let next = rows
        .last()
        .map(|row| format!("{} {}", row.6.unix_micros(), row.0))
        .filter(|_| has_more);
    Ok(RoomPage {
        items: rows.into_iter().map(shown).collect(),
        next,
    })
}

pub fn summaries(caller: &Caller, rooms: &[String]) -> Result<Vec<Room>> {
    let rows: Vec<Row> = acloud::db::statement(CHOSEN)
        .bind(caller.id.clone())
        .bind(Json(rooms.to_vec()))
        .rows()?;
    Ok(rows.into_iter().map(shown).collect())
}

fn typing(room: &str) -> Result<Vec<String>> {
    let found = Typing::query()
        .filter(Typing::ROOM.eq(room))
        .filter(Typing::UNTIL.gt(Timestamp::now()))
        .all()?;
    Ok(found.into_iter().map(|one| one.person).collect())
}

pub fn open(caller: &Caller, room: &str) -> Result<Details> {
    let summary = summaries(caller, &[room.to_owned()])?
        .pop()
        .ok_or_else(Error::not_found)?;
    let found = Membership::query()
        .filter(Membership::ROOM.eq(room))
        .filter(Membership::STATE.is_in(["join", "invite"]))
        .all()?;
    let own = found.iter().find(|one| one.person == caller.id);
    let own = own.ok_or_else(Error::not_found)?;
    let (power, notify) = (own.power, Notify::named(&own.notify));
    let is_inside = !summary.invited;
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
            name: one.name,
            person: one.person,
            membership: one.state,
            power: one.power,
        })
        .collect();
    let talk = access::talk(room)?;
    let led = talk.led;
    let can_send = is_inside && !summary.encrypted && !talk.shut;
    let can_seal = is_inside && summary.encrypted && !talk.shut;
    Ok(Details {
        members,
        can_seal,
        can_send,
        can_begin: can_send && (!led || power >= MANAGES),
        led,
        can_invite: is_inside && !talk.shut && summary.kind != "dm",
        can_manage: is_inside && !talk.shut && power >= MANAGES,
        notify,
        receipts,
        typing: typing(room)?,
        room: summary,
    })
}
