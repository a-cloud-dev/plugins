use acloud::prelude::*;

use super::access::{self, Access, MANAGES, OWNS, membership};
use super::log::{self, Fresh, Placed};
use super::tables::{Conversation, Membership, NewMembership};
use super::types::{MembershipChange, Notify, Role};
use super::{names, settling, tally};
use crate::context::Caller;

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
    bring_in(caller, room, &access.me)?;
    log::announce(room)
}

pub fn return_to(caller: &Caller, room: &str) -> Result<()> {
    bring_in(caller, room, &caller.id)?;
    log::announce(room)
}

pub fn step_out(caller: &Caller, room: &str) -> Result<()> {
    let access = access::known(caller, room)?;
    gone(access.own, &access.me)?;
    settling::mark(room, &caller.id, true)
}

pub fn leave(caller: &Caller, room: &str) -> Result<()> {
    step_out(caller, room)?;
    log::announce_all(&[room.to_owned()], Some(&caller.id))
}

pub fn gone(member: Membership, by: &str) -> Result<()> {
    let (room, person) = (member.room.clone(), member.person.clone());
    let placed = stated(&room, by, &person, "leave")?;
    moved(member, "leave", placed.position)?;
    acloud::db::statement(r#"DELETE FROM "typing" WHERE "room" = $1 AND "person" = $2"#)
        .bind(room.clone())
        .bind(person)
        .execute()
        .map(drop)
}

fn bring_in(caller: &Caller, room: &str, person: &str) -> Result<()> {
    let member = membership(room, person)?.ok_or_else(Error::not_found)?;
    if member.state == "join" {
        return Ok(());
    }
    let placed = stated(room, person, person, "join")?;
    moved(member, "join", placed.position)?;
    settling::mark(room, &caller.id, false)
}

fn invite(access: &Access, (person, name): (&str, String), with_past: bool) -> Result<()> {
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
    Ok(())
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
    settling::mark(room, &caller.id, false)?;
    log::announce(room)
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
    if change == MembershipChange::Remove {
        take_out(caller, room, person)?;
        return log::announce_all(&[room.to_owned()], Some(person));
    }
    bring(caller, room, &[person.to_owned()], change)?;
    log::announce(room)
}

pub fn bring(
    caller: &Caller,
    room: &str,
    people: &[String],
    change: MembershipChange,
) -> Result<()> {
    let access = access::joined(caller, room)?;
    let mut people = people.to_vec();
    people.sort();
    people.dedup();
    for (person, name) in names::of(&people)? {
        let with_past = change == MembershipChange::AddWithPast;
        invite(&access, (&person, name), with_past)?;
        if change != MembershipChange::Invite {
            bring_in(caller, room, &person)?;
        }
    }
    Ok(())
}

pub fn take_out(caller: &Caller, room: &str, person: &str) -> Result<()> {
    let access = access::joined(caller, room)?;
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
    settling::mark(room, &caller.id, true)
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
    log::announce(room)
}
