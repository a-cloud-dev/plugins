use acloud::prelude::*;

use super::access::OWNS;
use super::log::{self, Fresh};
use super::removal::let_go;
use super::tables::{Conversation, Membership, Said};
use super::{members, settling, tally};
use crate::work;

const AT_ONCE: i64 = 400;
const GONE: &str = "gone";
const ROOMS_AT_ONCE: i64 = 500;

#[data]
pub struct Parted {
    pub room: String,
    pub person: String,
    pub chosen: Option<String>,
}

fn joined(room: &str) -> Result<Vec<Membership>> {
    Membership::query()
        .filter(Membership::ROOM.eq(room))
        .filter(Membership::STATE.eq("join"))
        .order_by(Membership::ID)
        .all()
}

fn pass_on(room: &str, chosen: Option<&str>) -> Result<()> {
    let inside = joined(room)?;
    if inside.iter().any(|one| one.power >= OWNS) {
        return Ok(());
    }
    let is_chosen = |one: &Membership| Some(one.person.as_str()) == chosen;
    let strongest = inside
        .into_iter()
        .rev()
        .max_by_key(|one| (is_chosen(one), one.power));
    let Some(heir) = strongest else {
        return Ok(());
    };
    let given = Fresh {
        room: room.to_owned(),
        person: heir.person.clone(),
        kind: "role",
        whom: Some(heir.person.clone()),
        text: OWNS.to_string(),
        ..Fresh::default()
    };
    Membership {
        power: OWNS,
        ..heir
    }
    .update()?;
    let mut numbers = tally::reserve(room, 1)?;
    log::append(&mut numbers, &[given]).map(drop)
}

pub fn part(parted: &Parted) -> Result<()> {
    let Parted {
        room,
        person,
        chosen,
    } = parted;
    let Some(member) = super::access::membership(room, person)? else {
        return Ok(());
    };
    tally::hold(room)?;
    if matches!(member.state.as_str(), "join" | "invite") {
        members::gone(member, person)?;
        settling::mark(room, "", false)?;
    }
    acloud::db::statement(
        r#"UPDATE "membership" SET "state" = $3 WHERE "room" = $1 AND "person" = $2"#,
    )
    .bind(room.clone())
    .bind(person.clone())
    .bind(GONE.to_owned())
    .execute()?;
    if super::access::talk(room)?.kind != "dm" {
        pass_on(room, chosen.as_deref())?;
    }
    if is_deserted(room)? {
        work::CLEAR_OUT.key(room).enqueue(room)?;
    }
    log::announce(room)
}

pub fn forget(person: &str, chosen: Option<&str>) -> Result<()> {
    let mut after = String::new();
    loop {
        let some: Vec<(String,)> = acloud::db::statement(
            r#"SELECT "room" FROM "membership" WHERE "person" = $1 AND "state" <> $2 AND "room" > $3
                ORDER BY "room" LIMIT $4"#,
        )
        .bind(person.to_owned())
        .bind(GONE.to_owned())
        .bind(after)
        .bind(ROOMS_AT_ONCE)
        .rows()?;
        let Some((last,)) = some.last() else {
            break;
        };
        after = last.clone();
        for (room,) in &some {
            work::PART.key([room, person].join(" ")).enqueue(&Parted {
                room: room.clone(),
                person: person.to_owned(),
                chosen: chosen.map(str::to_owned),
            })?;
        }
        acloud::db::save()?;
    }
    for forgotten in [
        r#"DELETE FROM "mention" WHERE "person" = $1"#,
        r#"DELETE FROM "typing" WHERE "person" = $1"#,
        r#"DELETE FROM "away" WHERE "person" = $1"#,
        r#"DELETE FROM "owed" WHERE "person" = $1"#,
        r#"UPDATE "searched" SET "stirred" = '' WHERE "stirred" = $1"#,
    ] {
        acloud::db::statement(forgotten)
            .bind(person.to_owned())
            .execute()?;
    }
    Ok(())
}

fn is_deserted(room: &str) -> Result<bool> {
    let left: Option<(bool,)> = acloud::db::statement(
        r#"SELECT EXISTS (SELECT 1 FROM "membership" WHERE "room" = $1 AND "state" <> $2)
            OR EXISTS (SELECT 1 FROM "wish" WHERE "room" = $1)
            OR EXISTS (SELECT 1 FROM "meeting" WHERE "room" = $1)
            OR EXISTS (SELECT 1 FROM "channel" WHERE "room" = $1 AND ("listed" OR "team" IS NOT NULL))
            OR NOT EXISTS (SELECT 1 FROM "membership" WHERE "room" = $1)"#,
    )
    .bind(room.to_owned())
    .bind(GONE.to_owned())
    .one()?;
    Ok(left.is_some_and(|(is_needed,)| !is_needed))
}

pub fn clear_out(room: &str) -> Result<()> {
    let known = Conversation::query()
        .filter(Conversation::ROOM.eq(room))
        .count()?;
    if known == 0 {
        return Ok(());
    }
    tally::hold(room)?;
    if !is_deserted(room)? {
        return Ok(());
    }
    let dropped: Vec<(String, Option<String>)> = acloud::db::statement(
        r#"DELETE FROM "said" WHERE "id" IN (SELECT "id" FROM "said" WHERE "room" = $1
            ORDER BY "position" LIMIT $2) RETURNING "event", "blob""#,
    )
    .bind(room.to_owned())
    .bind(AT_ONCE)
    .rows()?;
    for (event, blob) in dropped {
        let_go(blob.as_deref())?;
        crate::programs::untie(&event)?;
    }
    if Said::query().filter(Said::ROOM.eq(room)).count()? > 0 {
        return work::CLEAR_OUT.key(room).enqueue(&room.to_owned());
    }
    let parted: Vec<(Option<String>,)> =
        acloud::db::statement(r#"DELETE FROM "parting" WHERE "room" = $1 RETURNING "blob""#)
            .bind(room.to_owned())
            .rows()?;
    for (blob,) in parted {
        let_go(blob.as_deref())?;
    }
    for forgotten in [
        r#"DELETE FROM "vote" WHERE "poll" IN (SELECT "id" FROM "poll" WHERE "room" = $1)"#,
        r#"DELETE FROM "poll" WHERE "room" = $1"#,
        r#"DELETE FROM "origin" WHERE "room" = $1"#,
        r#"DELETE FROM "urgency" WHERE "room" = $1"#,
        r#"DELETE FROM "mention" WHERE "room" = $1"#,
        r#"DELETE FROM "folder" WHERE "room" = $1"#,
        r#"DELETE FROM "pin" WHERE "room" = $1"#,
        r#"DELETE FROM "bookmark" WHERE "room" = $1"#,
        r#"DELETE FROM "channel" WHERE "room" = $1"#,
        r#"DELETE FROM "circle" WHERE "room" = $1"#,
        r#"DELETE FROM "searched" WHERE "room" = $1"#,
        r#"DELETE FROM "away" WHERE "room" = $1"#,
        r#"DELETE FROM "owed" WHERE "room" = $1"#,
        r#"DELETE FROM "membership" WHERE "room" = $1"#,
        r#"DELETE FROM "conversation" WHERE "room" = $1"#,
    ] {
        acloud::db::statement(forgotten)
            .bind(room.to_owned())
            .execute()?;
    }
    Ok(())
}
