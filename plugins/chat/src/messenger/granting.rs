use std::collections::HashSet;

use acloud::ErrorKind;
use acloud::prelude::*;
use acloud::sharing::{self, Grantee, Resource};

const RIGHTS: &[&str] = &["view", "share"];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Given {
    Whole,
    Fresh,
    Partly,
    Refused,
    Closed,
}

fn is_refused(error: &Error) -> bool {
    matches!(error.kind(), ErrorKind::Denied | ErrorKind::NotFound)
}

fn begin(thing: &Resource, people: &[String], me: &str) -> Result<Given> {
    let with = |people: &[&String]| {
        let members: Vec<(Grantee, &[&str])> = people
            .iter()
            .map(|person| (Grantee::User((*person).clone()), RIGHTS))
            .collect();
        thing.register_shared(&members)
    };
    let mut all: Vec<&String> = people.iter().collect();
    match with(&all) {
        Err(why) if why.kind() == ErrorKind::Invalid => {}
        done => return done.map(|()| Given::Fresh),
    }
    all.sort_by_key(|person| *person != me);
    for person in all {
        match with(&[person]) {
            Err(why) if why.kind() == ErrorKind::Invalid => {}
            done => {
                done?;
                keep(thing, people, me)?;
                return Ok(Given::Partly);
            }
        }
    }
    Ok(Given::Closed)
}

fn keep(thing: &Resource, people: &[String], me: &str) -> Result<Given> {
    let held = match thing.shares() {
        Err(why) if is_refused(&why) => return Ok(Given::Refused),
        held => held?,
    };
    let wanted: HashSet<&String> = people.iter().collect();
    let mut known = HashSet::new();
    let mut leaving = Vec::new();
    for share in held {
        match share.grantee {
            Grantee::User(person) if wanted.contains(&person) => {
                known.insert(person);
            }
            Grantee::User(person) => leaving.push((person == me, share.id)),
            _ => leaving.push((false, share.id)),
        }
    }
    let mut given = Given::Whole;
    for person in people.iter().filter(|person| !known.contains(*person)) {
        match thing.share(&Grantee::User(person.clone()), RIGHTS) {
            Err(why) if why.kind() == ErrorKind::Invalid => given = Given::Partly,
            done => done.map(drop)?,
        }
    }
    leaving.sort_unstable();
    for (_, share) in leaving {
        match sharing::revoke(share) {
            Err(why) if why.kind() == ErrorKind::Conflict => {
                thing.unregister()?;
                return Ok(Given::Closed);
            }
            done => done?,
        }
    }
    Ok(given)
}

pub fn end(thing: &Resource) -> Result<()> {
    match thing.unregister() {
        Err(why) if is_refused(&why) => Ok(()),
        done => done,
    }
}

pub fn give(thing: &Resource, is_open: bool, people: &[String], me: &str) -> Result<Given> {
    if people.is_empty() {
        if is_open {
            end(thing)?;
        }
        return Ok(Given::Closed);
    }
    if is_open {
        return keep(thing, people, me);
    }
    match begin(thing, people, me) {
        Err(why) if why.kind() == ErrorKind::Conflict => keep(thing, people, me),
        given => given,
    }
}
