use std::time::Duration;

use acloud::prelude::*;

use super::access::{self, Access, MANAGES, OWNS, membership};
use super::log::{self, Fresh, Placed};
use super::tables::{Conversation, Membership, NewMembership};
use super::types::{Mark, MembershipChange, Notify, Role, Settings};
use super::{circles, names, tally};
use crate::context::Caller;
use crate::live;

const TYPING: Duration = Duration::from_secs(30);
const MOST_MARKS: usize = 100;
const LONGEST_NAME: usize = 200;
const LONGEST_TOPIC: usize = 2000;

fn stated(room: &str, by: &str, whom: &str, state: &str) -> Result<Placed> {
    let happened = Fresh {
        room: room.to_owned(),
        person: by.to_owned(),
        kind: "member",
        whom: Some(whom.to_owned()),
        text: state.to_owned(),
        shown: true,
        ..Fresh::default()
    };
    let mut numbers = tally::reserve(room, 1)?;
    let mut placed = log::append(&mut numbers, &[happened])?;
    placed.pop().ok_or_else(Error::not_found)
}

fn moved(member: Membership, state: &str, position: i64) -> Result<()> {
    Membership {
        state: state.to_owned(),
        position,
        ..member
    }
    .update()
    .map(drop)
}

pub fn join(caller: &Caller, room: &str) -> Result<()> {
    let access = access::known(caller, room)?;
    bring_in(caller, room, &access.me)
}

pub fn return_to(caller: &Caller, room: &str) -> Result<()> {
    bring_in(caller, room, &caller.id)
}

pub fn leave(caller: &Caller, room: &str) -> Result<()> {
    let access = access::known(caller, room)?;
    gone(access.own, &access.me)?;
    circles::settle(caller, room)
}

fn gone(member: Membership, by: &str) -> Result<()> {
    let (room, person) = (member.room.clone(), member.person.clone());
    let placed = stated(&room, by, &person, "leave")?;
    moved(member, "leave", placed.position)?;
    acloud::db::statement(r#"DELETE FROM "typing" WHERE "room" = $1 AND "person" = $2"#)
        .bind(room.clone())
        .bind(person.clone())
        .execute()?;
    live::inbox_changed(&person)?;
    log::announce(&room)
}

fn bring_in(caller: &Caller, room: &str, person: &str) -> Result<()> {
    let member = membership(room, person)?.ok_or_else(Error::not_found)?;
    if member.state == "join" {
        return Ok(());
    }
    let placed = stated(room, person, person, "join")?;
    moved(member, "join", placed.position)?;
    circles::settle(caller, room)?;
    log::announce(room)
}

fn invite(access: &Access, person: &str, with_past: bool) -> Result<()> {
    if access.talk.kind == "dm"
        && access
            .talk
            .pair
            .as_ref()
            .is_none_or(|two| !paired(two, person))
    {
        return Err(Error::denied());
    }
    let known = membership(&access.talk.room, person)?;
    if known
        .as_ref()
        .is_some_and(|one| matches!(one.state.as_str(), "join" | "invite"))
    {
        return Ok(());
    }
    let name = names::of(&[person.to_owned()])?
        .pop()
        .map(|(_, name)| name)
        .ok_or_else(Error::not_found)?;
    let coming = Coming {
        person,
        name,
        by: &access.me,
        state: "invite",
        from: with_past.then_some(access.own.since),
    };
    seat(&access.talk, known, coming)
}

struct Coming<'a> {
    person: &'a str,
    name: String,
    by: &'a str,
    state: &'static str,
    from: Option<i64>,
}

fn seat(talk: &Conversation, known: Option<Membership>, coming: Coming<'_>) -> Result<()> {
    let placed = stated(&talk.room, coming.by, coming.person, coming.state)?;
    let since = if talk.past {
        0
    } else {
        coming.from.unwrap_or(placed.position)
    };
    match known {
        Some(member) => moved(
            Membership {
                name: coming.name,
                since: if talk.kind == "dm" {
                    member.since
                } else {
                    since
                },
                read: placed.position,
                power: 0,
                ..member
            },
            coming.state,
            placed.position,
        )?,
        None => {
            Membership::insert(NewMembership {
                room: talk.room.clone(),
                person: coming.person.to_owned(),
                name: coming.name,
                state: coming.state.to_owned(),
                power: 0,
                position: placed.position,
                since,
                read: placed.position,
                read_event: None,
                notify: Notify::Everything.as_str().to_owned(),
            })?;
        }
    }
    log::announce(&talk.room)
}

fn was_shown_out(member: &Membership) -> Result<bool> {
    let by: Option<(String,)> = acloud::db::statement(
        r#"SELECT "person" FROM "said" WHERE "room" = $1 AND "position" = $2"#,
    )
    .bind(member.room.clone())
    .bind(member.position)
    .one()?;
    Ok(by.is_some_and(|(by,)| by != member.person))
}

pub fn is_known(caller: &Caller, room: &str) -> Result<bool> {
    let own = access::membership(room, &caller.id)?;
    Ok(own.is_some_and(|own| matches!(own.state.as_str(), "join" | "invite")))
}

pub fn walk_in(caller: &Caller, room: &str) -> Result<()> {
    let known = access::membership(room, &caller.id)?;
    if let Some(member) = &known
        && was_shown_out(member)?
    {
        return Err(Error::denied());
    }
    let coming = Coming {
        person: &caller.id,
        name: caller.name.clone(),
        by: &caller.id,
        state: "join",
        from: None,
    };
    seat(&access::talk(room)?, known, coming)?;
    circles::settle(caller, room)
}

fn paired(two: &str, person: &str) -> bool {
    two.split(' ').any(|one| one == person)
}

pub fn change_membership(
    caller: &Caller,
    room: &str,
    person: &str,
    change: MembershipChange,
) -> Result<()> {
    let access = access::joined(caller, room)?;
    if change != MembershipChange::Remove {
        invite(&access, person, change == MembershipChange::AddWithPast)?;
        return if change == MembershipChange::Invite {
            Ok(())
        } else {
            bring_in(caller, room, person)
        };
    }
    if access.own.power < MANAGES {
        return Err(Error::denied());
    }
    let member = membership(room, person)?
        .filter(|one| matches!(one.state.as_str(), "join" | "invite"))
        .ok_or_else(Error::not_found)?;
    if person != access.me && member.power >= access.own.power {
        return Err(Error::denied());
    }
    gone(member, &access.me)?;
    circles::shown_out(caller, room)
}

pub fn set_role(caller: &Caller, room: &str, person: &str, role: Role) -> Result<()> {
    let access = access::joined(caller, room)?;
    if access.own.power < OWNS {
        return Err(Error::denied());
    }
    let member = membership(room, person)?
        .filter(|one| matches!(one.state.as_str(), "join" | "invite"))
        .ok_or_else(Error::not_found)?;
    let mut numbers = tally::reserve(room, 1)?;
    let owners = Membership::query()
        .filter(Membership::ROOM.eq(room))
        .filter(Membership::STATE.eq("join"))
        .filter(Membership::POWER.eq(OWNS))
        .count()?;
    if member.power >= OWNS && role != Role::Admin && owners < 2 {
        return Err(Error::conflict("problem.lastOwner"));
    }
    Membership {
        power: role.power(),
        ..member
    }
    .update()?;
    let given = Fresh {
        room: room.to_owned(),
        person: access.me,
        kind: "role",
        whom: Some(person.to_owned()),
        text: role.power().to_string(),
        ..Fresh::default()
    };
    log::append(&mut numbers, &[given])?;
    circles::settle(caller, room)?;
    log::announce(room)
}

pub fn set_notify(caller: &Caller, room: &str, notify: Notify) -> Result<()> {
    let access = access::joined(caller, room)?;
    Membership {
        notify: notify.as_str().to_owned(),
        ..access.own
    }
    .update()
    .map(drop)
}

pub fn set_room(caller: &Caller, room: &str, wanted: &Settings) -> Result<()> {
    let access = access::changing(caller, room)?;
    if access.own.power < MANAGES {
        return Err(Error::denied());
    }
    let name = wanted.name.as_deref().map(str::trim);
    let topic = wanted.topic.as_deref().map(str::trim);
    if name.is_some_and(|name| name.chars().count() > LONGEST_NAME)
        || topic.is_some_and(|topic| topic.chars().count() > LONGEST_TOPIC)
    {
        return Err(Error::invalid("problem.tooLong"));
    }
    let happened = |kind, text: &str| Fresh {
        room: room.to_owned(),
        person: access.me.clone(),
        kind,
        text: text.to_owned(),
        shown: true,
        ..Fresh::default()
    };
    let named = name.filter(|name| *name != access.talk.name);
    let about = topic.filter(|topic| *topic != access.talk.topic);
    let sealed = wanted.sealed && !access.talk.encrypted;
    let led = wanted.led.filter(|led| *led != access.talk.led);
    if led.is_some() && access.talk.kind == "dm" {
        return Err(Error::invalid("problem.state"));
    }
    let changes: Vec<Fresh> = named
        .map(|name| happened("named", name))
        .into_iter()
        .chain(about.map(|topic| happened("topic", topic)))
        .chain(sealed.then(|| happened("sealed", "")))
        .chain(led.map(|_| Fresh {
            shown: false,
            ..happened("role", "")
        }))
        .collect();
    if changes.is_empty() {
        return Ok(());
    }
    let mut numbers = tally::reserve(room, changes.len())?;
    log::append(&mut numbers, &changes)?;
    acloud::db::statement(
        r#"UPDATE "conversation" SET "name" = coalesce($2, "name"), "topic" = coalesce($3, "topic"),
            "encrypted" = "encrypted" OR $4,
            "led" = coalesce($5, "led")
            WHERE "room" = $1"#,
    )
    .bind(room.to_owned())
    .bind(named.map(str::to_owned))
    .bind(about.map(str::to_owned))
    .bind(sealed)
    .bind(led)
    .execute()?;
    if sealed {
        circles::settle(caller, room)?;
    }
    log::announce(room)
}

pub fn mark_read(caller: &Caller, marks: &[Mark]) -> Result<()> {
    if marks.is_empty() || marks.len() > MOST_MARKS {
        return Err(Error::invalid("problem.tooMany"));
    }
    let me = caller.id.clone();
    let mut marks: Vec<&Mark> = marks.iter().collect();
    marks.sort_by(|one, next| one.room.cmp(&next.room));
    for mark in marks {
        let known: Option<(i64,)> = acloud::db::statement(
            r#"SELECT s."position" FROM "said" s JOIN "membership" m ON m."room" = s."room"
                WHERE s."event" = $1 AND s."room" = $2 AND m."person" = $3 AND m."state" = 'join'"#,
        )
        .bind(mark.event.clone())
        .bind(mark.room.clone())
        .bind(me.clone())
        .one()?;
        let (position,) = known.ok_or_else(Error::not_found)?;
        let moved = acloud::db::statement(
            r#"UPDATE "membership" SET "read" = greatest("read", $3), "read_event" = $4
                WHERE "room" = $1 AND "person" = $2 AND ("read" < $3 OR "read_event" IS NULL)"#,
        )
        .bind(mark.room.clone())
        .bind(me.clone())
        .bind(position)
        .bind(mark.event.clone())
        .execute()?;
        if moved > 0 {
            live::room_changed(&mark.room)?;
        }
    }
    Ok(())
}

pub fn set_typing(caller: &Caller, room: &str, on: bool) -> Result<()> {
    let access = access::joined(caller, room)?;
    if !on {
        return acloud::db::statement(
            r#"DELETE FROM "typing" WHERE "room" = $1 AND "person" = $2"#,
        )
        .bind(room.to_owned())
        .bind(access.me)
        .execute()
        .map(drop);
    }
    acloud::db::statement(
        r#"INSERT INTO "typing" ("room", "person", "until") VALUES ($1, $2, $3)
            ON CONFLICT ("room", "person") DO UPDATE SET "until" = excluded."until""#,
    )
    .bind(room.to_owned())
    .bind(access.me)
    .bind(Timestamp::now().plus(TYPING))
    .execute()
    .map(drop)
}

pub fn forget(person: &str) -> Result<()> {
    let inside = Membership::query()
        .filter(Membership::PERSON.eq(person))
        .filter(Membership::STATE.is_in(["join", "invite"]))
        .order_by("room")
        .all()?;
    for member in inside {
        circles::unsettle(&member.room)?;
        gone(member, person)?;
    }
    for forgotten in [
        r#"DELETE FROM "mention" WHERE "person" = $1"#,
        r#"DELETE FROM "typing" WHERE "person" = $1"#,
    ] {
        acloud::db::statement(forgotten)
            .bind(person.to_owned())
            .execute()?;
    }
    Ok(())
}
