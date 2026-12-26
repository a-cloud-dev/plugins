use acloud::directory::Party;
use acloud::prelude::*;

use super::address::{People, attendees, key_of, organizer};
use super::read::{events, head, head_text, tree};
use crate::ical::tree::Node;
use crate::store::{self, Fault, Held, Outcome};

const NOT_INVITED: Fault = Fault::Denied("Only who is invited can do this");

pub struct Original {
    pub boss: Party,
    pub held: Held,
    pub root: Node,
}

pub fn is_guest(root: &Node, person: &str, people: &People) -> bool {
    let mut guests = events(root).flat_map(attendees);
    guests.any(|prop| people.is(person, &prop.value))
}

fn organizer_of(root: &Node, people: &People) -> Outcome<Party> {
    let boss = head(root).and_then(organizer);
    let boss = boss.and_then(|prop| key_of(&prop.value));
    let boss = boss.and_then(|key| people.find(&key).cloned());
    boss.ok_or_else(|| Fault::Invalid("the organizer is not on this a.cloud".to_owned()))
}

pub fn original(copy: &str) -> Outcome<Original> {
    let copy = tree(Some(copy)).ok_or(Fault::NotFound)?;
    let boss = organizer_of(&copy, &People::named_in(&[Some(&copy)])?)?;
    let held = store::held(&boss.id, &head_text(&copy, "UID"))?.ok_or(Fault::NotFound)?;
    let root = tree(Some(&held.object.data)).ok_or(Fault::NotFound)?;
    let people = People::named_in(&[Some(&root)])?;
    if organizer_of(&root, &people)?.id != boss.id || !is_guest(&root, &me()?.id, &people) {
        return Err(NOT_INVITED);
    }
    Ok(Original { boss, held, root })
}
