use acloud::prelude::*;

use super::address::{People, attendees, key_of, organizer};
use super::compare::{Guest, answer_of, content_differs, guests, mark_guests, times_differ};
use super::read::{events, head, head_text, tree};
use crate::ical::Word;
use crate::ical::tree::Node;
use crate::invitations;

const MOST_LETTERS: usize = 100;
const ANSWERS: [&str; 3] = ["ACCEPTED", "DECLINED", "TENTATIVE"];

pub enum What {
    Request {
        data: String,
        is_new: bool,
    },
    Cancel {
        data: String,
    },
    Reply {
        from: String,
        answer: String,
        word: Word,
        is_quiet: bool,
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
}

impl Case<'_> {
    fn guests(&self, root: &Node) -> Vec<Guest> {
        guests(root, self.owner, self.people)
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

    fn written(&self, mut root: Node) -> Prepared {
        let current = self.guests(&root);
        let earlier = self.earlier();
        let is_moved = self.old.is_some_and(|(old, _)| times_differ(old, &root));
        let is_outside = |guest: &Guest| self.people.find(&guest.key).is_none();
        let can_mail = current.iter().any(is_outside) && invitations::sender().is_some();
        mark_guests(&mut root, is_moved, &current, (self.people, can_mail));
        let text = root.render();
        let is_changed = self.old.is_none_or(|(old, _)| content_differs(old, &root));
        let knew = |guest: &Guest| earlier.iter().any(|one| one.key == guest.key);
        let asked = current.iter().filter_map(|guest| {
            let to = self.people.find(&guest.key).filter(|_| !guest.is_skipped)?;
            (is_changed || !knew(guest)).then(|| Letter {
                to: to.id.clone(),
                uid: head_text(&root, "UID"),
                title: head_text(&root, "SUMMARY"),
                what: What::Request {
                    data: text.clone(),
                    is_new: !knew(guest),
                },
            })
        });
        let gone = earlier
            .iter()
            .filter(|guest| !current.iter().any(|one| one.key == guest.key))
            .filter_map(|guest| self.cancel(guest));
        Prepared {
            letters: asked.chain(gone).take(MOST_LETTERS).collect(),
            text: Some(text),
        }
    }

    fn answered(&self, boss: &str, new: Option<&Node>) -> Prepared {
        let mut prepared = Prepared::default();
        let reference = self.old.map(|(root, _)| root).or(new);
        let before = self
            .old
            .and_then(|(root, _)| answer_of(root, self.owner, self.people));
        let after = match new {
            Some(root) => answer_of(root, self.owner, self.people),
            None => Some(("DECLINED".to_owned(), Word::default())),
        };
        let after = after.filter(|(answer, _)| ANSWERS.contains(&answer.as_str()));
        let after = after.filter(|after| before.as_ref() != Some(after));
        let (Some((answer, word)), Some(root)) = (after, reference) else {
            return prepared;
        };
        let is_same = before.is_some_and(|(earlier, _)| earlier == answer);
        if let Some(boss) = key_of(boss).and_then(|key| self.people.find(&key)) {
            prepared.letters.push(Letter {
                to: boss.id.clone(),
                uid: head_text(root, "UID"),
                title: head_text(root, "SUMMARY"),
                what: What::Reply {
                    from: self.owner.to_owned(),
                    answer,
                    is_quiet: is_same && word.is_empty(),
                    word,
                },
            });
        }
        prepared
    }
}

pub fn prepare(owner: &str, old: Option<&str>, new: Option<&str>) -> Result<Prepared> {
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
    };
    if people.is(owner, &boss) {
        return Ok(match new_root {
            Some(root) => case.written(root),
            None => case.removed(),
        });
    }
    if !is_guest {
        return Ok(untouched);
    }
    Ok(Prepared {
        text: untouched.text,
        ..case.answered(&boss, new_root.as_ref())
    })
}
