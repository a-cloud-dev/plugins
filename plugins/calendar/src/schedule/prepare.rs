use acloud::prelude::*;

use super::address::{People, attendees, key_of, organizer};
use super::compare::{Guest, content_differs, differs_beyond_guests, guests, mark_guests};
use super::hours::decline_outside;
use super::read::{events, head, head_text, tree};
use crate::ical::tree::Node;
use crate::ical::{Moved, Said, said};
use crate::invitations;

const MOST_LETTERS: usize = 100;

pub enum What {
    Request {
        data: String,
        is_new: bool,
        is_quiet: bool,
    },
    Cancel {
        data: String,
    },
    Reply {
        from: String,
        said: Vec<Said>,
    },
}

pub struct Letter {
    pub to: String,
    pub uid: String,
    pub title: String,
    pub what: What,
}

#[derive(Default)]
pub struct Prepared {
    pub text: Option<String>,
    pub letters: Vec<Letter>,
}

struct Case<'a> {
    owner: &'a str,
    old: Option<(&'a Node, &'a str)>,
    people: &'a People,
    mover: Option<&'a str>,
}

impl Case<'_> {
    fn guests(&self, root: &Node) -> Vec<Guest> {
        let mut found = guests(root, self.owner, self.people);
        for guest in &mut found {
            let party = self.people.find(&guest.key);
            guest.is_mover = party.is_some_and(|party| Some(party.id.as_str()) == self.mover);
        }
        found
    }

    fn earlier(&self) -> Vec<Guest> {
        self.old
            .map(|(root, _)| self.guests(root))
            .unwrap_or_default()
    }

    fn cancel(&self, guest: &Guest) -> Option<Letter> {
        let (root, data) = self.old?;
        let to = self.people.find(&guest.key).filter(|_| !guest.is_skipped)?;
        Some(Letter {
            to: to.id.clone(),
            uid: head_text(root, "UID"),
            title: head_text(root, "SUMMARY"),
            what: What::Cancel {
                data: data.to_owned(),
            },
        })
    }

    fn removed(&self) -> Prepared {
        let letters = self.earlier();
        let letters = letters.iter().filter_map(|guest| self.cancel(guest));
        Prepared {
            letters: letters.take(MOST_LETTERS).collect(),
            ..Prepared::default()
        }
    }

    fn written(&self, mut root: Node) -> Result<Prepared> {
        let current = self.guests(&root);
        let earlier = self.earlier();
        let moved = self.old.map(|(old, _)| Moved::between(old, &root));
        let is_moved = moved.as_ref().is_some_and(Moved::is_any);
        let is_outside = |guest: &Guest| self.people.find(&guest.key).is_none();
        let can_mail = current.iter().any(is_outside) && invitations::sender().is_some();
        mark_guests(&mut root, moved.as_ref(), &current, (self.people, can_mail));
        let knew = |guest: &Guest| earlier.iter().any(|one| one.key == guest.key);
        let is_asked =
            |guest: &&Guest| !guest.is_mover && !guest.is_skipped && (is_moved || !knew(guest));
        let asked: Vec<&str> = current
            .iter()
            .filter(is_asked)
            .map(|guest| guest.key.as_str())
            .collect();
        let declined = decline_outside(&mut root, &asked, self.people)?;
        let text = root.render();
        let is_changed = self.old.is_none_or(|(old, _)| content_differs(old, &root));
        let is_news = self
            .old
            .is_none_or(|(old, _)| differs_beyond_guests(old, &root));
        let asked = current.iter().filter_map(|guest| {
            let to = self.people.find(&guest.key).filter(|_| !guest.is_skipped)?;
            (is_changed || !knew(guest)).then(|| Letter {
                to: to.id.clone(),
                uid: head_text(&root, "UID"),
                title: head_text(&root, "SUMMARY"),
                what: What::Request {
                    data: text.clone(),
                    is_new: !knew(guest),
                    is_quiet: if knew(guest) {
                        !is_news
                    } else {
                        declined.contains(&guest.key)
                    },
                },
            })
        });
        let gone = earlier
            .iter()
            .filter(|guest| !current.iter().any(|one| one.key == guest.key))
            .filter_map(|guest| self.cancel(guest));
        Ok(Prepared {
            letters: asked.chain(gone).take(MOST_LETTERS).collect(),
            text: Some(text),
        })
    }

    fn answered(&self, boss: &str, new: Option<&Node>) -> Vec<Letter> {
        let old = self.old.map(|(root, _)| root);
        let boss = key_of(boss).and_then(|key| self.people.find(&key));
        let (Some(boss), Some(root)) = (boss, old.or(new)) else {
            return Vec::new();
        };
        let is_me = |address: &str| self.people.is(self.owner, address);
        let said = said::changes(old, new, is_me);
        if said.is_empty() {
            return Vec::new();
        }
        vec![Letter {
            to: boss.id.clone(),
            uid: head_text(root, "UID"),
            title: head_text(root, "SUMMARY"),
            what: What::Reply {
                from: self.owner.to_owned(),
                said,
            },
        }]
    }
}

pub fn prepare(owner: &str, old: Option<&str>, new: Option<&str>) -> Result<Prepared> {
    prepare_by(owner, None, old, new)
}

pub fn prepare_by(
    owner: &str,
    mover: Option<&str>,
    old: Option<&str>,
    new: Option<&str>,
) -> Result<Prepared> {
    let (old_root, new_root) = (tree(old), tree(new));
    let untouched = Prepared {
        text: new.map(str::to_owned),
        ..Prepared::default()
    };
    let reference = new_root.as_ref().or(old_root.as_ref());
    let Some((reference, boss)) = reference.and_then(|root| {
        let boss = organizer(head(root)?)?;
        Some((root, boss.value.clone()))
    }) else {
        return Ok(untouched);
    };
    let people = People::named_in(&[old_root.as_ref(), new_root.as_ref()])?;
    let is_guest = events(reference)
        .flat_map(attendees)
        .any(|prop| people.is(owner, &prop.value));
    let case = Case {
        owner,
        old: old_root.as_ref().zip(old),
        people: &people,
        mover,
    };
    if people.is(owner, &boss) {
        return match new_root {
            Some(root) => case.written(root),
            None => Ok(case.removed()),
        };
    }
    if !is_guest {
        return Ok(untouched);
    }
    Ok(Prepared {
        text: untouched.text,
        letters: case.answered(&boss, new_root.as_ref()),
    })
}
