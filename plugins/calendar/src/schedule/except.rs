use acloud::Id;
use acloud::prelude::*;

use super::address::{People, attendees, key_of, organizer};
use super::original::is_guest;
use super::read::{events, head, head_text, tree};
use crate::ical::may_see;
use crate::ical::tree::Node;
use crate::store::{self, Outcome};

pub struct Except {
    uid: String,
    start: i64,
    organizer: Option<String>,
    seen: Vec<String>,
}

fn account(address: &str, people: &People) -> Option<String> {
    let key = key_of(address)?;
    Some(people.find(&key).map_or(key, |party| party.id.clone()))
}

fn organizer_of(root: &Node, people: &People) -> Option<String> {
    account(&organizer(head(root)?)?.value, people)
}

fn everyone_in(root: &Node, people: &People) -> Vec<String> {
    let guests = events(root).flat_map(attendees);
    let all = guests.chain(head(root).and_then(organizer));
    all.filter_map(|prop| account(&prop.value, people))
        .collect()
}

fn seen_in_original(boss: &str, uid: &str, asked: Id, person: &str) -> Outcome<Vec<String>> {
    let Some(held) = store::held(boss, uid)? else {
        return Ok(Vec::new());
    };
    let Some(root) = tree(Some(&held.object.data)) else {
        return Ok(Vec::new());
    };
    let people = People::named_in(&[Some(&root)])?;
    if organizer_of(&root, &people).as_deref() != Some(boss) {
        return Ok(Vec::new());
    }
    let is_original = held.object.head.id == asked;
    if is_original || is_guest(&root, person, &people) && head(&root).is_some_and(may_see) {
        return Ok(everyone_in(&root, &people));
    }
    Ok(if is_guest(&root, person, &people) {
        vec![boss.to_owned()]
    } else {
        Vec::new()
    })
}

impl Except {
    pub fn of(asked: Id, data: &str, start: i64) -> Outcome<Option<Self>> {
        let Some(root) = tree(Some(data)) else {
            return Ok(None);
        };
        let person = me()?.id;
        let people = People::named_in(&[Some(&root)])?;
        let uid = head_text(&root, "UID");
        let organizer = organizer_of(&root, &people);
        let mut seen = match &organizer {
            Some(boss) => seen_in_original(boss, &uid, asked, &person)?,
            None => Vec::new(),
        };
        seen.push(person);
        Ok(Some(Self {
            uid,
            start,
            organizer,
            seen,
        }))
    }

    pub fn is_for(&self, person: &str) -> bool {
        self.seen.iter().any(|one| one == person)
    }

    pub fn is_this(&self, root: &Node, people: &People, start: i64) -> bool {
        self.start == start
            && head_text(root, "UID") == self.uid
            && organizer_of(root, people) == self.organizer
    }
}
