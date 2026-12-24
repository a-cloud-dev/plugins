use acloud::{Result, Timestamp};

use super::address::{key_of, plain};
use super::letter::PROOF;
use super::model::{EventPatch, Participant, ParticipationStatus, Scope};
use super::read::{
    duration_seconds, events, exdate_keys, key_of as date_key, master, participants, start_of,
};
use super::scope::{self, Edit};
use super::series::{matching_key, occurrences_before};
use super::time::When;
use super::tree::{Node, Prop, parse};
use super::{
    clock, finish,
    note::{Proposed, Word},
};

const LARGEST: usize = 256 * 1024;
const MOST_ANSWERS: usize = 200;
const ANSWERS: [(&str, ParticipationStatus); 3] = [
    ("ACCEPTED", ParticipationStatus::Accepted),
    ("TENTATIVE", ParticipationStatus::Tentative),
    ("DECLINED", ParticipationStatus::Declined),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub uid: String,
    pub guest: String,
    pub date: Option<When>,
    pub proof: Option<String>,
    start: Option<When>,
    sequence: i64,
    status: ParticipationStatus,
    word: Word,
}

fn when(node: &Node, name: &str) -> Option<When> {
    When::parse(node.get(name)?).ok()
}

fn answer(node: &Node) -> Option<Answer> {
    let guest = node.get("ATTENDEE")?;
    let said = guest.param("PARTSTAT")?.to_ascii_uppercase();
    let (_, status) = ANSWERS.into_iter().find(|(name, _)| *name == said)?;
    Some(Answer {
        uid: node.text("UID")?.trim().to_owned(),
        guest: mail_of(guest)?,
        date: when(node, "RECURRENCE-ID"),
        proof: node.text(PROOF),
        start: when(node, "DTSTART"),
        sequence: scope::sequence(node),
        status,
        word: Word::told(node, guest),
    })
}

fn mail_of(guest: &Prop) -> Option<String> {
    key_of(&guest.value).filter(|key| key.starts_with("mailto:"))
}

fn counter(node: &Node, sender: Option<&str>) -> Option<Answer> {
    let guests: Vec<&Prop> = node.all("ATTENDEE").collect();
    let guest = match (sender, guests.as_slice()) {
        (Some(sender), all) => all
            .iter()
            .find(|prop| plain(&prop.value).eq_ignore_ascii_case(sender.trim()))?,
        (None, [only]) => only,
        _ => return None,
    };
    let start = when(node, "DTSTART").filter(|start| !start.is_date())?;
    let end = start.instant() + duration_seconds(node, &start);
    let proposed = Proposed {
        start: start.instant(),
        end,
    };
    let is_off = guest.param("PARTSTAT") == Some("DECLINED");
    let word = Word::new(&node.text("COMMENT").unwrap_or_default(), Some(proposed));
    word.proposed?;
    Some(Answer {
        uid: node.text("UID")?.trim().to_owned(),
        guest: mail_of(guest)?,
        date: when(node, "RECURRENCE-ID"),
        proof: None,
        start: None,
        sequence: scope::sequence(node),
        status: if is_off {
            ParticipationStatus::Declined
        } else {
            ParticipationStatus::Tentative
        },
        word,
    })
}

fn is_of(root: &Node, method: &str) -> bool {
    root.get("METHOD")
        .is_some_and(|prop| prop.value.trim().eq_ignore_ascii_case(method))
}

pub fn is_answer(text: &str) -> bool {
    parse(text).is_ok_and(|root| is_of(&root, "REPLY") || is_of(&root, "COUNTER"))
}

pub fn answers(text: &str, sender: Option<&str>) -> Vec<Answer> {
    let Ok(root) = parse(text) else {
        return Vec::new();
    };
    if text.len() > LARGEST {
        return Vec::new();
    }
    if is_of(&root, "COUNTER") {
        return events(&root)
            .filter_map(|node| counter(node, sender))
            .take(MOST_ANSWERS)
            .collect();
    }
    if !is_of(&root, "REPLY") {
        return Vec::new();
    }
    events(&root)
        .filter_map(answer)
        .take(MOST_ANSWERS)
        .collect()
}

fn takes_place(head: &Node, date: &When) -> Result<bool> {
    let zone = start_of(head)?.zone_name();
    let key = date_key(date, zone.as_deref());
    let own = start_of(head)?.with_local(super::time::parse_local(&key)?);
    let step = if own.is_date() {
        chrono::Duration::days(1)
    } else {
        chrono::Duration::seconds(1)
    };
    let after = own.with_local(own.local() + step);
    let is_off = exdate_keys(head, zone.as_deref()).contains(&key);
    Ok(!is_off && occurrences_before(head, &after)? > occurrences_before(head, &own)?)
}

impl Answer {
    pub fn is_from(&self, sender: &str) -> bool {
        plain(&self.guest).eq_ignore_ascii_case(sender.trim())
    }

    fn is_theirs(&self, prop: &Prop) -> bool {
        key_of(&prop.value).as_ref() == Some(&self.guest)
    }

    fn is_about(&self, start: &When, sequence: i64) -> bool {
        match &self.start {
            Some(answered) => {
                answered.is_date() == start.is_date() && answered.instant() == start.instant()
            }
            None => self.sequence >= sequence,
        }
    }

    fn to_all(&self, mut root: Node) -> Result<Option<Node>> {
        let head = master(&root)?;
        if !self.is_about(&start_of(head)?, scope::sequence(head)) {
            return Ok(None);
        }
        let (name, _) = ANSWERS
            .into_iter()
            .find(|(_, status)| *status == self.status)
            .unwrap_or(ANSWERS[0]);
        let mut is_new = false;
        for node in root.nodes_mut().filter(|node| node.name == "VEVENT") {
            node.map_props(|prop| {
                let is_theirs = prop.name == "ATTENDEE" && self.is_theirs(prop);
                if !is_theirs || prop.param("PARTSTAT") == Some(name) {
                    return None;
                }
                is_new = true;
                Some(
                    prop.clone()
                        .with_param("PARTSTAT", name)
                        .without_param("RSVP"),
                )
            });
            is_new |= self.word.write(node, |prop| self.is_theirs(prop));
        }
        Ok(is_new.then_some(root))
    }

    fn to_one(&self, root: Node, date: &When, now: Timestamp) -> Result<Option<Node>> {
        let head = master(&root)?;
        let first = start_of(head)?;
        let zone = first.zone_name();
        let key = date_key(date, zone.as_deref());
        let own = events(&root).find(|node| matching_key(node, &key, zone.as_deref()));
        let start = match own {
            Some(node) => start_of(node)?,
            None if takes_place(head, date)? => first.with_local(super::time::parse_local(&key)?),
            None => return Ok(None),
        };
        let mut people = participants(own.unwrap_or(head));
        let guest = plain(&self.guest);
        let is_new = |known: &Participant| {
            known.participation_status != self.status
                || known.note != self.word.note
                || known.proposed != self.word.proposed
        };
        let Some(person) = people
            .get_mut(&guest)
            .filter(|person| is_new(person))
            .filter(|_| self.is_about(&start, scope::sequence(head)))
        else {
            return Ok(None);
        };
        person.participation_status = self.status;
        let patch = EventPatch {
            participants: Some(people),
            ..EventPatch::default()
        };
        let edit = Edit {
            scope: Scope::This,
            recurrence_id: Some(&key),
            patch: &patch,
            rules: None,
        };
        let mut head = scope::apply(root, &edit, "", clock(now))?.head;
        let own = head.iter_mut().flat_map(|root| root.nodes_mut());
        for node in own.filter(|node| matching_key(node, &key, zone.as_deref())) {
            self.word.write(node, |prop| self.is_theirs(prop));
        }
        Ok(head)
    }

    pub fn applied(&self, data: &str, now: Timestamp) -> Result<Option<String>> {
        let root = super::parsed(data)?;
        let next = match &self.date {
            Some(date) if scope::is_recurring(master(&root)?) => self.to_one(root, date, now)?,
            _ => self.to_all(root)?,
        };
        Ok(next.map(finish::finish))
    }
}
