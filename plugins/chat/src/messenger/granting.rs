use std::collections::HashSet;

use acloud::ErrorKind;
use acloud::prelude::*;
use acloud::sharing::{self, Grantee, Resource};

const RIGHTS: &[&str] = &["view", "share"];

pub enum Held {
    Here(HashSet<String>),
    Gone,
    Refused,
}

pub struct Given {
    pub away: Vec<String>,
    pub is_whole: bool,
}

pub enum Begun {
    Here(Given),
    Taken,
    Nobody(Vec<String>),
}

fn is_refused(error: &Error) -> bool {
    matches!(error.kind(), ErrorKind::Denied | ErrorKind::NotFound)
}

fn user(person: &str) -> Grantee {
    Grantee::User(person.to_owned())
}

pub fn may_give(thing: &Resource) -> Result<bool> {
    match thing.can("share") {
        Err(why) if is_refused(&why) => Ok(false),
        answer => answer,
    }
}

pub fn trim(thing: &Resource, wanted: &HashSet<&str>, me: &str) -> Result<Held> {
    let shares = match thing.shares() {
        Err(why) if is_refused(&why) => return Ok(Held::Refused),
        shares => shares?,
    };
    let (mut held, mut leaving) = (HashSet::new(), Vec::new());
    for share in shares {
        match share.grantee {
            Grantee::User(person) if wanted.contains(person.as_str()) => {
                held.insert(person);
            }
            Grantee::User(person) => leaving.push((person == me, share.id)),
            _ => leaving.push((false, share.id)),
        }
    }
    leaving.sort_unstable();
    for (_, share) in leaving {
        match sharing::revoke(share) {
            Err(why) if why.kind() == ErrorKind::Conflict => {
                return Ok(if end(thing)? {
                    Held::Gone
                } else {
                    Held::Refused
                });
            }
            Err(why) if is_refused(&why) => return Ok(Held::Refused),
            done => done?,
        }
    }
    Ok(Held::Here(held))
}

pub fn extend<'a>(thing: &Resource, people: impl Iterator<Item = &'a String>) -> Result<Given> {
    let mut given = Given {
        away: Vec::new(),
        is_whole: true,
    };
    for person in people {
        match thing.share(&user(person), RIGHTS) {
            Err(why) if why.kind() == ErrorKind::Invalid => given.away.push(person.clone()),
            Err(why) if why.kind() == ErrorKind::Limit || is_refused(&why) => {
                given.is_whole = false;
                break;
            }
            done => done.map(drop)?,
        }
    }
    Ok(given)
}

pub fn begin(thing: &Resource, people: &[&String], me: &str) -> Result<Begun> {
    let with = |people: &[&String]| {
        let members: Vec<(Grantee, &[&str])> =
            people.iter().map(|person| (user(person), RIGHTS)).collect();
        thing.register_shared(&members)
    };
    match with(people) {
        Err(why) if why.kind() == ErrorKind::Invalid => {}
        Err(why) if why.kind() == ErrorKind::Conflict => return Ok(Begun::Taken),
        done => {
            done?;
            return Ok(Begun::Here(Given {
                away: Vec::new(),
                is_whole: true,
            }));
        }
    }
    let mut people = people.to_vec();
    people.sort_by_key(|person| *person != me);
    let mut away = Vec::new();
    for (at, person) in people.iter().enumerate() {
        match with(&[person]) {
            Err(why) if why.kind() == ErrorKind::Invalid => away.push((*person).clone()),
            Err(why) if why.kind() == ErrorKind::Conflict => return Ok(Begun::Taken),
            done => {
                done?;
                let rest = extend(thing, people[at + 1..].iter().copied())?;
                away.extend(rest.away);
                return Ok(Begun::Here(Given { away, ..rest }));
            }
        }
    }
    Ok(Begun::Nobody(away))
}

pub fn end(thing: &Resource) -> Result<bool> {
    match thing.unregister() {
        Err(why) if is_refused(&why) => Ok(false),
        done => done.map(|()| true),
    }
}

pub fn open_to_all(thing: &Resource) -> Result<()> {
    match thing.register_shared(&[(Grantee::Everyone, RIGHTS)]) {
        Err(why) if why.kind() == ErrorKind::Conflict => Ok(()),
        done => done,
    }
}

pub fn lend(thing: &Resource, people: &[String]) -> Result<()> {
    match thing.register() {
        Err(why) if why.kind() == ErrorKind::Conflict => {}
        done => done?,
    }
    for person in people {
        match thing.share(&user(person), &["view"]) {
            Err(why) if why.kind() == ErrorKind::Invalid || is_refused(&why) => {}
            done => done.map(drop)?,
        }
    }
    Ok(())
}
