use acloud::{Result, Timestamp};

use super::address::{key_of, plain};
use super::feed::{calendar_node, split};
use super::finish::finish;
use super::letter::{Method, PROOF};
use super::model::AlertOffset;
use super::read::{duration_seconds, events, exdate_keys, key_of as date_key, master, start_of};
use super::series::matching_key;
use super::time::When;
use super::tree::{Item, Node, Prop, parse};
use super::{clock, is_mail, scope, write};

const ORIGIN: &str = "X-ACLOUD-ORIGIN";
const LARGEST: usize = 128 * 1024;
const MOST_DATES: usize = 200;
const MOST_GUESTS: usize = 500;
const KEPT_OF_OWN: [&str; 3] = ["TRANSP", "COLOR", "CLASS"];
const TAKEN: [&str; 14] = [
    "UID",
    "SEQUENCE",
    "DTSTAMP",
    "SUMMARY",
    "DESCRIPTION",
    "LOCATION",
    "DTSTART",
    "DTEND",
    "DURATION",
    "RRULE",
    "RDATE",
    "EXDATE",
    "RECURRENCE-ID",
    "STATUS",
];
const TOLD_OF_PEOPLE: [&str; 4] = ["CN", "ROLE", "PARTSTAT", "CUTYPE"];

pub struct Incoming {
    pub method: Method,
    pub uid: String,
    pub organizer: String,
    pub proof: Option<String>,
    root: Node,
}

pub struct Shown {
    pub title: String,
    pub start: i64,
    pub end: i64,
    pub whole_day: bool,
    pub repeats: bool,
    pub place: String,
    pub organizer: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Age {
    New,
    Known,
    Outdated,
}

pub struct Mine<'a> {
    pub address: &'a str,
    pub all: &'a [String],
}

impl Mine<'_> {
    pub fn is(&self, prop: &Prop) -> bool {
        let key = key_of(&prop.value);
        key.is_some() && self.all.iter().any(|own| key_of(own) == key)
    }
}

fn person(prop: &Prop) -> Option<Prop> {
    let address = plain(&prop.value);
    if !is_mail(&address) {
        return None;
    }
    let told = TOLD_OF_PEOPLE
        .iter()
        .filter_map(|name| Some((*name, prop.param(name)?)));
    let clean = Prop::new(&prop.name, &[], &format!("mailto:{address}"));
    Some(told.fold(clean, |clean, (name, value)| {
        clean.with_param(name, &write::quote(value))
    }))
}

fn taken(event: &Node) -> Option<Node> {
    let mut clean = Node::new("VEVENT");
    for prop in event
        .props()
        .filter(|prop| TAKEN.contains(&prop.name.as_str()))
    {
        clean.push(prop.clone());
    }
    clean.push(person(event.get("ORGANIZER")?)?);
    for guest in event.all("ATTENDEE").take(MOST_GUESTS).filter_map(person) {
        clean.push(guest);
    }
    start_of(&clean).ok()?;
    Some(clean)
}

fn organizer_key(node: &Node) -> Option<String> {
    key_of(&node.get("ORGANIZER")?.value)
}

pub fn incoming(text: &str) -> Option<Incoming> {
    if text.len() > LARGEST {
        return None;
    }
    let method = parse(text).ok()?.get("METHOD")?.value.trim().to_uppercase();
    let method = match method.as_str() {
        "REQUEST" => Method::Request,
        "CANCEL" => Method::Cancel,
        _ => return None,
    };
    let mut found = split(text).ok()?;
    if found.skipped > 0 || found.objects.len() != 1 {
        return None;
    }
    let one = found.objects.pop()?;
    let mut root = parse(&one.data).ok()?;
    if events(&root).count() > MOST_DATES {
        return None;
    }
    let proof = events(&root).find_map(|node| node.text(PROOF));
    let clean: Vec<Node> = events(&root).map(taken).collect::<Option<_>>()?;
    let organizer = organizer_key(clean.first()?)?;
    if clean
        .iter()
        .any(|node| organizer_key(node).as_ref() != Some(&organizer))
    {
        return None;
    }
    root.items
        .retain(|item| matches!(item, Item::Node(node) if node.name == "VTIMEZONE"));
    root.items.extend(clean.into_iter().map(Item::Node));
    Some(Incoming {
        method,
        uid: one.uid,
        organizer: plain(&organizer),
        proof,
        root,
    })
}

fn version(node: &Node) -> (i64, String) {
    let stamp = node.get("DTSTAMP").map(|prop| prop.value.clone());
    (scope::sequence(node), stamp.unwrap_or_default())
}

fn origin(node: &Node) -> Option<(i64, String)> {
    let (sequence, stamp) = node.get(ORIGIN)?.value.split_once('/')?;
    Some((sequence.parse().ok()?, stamp.to_owned()))
}

pub fn origin_sequence(node: &Node) -> Option<i64> {
    origin(node).map(|(sequence, _)| sequence)
}

fn mark(node: &mut Node, (sequence, stamp): (i64, String)) {
    node.replace(Prop::new(ORIGIN, &[], &format!("{sequence}/{stamp}")));
}

fn date_of(node: &Node) -> Option<When> {
    When::parse(node.get("RECURRENCE-ID")?).ok()
}

fn is_whole(root: &Node) -> bool {
    events(root).any(|node| node.get("RECURRENCE-ID").is_none())
}

impl Incoming {
    pub fn shown(&self) -> Result<Shown> {
        let first = master(&self.root)?;
        let start = start_of(first)?;
        let organizer = first.get("ORGANIZER").and_then(|prop| prop.param("CN"));
        Ok(Shown {
            title: first.text("SUMMARY").unwrap_or_default(),
            start: start.instant(),
            end: start.instant() + duration_seconds(first, &start),
            whole_day: start.is_date(),
            repeats: scope::is_recurring(first),
            place: first.text("LOCATION").unwrap_or_default(),
            organizer: organizer.unwrap_or(&self.organizer).to_owned(),
        })
    }

    pub fn invites(&self, mine: &Mine<'_>) -> Option<String> {
        events(&self.root)
            .flat_map(|node| node.all("ATTENDEE"))
            .find(|prop| mine.is(prop))
            .map(|prop| plain(&prop.value))
    }

    fn counterpart<'a>(&self, held: &'a Node) -> Result<&'a Node> {
        let head = master(held)?;
        let date = date_of(master(&self.root)?).filter(|_| !is_whole(&self.root));
        let Some(date) = date else {
            return Ok(head);
        };
        let zone = start_of(head)?.zone_name();
        let key = date_key(&date, zone.as_deref());
        Ok(events(held)
            .find(|node| matching_key(node, &key, zone.as_deref()))
            .unwrap_or(head))
    }

    pub fn is_of_same_organizer(&self, held: &str) -> Result<bool> {
        let held = super::parsed(held)?;
        let theirs = organizer_key(master(&held)?);
        Ok(theirs.is_some_and(|key| plain(&key).eq_ignore_ascii_case(&self.organizer)))
    }

    pub fn age(&self, held: &str) -> Result<Age> {
        let held = super::parsed(held)?;
        let node = self.counterpart(&held)?;
        let (known, sent) = (origin(node), version(master(&self.root)?));
        Ok(
            match known.unwrap_or((scope::sequence(node), String::new())) {
                known if known > sent => Age::Outdated,
                known if known == sent => Age::Known,
                _ => Age::New,
            },
        )
    }

    pub fn answer(&self, held: &str, mine: &Mine<'_>) -> Result<Option<String>> {
        let held = super::parsed(held)?;
        let node = self.counterpart(&held)?;
        let asked = start_of(master(&self.root)?)?;
        let is_same = start_of(node)?.instant() == asked.instant();
        let said = node.all("ATTENDEE").find(|prop| mine.is(prop));
        Ok(said
            .and_then(|prop| prop.param("PARTSTAT"))
            .filter(|_| is_same)
            .map(str::to_ascii_uppercase))
    }

    fn own(&self, mine: &Mine<'_>, status: &str) -> Vec<Node> {
        let mut own: Vec<Node> = events(&self.root).cloned().collect();
        for node in &mut own {
            let sent = version(node);
            mark(node, sent);
            node.map_props(|prop| {
                (prop.name == "ATTENDEE" && mine.is(prop)).then(|| {
                    let mut next = prop
                        .clone()
                        .with_param("PARTSTAT", status)
                        .with_param("EMAIL", &plain(&prop.value));
                    next.value = mine.address.to_owned();
                    next
                })
            });
        }
        own
    }

    pub fn fresh(&self, mine: &Mine<'_>, status: &str, alerts: &[i32]) -> Result<String> {
        let mut root = calendar_node();
        root.items.extend(self.zones());
        let alerts: Vec<AlertOffset> = alerts
            .iter()
            .map(|minutes| AlertOffset {
                minutes_before: *minutes,
            })
            .collect();
        for mut node in self.own(mine, status) {
            write::apply_alerts(&mut node, &alerts);
            root.items.push(Item::Node(node));
        }
        Ok(finish(root))
    }

    fn zones(&self) -> impl Iterator<Item = Item> + '_ {
        let zones = self.root.nodes().filter(|node| node.name == "VTIMEZONE");
        zones.cloned().map(Item::Node)
    }

    pub fn merged(&self, held: &str, mine: &Mine<'_>, status: &str) -> Result<String> {
        let mut root = super::parsed(held)?;
        let head = master(&root)?.clone();
        let zone = start_of(&head)?.zone_name();
        let whole = is_whole(&self.root);
        let own = self.own(mine, status);
        let dates: Vec<String> = own
            .iter()
            .filter_map(date_of)
            .map(|date| date_key(&date, zone.as_deref()))
            .collect();
        let is_replaced = |node: &Node| {
            node.name == "VEVENT"
                && (whole
                    || dates
                        .iter()
                        .any(|key| matching_key(node, key, zone.as_deref())))
        };
        root.items
            .retain(|item| !matches!(item, Item::Node(node) if is_replaced(node)));
        for mut node in own {
            for prop in head
                .props()
                .filter(|prop| KEPT_OF_OWN.contains(&prop.name.as_str()))
            {
                node.push(prop.clone());
            }
            let alarms = head.nodes().filter(|child| child.name == "VALARM");
            node.items.extend(alarms.cloned().map(Item::Node));
            root.items.push(Item::Node(node));
        }
        let known: Vec<String> = root
            .nodes()
            .filter(|node| node.name == "VTIMEZONE")
            .filter_map(|node| node.text("TZID"))
            .collect();
        let is_new = |item: &Item| matches!(item, Item::Node(node) if node.text("TZID").is_some_and(|id| !known.contains(&id)));
        let zones: Vec<Item> = self.zones().filter(is_new).collect();
        root.items.extend(zones);
        Ok(finish(root))
    }

    pub fn called_off(&self, held: &str, now: Timestamp) -> Result<String> {
        let mut root = super::parsed(held)?;
        let date = date_of(master(&self.root)?).filter(|_| !is_whole(&self.root));
        if let Some(date) = date {
            let zone = start_of(master(&root)?)?.zone_name();
            let key = date_key(&date, zone.as_deref());
            let head = master(&root)?;
            let is_there = events(&root).any(|node| matching_key(node, &key, zone.as_deref()));
            if !is_there && exdate_keys(head, zone.as_deref()).contains(&key) {
                return Ok(held.to_owned());
            }
            let left = scope::remove(root, super::Scope::This, Some(&key), clock(now))?;
            return Ok(left.map_or_else(|| held.to_owned(), finish));
        }
        let sent = version(master(&self.root)?);
        for node in root.nodes_mut().filter(|node| node.name == "VEVENT") {
            node.replace(Prop::new("STATUS", &[], "CANCELLED"));
            mark(node, sent.clone());
        }
        Ok(finish(root))
    }
}

pub fn invited_as(data: &str, mine: &Mine<'_>) -> Result<Option<String>> {
    let root = super::parsed(data)?;
    let own = master(&root)?.all("ATTENDEE").find(|prop| mine.is(prop));
    Ok(own.map(|prop| {
        prop.param("EMAIL")
            .map_or_else(|| plain(&prop.value), str::to_owned)
    }))
}

pub fn said(data: &str, mine: &Mine<'_>) -> Result<Option<String>> {
    let root = super::parsed(data)?;
    let head = master(&root)?;
    let is_off = head
        .get("STATUS")
        .is_some_and(|prop| prop.value == "CANCELLED");
    let own = head.all("ATTENDEE").find(|prop| mine.is(prop));
    Ok(own.filter(|_| !is_off).map(|prop| {
        prop.param("PARTSTAT")
            .unwrap_or("NEEDS-ACTION")
            .to_ascii_uppercase()
    }))
}
