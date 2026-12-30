use std::collections::BTreeSet;

use acloud::prelude::*;

use super::access::{self, OWNS};
use super::log::{self, Fresh};
use super::members;
use super::tables::{Conversation, Membership, NewMembership};
use super::types::{MembershipChange, NewRoom, Notify};
use super::{names, owing, settling, tally};
use crate::context::Caller;

const MOST_PEOPLE: usize = 500;
const LONGEST_NAME: usize = 200;

struct Wanted<'a> {
    me: &'a Caller,
    people: Vec<(String, String)>,
    pair: Option<String>,
    room: &'a NewRoom,
}

fn invited(me: &str, people: &[String]) -> Result<Vec<(String, String)>> {
    let ids: BTreeSet<&str> = people
        .iter()
        .map(String::as_str)
        .filter(|person| *person != me)
        .collect();
    if ids.len() > MOST_PEOPLE {
        return Err(Error::invalid("problem.tooMany"));
    }
    let ids: Vec<String> = ids.into_iter().map(str::to_owned).collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    names::of(&ids)
}

fn of_pair(pair: &str) -> Result<Option<Conversation>> {
    Conversation::query()
        .filter(Conversation::PAIR.eq(Some(pair.to_owned())))
        .first()
}

fn back_in(caller: &Caller, room: &str, other: &str, asks: bool) -> Result<()> {
    let is_out = |person: &str| -> Result<bool> {
        let found = access::membership(room, person)?;
        Ok(found.is_none_or(|one| !matches!(one.state.as_str(), "join" | "invite")))
    };
    if is_out(&caller.id)? {
        members::return_to(caller, room)?;
    }
    if is_out(other)? {
        let change = if asks {
            MembershipChange::Invite
        } else {
            MembershipChange::Add
        };
        members::change_membership(caller, room, other, change)?;
    }
    Ok(())
}

pub fn create(caller: &Caller, wanted: &NewRoom) -> Result<String> {
    access::key(&wanted.key)?;
    let me = caller;
    let name = wanted.name.trim();
    if name.chars().count() > LONGEST_NAME {
        return Err(Error::invalid("problem.tooLong"));
    }
    let people = invited(&me.id, &wanted.people)?;
    let is_alone = wanted.people.contains(&me.id);
    if wanted.direct && people.len() != 1 && !(people.is_empty() && is_alone) {
        return Err(Error::invalid("problem.nobody"));
    }
    if wanted.sealed && !(wanted.direct && people.len() == 1) {
        return Err(Error::invalid("problem.sealedPair"));
    }
    let pair = wanted.direct.then(|| {
        let mut two = [&me.id, people.first().map_or(&me.id, |(other, _)| other)];
        two.sort_unstable();
        let pair = two.map(String::as_str).join(" ");
        if wanted.sealed {
            [pair.as_str(), "sealed"].join(" ")
        } else {
            pair
        }
    });
    let wanted = Wanted {
        me,
        people,
        pair,
        room: wanted,
    };
    if let Some(room) = known(&wanted)? {
        return Ok(room);
    }
    let room = log::new_id();
    if begun(&wanted, &room)? {
        return made(&wanted, room);
    }
    known(&wanted)?.ok_or_else(|| Error::conflict("problem.state"))
}

fn known(wanted: &Wanted<'_>) -> Result<Option<String>> {
    if let Some(found) = wanted.pair.as_deref().map(of_pair).transpose()?.flatten() {
        let me = wanted.me;
        let other = wanted.people.first().map_or(&me.id, |(other, _)| other);
        back_in(me, &found.room, other, wanted.room.asks)?;
        return Ok(Some(found.room));
    }
    let found = Conversation::query()
        .filter(Conversation::PERSON.eq(wanted.me.id.as_str()))
        .filter(Conversation::KEY.eq(wanted.room.key.as_str()))
        .first()?;
    Ok(found.map(|one| one.room))
}

fn begun(wanted: &Wanted<'_>, room: &str) -> Result<bool> {
    let now = Timestamp::now();
    let count = i64::try_from(beginning(wanted, room).len()).map_err(Error::internal)?;
    let made = acloud::db::statement(
        r#"INSERT INTO "conversation" ("room", "kind", "name", "topic", "encrypted", "past", "led", "shut",
                "last", "heard", "pair", "person", "key", "made_at")
            VALUES ($1, $2, $3, '', $10, $4, false, false, $5, $6, $7, $8, $9, $6) ON CONFLICT DO NOTHING"#,
    )
    .bind(room.to_owned())
    .bind(if wanted.room.direct { "dm" } else { "group" }.to_owned())
    .bind(wanted.room.name.trim().to_owned())
    .bind(wanted.room.past)
    .bind(count)
    .bind(now)
    .bind(wanted.pair.clone())
    .bind(wanted.me.id.clone())
    .bind(wanted.room.key.clone())
    .bind(wanted.room.sealed)
    .execute()?;
    Ok(made > 0)
}

fn beginning(wanted: &Wanted<'_>, room: &str) -> Vec<Fresh> {
    let own = |kind| Fresh {
        room: room.to_owned(),
        person: wanted.me.id.clone(),
        kind,
        shown: true,
        ..Fresh::default()
    };
    let mut first = vec![Fresh {
        whom: Some(wanted.me.id.clone()),
        text: "join".to_owned(),
        ..own("member")
    }];
    if !wanted.room.name.trim().is_empty() {
        first.push(Fresh {
            text: wanted.room.name.trim().to_owned(),
            ..own("named")
        });
    }
    for (person, _) in &wanted.people {
        let invited = Fresh {
            whom: Some(person.clone()),
            text: "invite".to_owned(),
            ..own("member")
        };
        let joined = (!wanted.room.asks).then(|| Fresh {
            person: person.clone(),
            text: "join".to_owned(),
            ..invited.clone()
        });
        first.push(invited);
        first.extend(joined);
    }
    first
}

fn made(wanted: &Wanted<'_>, room: String) -> Result<String> {
    let talk = access::talk(&room)?;
    owing::hang(wanted.me, &talk.resource(), &[])?;
    let first = beginning(wanted, &room);
    let placed = log::append(&mut tally::Numbers::first(), &first)?;
    let members: Vec<NewMembership> = first
        .iter()
        .zip(&placed)
        .filter(|(one, _)| wanted.room.asks || one.text != "invite")
        .filter_map(|(one, at)| {
            let person = one.whom.clone()?;
            let is_me = person == wanted.me.id;
            let name = wanted.people.iter().find(|(id, _)| *id == person);
            Some(NewMembership {
                room: room.clone(),
                name: name.map_or_else(|| wanted.me.name.clone(), |(_, name)| name.clone()),
                person,
                state: one.text.clone(),
                power: if is_me { OWNS } else { 0 },
                position: at.position,
                since: if is_me || wanted.room.past {
                    0
                } else {
                    at.position
                },
                read: at.position,
                read_event: None,
                notify: Notify::Everything.as_str().to_owned(),
            })
        })
        .collect();
    Membership::insert_all(members)?;
    if !wanted.room.sealed {
        settling::mark(&room, &wanted.me.id, false)?;
    }
    log::announce(&room)?;
    Ok(room)
}
