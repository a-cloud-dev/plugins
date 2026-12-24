use std::collections::BTreeSet;

use acloud::prelude::*;

use super::access::{self, OWNS};
use super::log::{self, Fresh};
use super::members;
use super::tables::{Conversation, Membership, NewConversation, NewMembership};
use super::types::{MembershipChange, NewRoom, Notify};
use super::{bell, names, tally};

const MOST_PEOPLE: usize = 500;
const LONGEST_NAME: usize = 200;

struct Wanted<'a> {
    me: acloud::Actor,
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
    let known = names::of(ids.iter().copied())?;
    ids.into_iter()
        .map(|id| {
            let name = known.get(id).ok_or_else(Error::not_found)?;
            Ok((id.to_owned(), name.clone()))
        })
        .collect()
}

fn of_pair(pair: &str) -> Result<Option<Conversation>> {
    Conversation::query()
        .filter(Conversation::PAIR.eq(Some(pair.to_owned())))
        .first()
}

fn back_in(room: &str, me: &str, other: &str) -> Result<()> {
    let is_out = |person: &str| -> Result<bool> {
        let found = access::membership(room, person)?;
        Ok(found.is_none_or(|one| !matches!(one.state.as_str(), "join" | "invite")))
    };
    if is_out(me)? {
        members::return_to(room)?;
    }
    if is_out(other)? {
        members::change_membership(room, other, MembershipChange::Invite)?;
    }
    Ok(())
}

pub fn create(wanted: &NewRoom) -> Result<String> {
    access::key(&wanted.key)?;
    let me = me()?;
    let name = wanted.name.trim();
    if name.chars().count() > LONGEST_NAME {
        return Err(Error::invalid("problem.tooLong"));
    }
    let people = invited(&me.id, &wanted.people)?;
    if wanted.direct && people.len() != 1 {
        return Err(Error::invalid("problem.nobody"));
    }
    let pair = people.first().filter(|_| wanted.direct).map(|(other, _)| {
        let mut two = [me.id.as_str(), other.as_str()];
        two.sort_unstable();
        two.join(" ")
    });
    let mut numbers = tally::reserve(people.len() + 2)?;
    if let Some(found) = pair.as_deref().map(of_pair).transpose()?.flatten() {
        if let Some((other, _)) = people.first() {
            back_in(&found.room, &me.id, other)?;
        }
        return Ok(found.room);
    }
    let known = Conversation::query()
        .filter(Conversation::PERSON.eq(me.id.as_str()))
        .filter(Conversation::KEY.eq(wanted.key.as_str()))
        .first()?;
    if let Some(known) = known {
        return Ok(known.room);
    }
    made(
        &mut numbers,
        &Wanted {
            me,
            people,
            pair,
            room: wanted,
        },
    )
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
    first.extend(wanted.people.iter().map(|(person, _)| Fresh {
        whom: Some(person.clone()),
        text: "invite".to_owned(),
        ..own("member")
    }));
    first
}

fn made(numbers: &mut tally::Numbers, wanted: &Wanted<'_>) -> Result<String> {
    let room = log::new_id();
    let talk = Conversation::insert(NewConversation {
        room: room.clone(),
        kind: if wanted.room.direct { "dm" } else { "group" }.to_owned(),
        name: wanted.room.name.trim().to_owned(),
        topic: String::new(),
        encrypted: false,
        past: wanted.room.past,
        last: 0,
        pair: wanted.pair.clone(),
        person: wanted.me.id.clone(),
        key: wanted.room.key.clone(),
        made_at: Timestamp::now(),
    })?;
    bell::hang(&talk)?;
    let first = beginning(wanted, &room);
    let placed = log::append(numbers, &first)?;
    let members: Vec<NewMembership> = first
        .iter()
        .zip(&placed)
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
                changed: at.position,
            })
        })
        .collect();
    Membership::insert_all(members)?;
    log::announce(&room)?;
    Ok(room)
}
