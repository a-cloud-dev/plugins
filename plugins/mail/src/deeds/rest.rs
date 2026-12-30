use std::hash::{DefaultHasher, Hash, Hasher};

use acloud::prelude::*;

use super::{Deed, Doer};
use crate::connected;
use crate::jobs::work;
use crate::mailbox::{self, Folders};
use crate::people::Me;
use crate::undo::Undo;
use crate::wishes;

const UNDO_SECONDS: i64 = 10;
const MOST_KNOWN_BYTES: usize = 32 * 1024;
const PLACING: [&str; 7] = [
    "archive", "trash", "delete", "spam", "inbox", "move", "mute",
];
const MARKING: [&str; 4] = ["read", "unstar", "label", "category"];

#[data]
#[derive(Clone, Default)]
pub struct Judged {
    pub mixed: Vec<String>,
    pub known: Vec<String>,
    pub is_silent: bool,
}

#[data]
#[derive(Clone)]
pub struct Rest {
    person: String,
    pressed_by: String,
    key: String,
    deed: Deed,
    than: i64,
    last_place: i64,
    judged: Judged,
}

fn key(person: &str, deed: &Deed) -> Option<String> {
    let mut words: Vec<&str> = Vec::new();
    let kind = match deed.act.as_str() {
        act if PLACING.contains(&act) => {
            words.extend(deed.messages.iter().map(String::as_str));
            "place"
        }
        "read" | "unread" => "read",
        "star" | "unstar" => "star",
        "category" => "category",
        "label" => {
            let labels = deed.value.split_whitespace();
            words.extend(labels.map(|label| label.trim_start_matches(['+', '-'])));
            "label"
        }
        _ => return None,
    };
    let mut talks: Vec<&String> = deed.talks.iter().collect();
    talks.sort_unstable();
    words.sort_unstable();
    let mut hasher = DefaultHasher::new();
    (kind, talks, words).hash(&mut hasher);
    Some(format!("{person}/{:x}", hasher.finish()))
}

fn begun(key: &str) -> String {
    format!("{key}+")
}

pub fn call_off(person: &str, key: &str) -> Result<bool> {
    let is_own = key
        .strip_prefix(person)
        .is_some_and(|rest| rest.starts_with('/'));
    if !is_own {
        return Ok(false);
    }
    let is_untouched = work::FOLLOW.cancel(key)?;
    Ok(!work::FOLLOW.cancel(&begun(key))? && is_untouched)
}

impl Doer<'_> {
    pub(super) fn leave_rest(&mut self, deed: &Deed, mut judged: Judged) -> Result<()> {
        let act = deed.act.as_str();
        let Some(key) = key(&self.me.id, deed).filter(|_| !self.is_rest) else {
            return Ok(());
        };
        if self.is_cut || self.by_hand {
            call_off(&self.me.id, &key)?;
        }
        if !self.is_cut || !(PLACING.contains(&act) || MARKING.contains(&act)) {
            return Ok(());
        }
        let mut room = MOST_KNOWN_BYTES;
        judged.known.retain(|address| {
            let left = room.checked_sub(address.len());
            room = left.unwrap_or(room);
            left.is_some()
        });
        let rest = Rest {
            person: self.me.id.clone(),
            pressed_by: connected::person_of(&self.me.id)?,
            key,
            deed: deed.clone(),
            than: i64::MAX,
            last_place: self.last_place,
            judged,
        };
        let soon = Timestamp::now().unix_seconds() + UNDO_SECONDS;
        let queued = work::FOLLOW.at(Timestamp::from_unix_seconds(soon));
        queued.key(rest.key.clone()).enqueue(&rest)?;
        self.undo.rest = rest.key;
        Ok(())
    }
}

pub fn go_on(rest: Rest) -> Result<()> {
    if !connected::is_open_to(&rest.pressed_by, &rest.person)? {
        return Ok(());
    }
    let person = rest.person.clone();
    mailbox::on_behalf_of(&person, || portion(rest))
}

fn portion(mut rest: Rest) -> Result<()> {
    let ids = mailbox::older(&rest.deed.talks, rest.than, rest.last_place)?;
    let Some(last) = ids.last() else {
        return Ok(());
    };
    let (me, folders) = (Me::load()?, Folders::load()?);
    let mut doer = Doer {
        is_rest: true,
        ..Doer::over(&me, &folders, mailbox::lines(&ids)?, &rest.deed)?
    };
    let mut is_left = false;
    let undo = match rest.deed.act.as_str() {
        "delete" => {
            doer.delete()?;
            is_left = doer.is_cut;
            Undo::default()
        }
        "spam" => doer.condemn_rest(&rest.judged)?,
        "mute" => doer.run(&Deed {
            act: "archive".to_owned(),
            ..rest.deed.clone()
        })?,
        _ => doer.run(&rest.deed)?,
    };
    wishes::follow(&rest.person, &undo)?;
    if ids.len() < mailbox::A_PORTION && !is_left {
        return Ok(());
    }
    if !is_left {
        rest.than = last.parse().map_err(|_| Error::not_found())?;
    }
    work::FOLLOW.key(begun(&rest.key)).enqueue(&rest)
}
