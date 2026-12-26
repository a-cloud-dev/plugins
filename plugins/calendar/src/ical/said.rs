use std::collections::BTreeSet;

use acloud::Result;

use super::expand::visit;
use super::note::Word;
use super::read::{events, exdate_keys, key_of as date_key, master, start_of};
use super::scope::is_recurring;
use super::series::{
    current_rules, matching_key, new_override, occurrence_when, occurrences_before,
};
use super::time::{When, parse_local};
use super::tree::{Item, Node};

const OPEN: &str = "NEEDS-ACTION";
const DECLINED: &str = "DECLINED";
const ANSWERS: [&str; 3] = ["ACCEPTED", "TENTATIVE", DECLINED];
const MOST_DATES: usize = 200;

pub enum Dates<'a> {
    All,
    One(&'a str),
    From(&'a str),
}

pub struct Said {
    pub date: Option<String>,
    pub answer: String,
    pub word: Word,
    pub is_same: bool,
}

type Own = (String, Word);

pub fn takes_place(head: &Node, date: &When) -> Result<bool> {
    let zone = start_of(head)?.zone_name();
    let key = date_key(date, zone.as_deref());
    let own = start_of(head)?.with_local(parse_local(&key)?);
    let step = if own.is_date() {
        chrono::Duration::days(1)
    } else {
        chrono::Duration::seconds(1)
    };
    let after = own.with_local(own.local() + step);
    let is_off = exdate_keys(head, zone.as_deref()).contains(&key);
    Ok(!is_off && occurrences_before(head, &after)? > occurrences_before(head, &own)?)
}

fn zone_of(root: &Node) -> Option<String> {
    start_of(master(root).ok()?).ok()?.zone_name()
}

pub fn with_date(mut root: Node, key: &str) -> Result<Option<Node>> {
    let head = master(&root)?;
    let first = start_of(head)?;
    let zone = first.zone_name();
    if events(&root).any(|node| matching_key(node, key, zone.as_deref())) {
        return Ok(Some(root));
    }
    let when = occurrence_when(&first, key)?;
    if !is_recurring(head) || !takes_place(head, &when)? {
        return Ok(None);
    }
    let made = new_override(head, &when)?;
    root.items.push(Item::Node(made));
    Ok(Some(root))
}

pub fn answer(
    root: &mut Node,
    date: Option<&str>,
    is_from: impl Fn(&str) -> bool,
    (answer, word): (&str, &Word),
) -> bool {
    let zone = zone_of(root);
    let is_asked = |node: &Node| date.is_none_or(|key| matching_key(node, key, zone.as_deref()));
    mark(root, is_asked, is_from, (answer, word))
}

fn mark(
    root: &mut Node,
    is_asked: impl Fn(&Node) -> bool,
    is_from: impl Fn(&str) -> bool,
    (answer, word): (&str, &Word),
) -> bool {
    let mut is_known = false;
    let events = root.nodes_mut().filter(|node| node.name == "VEVENT");
    for event in events.filter(|node| is_asked(node)) {
        event.map_props(|prop| {
            if prop.name != "ATTENDEE" || !is_from(&prop.value) {
                return None;
            }
            is_known = true;
            let next = prop.clone().with_param("PARTSTAT", answer);
            Some(word.beside(next.without_param("RSVP")))
        });
    }
    is_known
}

fn opened_until(root: &mut Node, cut: &When) -> Result<()> {
    let head = master(root)?.clone();
    let first = start_of(&head)?;
    let zone = first.zone_name();
    let mut earlier = BTreeSet::new();
    for rule in current_rules(&head)? {
        visit(&rule, first.local(), None, &mut |at| {
            let is_before = at < cut.local();
            if is_before {
                earlier.insert(at);
            }
            is_before
        });
    }
    let off = exdate_keys(&head, zone.as_deref());
    for local in earlier.into_iter().rev().take(MOST_DATES) {
        let when = first.with_local(local);
        let key = date_key(&when, zone.as_deref());
        let is_open = events(root).any(|node| matching_key(node, &key, zone.as_deref()));
        if !is_open && !off.contains(&key) {
            root.items.push(Item::Node(new_override(&head, &when)?));
        }
    }
    Ok(())
}

fn answer_from(
    root: &mut Node,
    key: &str,
    is_me: impl Fn(&str) -> bool,
    told: (&str, &Word),
) -> Result<bool> {
    let first = start_of(master(root)?)?;
    let zone = first.zone_name();
    opened_until(root, &occurrence_when(&first, key)?)?;
    let is_asked = |node: &Node| {
        let single = node.get("RECURRENCE-ID");
        let when = single.and_then(|prop| When::parse(prop).ok());
        when.is_none_or(|when| date_key(&when, zone.as_deref()).as_str() >= key)
    };
    Ok(mark(root, is_asked, is_me, told))
}

pub fn answered(
    root: Node,
    dates: &Dates<'_>,
    is_me: impl Fn(&str) -> bool,
    told: (&str, &Word),
) -> Result<Option<Node>> {
    if !told.1.suits(&start_of(master(&root)?)?) {
        return Err(super::invalid("proposed", "whole days begin at midnight"));
    }
    let (Dates::One(key) | Dates::From(key)) = dates else {
        let mut root = root;
        return Ok(answer(&mut root, None, is_me, told).then_some(root));
    };
    let Some(mut opened) = with_date(root.clone(), key)? else {
        return Err(super::invalid(
            "recurrence-id",
            "the series has no such date",
        ));
    };
    if matches!(dates, Dates::One(_)) {
        return Ok(answer(&mut opened, Some(key), is_me, told).then_some(opened));
    }
    let mut root = root;
    Ok(answer_from(&mut root, key, is_me, told)?.then_some(root))
}

struct Copy<'a, F> {
    root: &'a Node,
    head: &'a Node,
    zone: Option<String>,
    is_me: &'a F,
}

impl<'a, F: Fn(&str) -> bool> Copy<'a, F> {
    fn of(root: &'a Node, is_me: &'a F) -> Option<Self> {
        Some(Self {
            root,
            head: master(root).ok()?,
            zone: zone_of(root),
            is_me,
        })
    }

    fn own(&self, node: &Node) -> Option<Own> {
        let own = node
            .all("ATTENDEE")
            .find(|prop| (self.is_me)(&prop.value))?;
        let answer = own.param("PARTSTAT").unwrap_or(OPEN);
        Some((answer.to_ascii_uppercase(), Word::of(own)))
    }

    fn off(&self) -> Vec<String> {
        exdate_keys(self.head, self.zone.as_deref())
    }

    fn dates(&self) -> impl Iterator<Item = String> + '_ {
        let single = events(self.root).filter_map(|node| node.get("RECURRENCE-ID"));
        let when = single.filter_map(|prop| When::parse(prop).ok());
        when.map(|when| date_key(&when, self.zone.as_deref()))
    }

    fn on(&self, key: &str) -> Option<Own> {
        if self.off().iter().any(|off| off == key) {
            return Some((DECLINED.to_owned(), Word::default()));
        }
        let zone = self.zone.as_deref();
        let own = events(self.root).find(|node| matching_key(node, key, zone));
        self.own(own.unwrap_or(self.head))
    }
}

fn newly(date: Option<String>, before: Option<&Own>, now: Option<Own>) -> Option<Said> {
    let (answer, word) = now.filter(|now| before != Some(now))?;
    Some(Said {
        date,
        is_same: before.is_some_and(|(earlier, _)| *earlier == answer),
        answer,
        word,
    })
}

impl Said {
    pub fn is_answer(&self) -> bool {
        ANSWERS.contains(&self.answer.as_str())
    }
}

pub fn changes(old: Option<&Node>, new: Option<&Node>, is_me: impl Fn(&str) -> bool) -> Vec<Said> {
    let old = old.and_then(|root| Copy::of(root, &is_me));
    let new = new.and_then(|root| Copy::of(root, &is_me));
    let before = old.as_ref().and_then(|copy| copy.own(copy.head));
    let now = match &new {
        Some(copy) => copy.own(copy.head),
        None => Some((DECLINED.to_owned(), Word::default())),
    };
    let whole = newly(None, before.as_ref(), now.clone()).filter(Said::is_answer);
    let is_whole = whole.is_some();
    let mut found: Vec<Said> = whole.into_iter().collect();
    let Some(new) = new.filter(|copy| is_recurring(copy.head)) else {
        return found;
    };
    let mut dates: BTreeSet<String> = new.dates().collect();
    if let Some(old) = &old {
        let known = old.off();
        dates.extend(old.dates());
        dates.extend(new.off().into_iter().filter(|key| !known.contains(key)));
    }
    let single = dates.into_iter().filter_map(|key| {
        let kept = old.as_ref().filter(|_| !is_whole);
        let expected = kept.map_or_else(|| now.clone(), |copy| copy.on(&key));
        let next = new.on(&key);
        newly(Some(key), expected.as_ref(), next).filter(|said| is_whole || said.is_answer())
    });
    found.extend(single.take(MOST_DATES));
    found
}

pub fn keep_dates(root: Node, held: &Node, is_me: impl Fn(&str) -> bool) -> Result<Node> {
    let Some(copy) = Copy::of(held, &is_me) else {
        return Ok(root);
    };
    let whole = copy.own(copy.head);
    let mut kept = root;
    for key in copy.dates().take(MOST_DATES) {
        let own = copy.on(&key);
        let said = newly(Some(key.clone()), whole.as_ref(), own).filter(Said::is_answer);
        let Some(said) = said else {
            continue;
        };
        let Some(mut opened) = with_date(kept.clone(), &key)? else {
            continue;
        };
        let told = (said.answer.as_str(), &said.word);
        answer(&mut opened, Some(&key), &is_me, told);
        kept = opened;
    }
    Ok(kept)
}
