use std::collections::BTreeSet;

use acloud::directory::{self, PartyKind};
use acloud::files::Entry;
use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::remarks::{self, NewRemark, Remark, Spot};
use crate::{said, work};

const MOST_REMARKS: i64 = 4_000;
const MOST_SIGNS: i64 = 50;
const MOST_SIGN: usize = 64;
const FARTHEST: f64 = 10_000_000.0;
const LONGEST_THING: usize = 64;
const MOST_FOUND: u32 = 20;
const TALK: &str = "talk";

#[data]
pub struct New {
    pub body: Value,
    pub parent: Option<Id>,
    pub spot: Spot,
}

#[data]
pub struct Made {
    pub id: Id,
    pub missed: bool,
}

#[data]
pub struct Hit {
    pub id: String,
    pub name: String,
}

pub fn subject(file: &str) -> Subject {
    Subject::new(TALK, file)
}

fn changed(file: &str) -> Result<()> {
    acloud::live::changed(subject(file))
}

fn placed(spot: Spot) -> Result<Spot> {
    let inside = |value: f64, most: f64| value.is_finite() && value.abs() <= most;
    let is_there = inside(spot.x, FARTHEST) && inside(spot.y, FARTHEST);
    let is_on = inside(spot.across, 1.0) && inside(spot.down, 1.0);
    let is_named = spot
        .thing
        .as_ref()
        .is_none_or(|thing| thing.len() <= LONGEST_THING);
    if is_there && is_on && is_named {
        Ok(spot)
    } else {
        Err(Error::invalid("this place is not on the board"))
    }
}

pub fn add(file: &str, new: New) -> Result<Made> {
    let entry = work::openable(file)?;
    let said = said::read(&new.body)?;
    if let Some(parent) = new.parent {
        let first = remarks::find(parent)?;
        if first.file != entry.id || first.parent.is_some() {
            return Err(Error::not_found());
        }
    }
    if remarks::count(&entry.id)? >= MOST_REMARKS {
        return Err(Error::invalid("there are too many comments on this board"));
    }
    let made = Remark::insert(NewRemark {
        file: entry.id.clone(),
        parent: new.parent,
        author: me()?.id,
        body: Json(new.body),
        spot: Json(placed(new.spot)?),
        created_at: Timestamp::now(),
        edited_at: None,
        done_at: None,
        deleted_at: None,
        deleted_by: None,
    })?;
    let missed = tell(&entry, &made, said.mentioned)?;
    changed(&entry.id)?;
    Ok(Made {
        id: made.id,
        missed,
    })
}

fn tell(entry: &Entry, made: &Remark, mentioned: BTreeSet<String>) -> Result<bool> {
    let me = me()?;
    let thread = made.parent.unwrap_or(made.id);
    let named: Vec<String> = mentioned
        .iter()
        .filter(|id| **id != me.id)
        .cloned()
        .collect();
    let reached = send("mention", (entry, thread), &me, &named)?;
    if made.parent.is_some() {
        let mut others = remarks::people_in(thread)?;
        others.retain(|id| *id != me.id && !mentioned.contains(id));
        send("answer", (entry, thread), &me, &others)?;
    }
    Ok(usize::try_from(reached)? < named.len())
}

fn send(
    kind: &str,
    (entry, thread): (&Entry, Id),
    me: &Actor,
    people: &[String],
) -> Result<u32> {
    if people.is_empty() {
        return Ok(0);
    }
    let path = format!("/edit/{}/talk/{thread}", entry.id);
    Notification::new(kind, entry, path)
        .argument("person", &me.name)
        .argument("board", work::plain_name(&entry.name))
        .send(people)
}

fn held(id: Id) -> Result<(Remark, Entry)> {
    let one = remarks::find(id)?;
    let entry = work::openable(&one.file)?;
    Ok((one, entry))
}

pub fn edit(id: Id, body: Value) -> Result<()> {
    let (one, entry) = held(id)?;
    if one.author != me()?.id {
        return Err(Error::denied());
    }
    let before = said::read(&one.body.0)
        .map(|said| said.mentioned)
        .unwrap_or_default();
    let named = said::read(&body)?.mentioned;
    let more: BTreeSet<String> = named.difference(&before).cloned().collect();
    let one = Remark {
        body: Json(body),
        edited_at: Some(Timestamp::now()),
        ..one
    };
    one.update()?;
    let more: Vec<String> = more.into_iter().collect();
    let thread = one.parent.unwrap_or(one.id);
    send("mention", (&entry, thread), &me()?, &more)?;
    changed(&entry.id)
}

fn may_tidy(one: &Remark, entry: &Entry) -> Result<bool> {
    Ok(entry.writable || one.author == me()?.id)
}

pub fn finish(id: Id, done: bool) -> Result<()> {
    let (one, entry) = held(id)?;
    if one.parent.is_some() || !may_tidy(&one, &entry)? {
        return Err(Error::denied());
    }
    Remark {
        done_at: done.then(Timestamp::now),
        ..one
    }
    .update()?;
    changed(&entry.id)
}

pub fn delete(id: Id) -> Result<()> {
    let (one, entry) = held(id)?;
    if !may_tidy(&one, &entry)? {
        return Err(Error::denied());
    }
    remarks::delete(id, &me()?.id)?;
    changed(&entry.id)
}

pub fn bring_back(id: Id) -> Result<()> {
    let me = me()?.id;
    let one = Remark::find(id)?
        .filter(|one| one.deleted_by.as_ref() == Some(&me))
        .ok_or_else(Error::not_found)?;
    let entry = work::openable(&one.file)?;
    if let Some(parent) = one.parent {
        remarks::find(parent)?;
    }
    remarks::bring_back(&one)?;
    changed(&entry.id)
}

fn is_sign(text: &str) -> bool {
    let is_word = text.is_ascii() || text.chars().filter(|one| one.is_alphabetic()).count() > 1;
    let is_plain = !text.contains(|one: char| one.is_control() || one.is_whitespace());
    !is_word && is_plain && text.len() <= MOST_SIGN
}

pub fn react(id: Id, sign: &str, given: bool) -> Result<()> {
    let (one, entry) = held(id)?;
    if !is_sign(sign) || (given && remarks::signs_on(one.id)? >= MOST_SIGNS) {
        return Err(Error::invalid("this reaction cannot be taken"));
    }
    remarks::react(one.id, &me()?.id, sign, given)?;
    changed(&entry.id)
}

pub fn people(words: &str) -> Result<Vec<Hit>> {
    let found = directory::find(words, MOST_FOUND)?;
    let people = found
        .into_iter()
        .filter(|party| party.kind == PartyKind::User);
    let hits = people.map(|party| Hit {
        id: party.id,
        name: party.name,
    });
    Ok(hits.collect())
}
