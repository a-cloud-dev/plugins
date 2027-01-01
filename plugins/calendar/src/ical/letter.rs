use acloud::Timestamp;
use chrono::NaiveDateTime;

use super::address::{key_of, plain};
use super::feed::calendar_node;
use super::finish::finish;
use super::incoming::origin_sequence;
use super::model::ParticipationStatus;
use super::note::{self, Word};
use super::read::{
    RICH_PROP, events, exdate_keys, fields, key_of as date_key, master, may_see, start_of,
};
use super::said::Said;
use super::series::matching_key;
use super::time::{When, local_of};
use super::tree::{Item, Node, Prop};
use super::{clock, scope};

pub const PROOF: &str = "X-ACLOUD-PROOF";
const DAY: i64 = 86_400;
const SCHEDULED_HERE: &str = "1.2";
const TOLD: [&str; 18] = [
    "UID",
    "SEQUENCE",
    "SUMMARY",
    "DESCRIPTION",
    RICH_PROP,
    "LOCATION",
    "GEO",
    "URL",
    "DTSTART",
    "DTEND",
    "DURATION",
    "RRULE",
    "RDATE",
    "EXDATE",
    "RECURRENCE-ID",
    "STATUS",
    "CLASS",
    "ATTENDEE",
];
const NO_NEWS: [&str; 2] = ["SEQUENCE", "ATTENDEE"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Request,
    Cancel,
    Reply,
}

impl Method {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Request => "REQUEST",
            Self::Cancel => "CANCEL",
            Self::Reply => "REPLY",
        }
    }
}

pub struct Letter {
    pub method: Method,
    pub is_new: bool,
    pub to: Vec<String>,
    pub proof: Option<String>,
    events: Vec<Node>,
}

pub struct Span {
    pub from: NaiveDateTime,
    pub to: NaiveDateTime,
    pub whole_day: bool,
    pub zone: Option<String>,
}

pub struct Summary {
    pub title: String,
    pub time: Option<Span>,
    pub place: String,
    pub text: String,
    pub guests: Vec<String>,
    pub repeats: bool,
    pub note: String,
    pub proposed: Option<Span>,
    pub answer: Option<ParticipationStatus>,
}

fn is_mailed(prop: &Prop) -> bool {
    key_of(&prop.value).is_some_and(|key| key.starts_with("mailto:"))
        && prop.param("SCHEDULE-STATUS") != Some(SCHEDULED_HERE)
        && prop
            .param("SCHEDULE-AGENT")
            .is_none_or(|agent| agent.eq_ignore_ascii_case("SERVER"))
}

fn guests(node: &Node) -> impl Iterator<Item = String> + '_ {
    node.all("ATTENDEE")
        .filter(|prop| is_mailed(prop))
        .filter_map(|prop| key_of(&prop.value))
}

fn is_guest(node: &Node, guest: &str) -> bool {
    guests(node).any(|key| key == guest)
}

fn told(node: &Node) -> Node {
    let mut told = Node::new("VEVENT");
    let shown = |prop: &&Prop| {
        TOLD.contains(&prop.name.as_str()) && (prop.name != "ATTENDEE" || is_mailed(prop))
    };
    for prop in node.props().filter(shown) {
        told.push(
            note::without(prop.clone())
                .without_param("SCHEDULE-STATUS")
                .without_param("SCHEDULE-AGENT")
                .without_param("X-ACLOUD-NOT-NOTIFIED"),
        );
    }
    told
}

fn left_out(head: &mut Node, other: &Node) {
    let zone = start_of(head).ok().and_then(|start| start.zone_name());
    let when = other
        .get("RECURRENCE-ID")
        .and_then(|prop| When::parse(prop).ok());
    if let Some(when) = when
        && !exdate_keys(head, zone.as_deref()).contains(&date_key(&when, zone.as_deref()))
    {
        head.push(when.prop("EXDATE"));
    }
}

fn seen_by(root: &Node, guest: &str) -> Vec<Node> {
    let (with, without): (Vec<&Node>, Vec<&Node>) =
        events(root).partition(|node| is_guest(node, guest));
    let mut seen: Vec<Node> = with.into_iter().map(told).collect();
    if let Some(head) = seen
        .iter_mut()
        .find(|node| node.get("RECURRENCE-ID").is_none())
    {
        for other in without {
            left_out(head, other);
        }
    }
    if root_hides(root) {
        for node in &mut seen {
            node.retain_props(|prop| {
                prop.name != "ATTENDEE" || key_of(&prop.value).is_some_and(|key| key == guest)
            });
        }
    }
    seen
}

fn root_hides(root: &Node) -> bool {
    master(root).is_ok_and(|head| !may_see(head))
}

fn all_guests(root: Option<&Node>) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for guest in root.into_iter().flat_map(events).flat_map(guests) {
        if !found.contains(&guest) {
            found.push(guest);
        }
    }
    found
}

fn news(events: &[Node]) -> String {
    let without = events.iter().map(|node| {
        let mut node = node.clone();
        node.retain_props(|prop| !NO_NEWS.contains(&prop.name.as_str()));
        node.render()
    });
    without.collect()
}

fn letter_to(guest: &str, before: Option<&Node>, after: Option<&Node>) -> Option<Letter> {
    let seen = |root: Option<&Node>| root.map_or_else(Vec::new, |root| seen_by(root, guest));
    let (old, new) = (seen(before), seen(after));
    let (method, events) = match (old.is_empty(), new.is_empty()) {
        (true, true) => return None,
        (false, true) => (Method::Cancel, old.clone()),
        (_, false) if news(&old) == news(&new) => return None,
        (_, false) => (Method::Request, new),
    };
    Some(Letter {
        method,
        is_new: old.is_empty(),
        to: vec![guest.to_owned()],
        proof: None,
        events,
    })
}

pub fn letters(before: Option<&Node>, after: Option<&Node>) -> Vec<Letter> {
    let mut everyone = all_guests(after);
    everyone.extend(all_guests(before));
    everyone.sort_unstable();
    everyone.dedup();
    let is_told_here = |guest: &String| {
        let mut all = after.into_iter().flat_map(events);
        all.any(|node| {
            node.all("ATTENDEE").any(|prop| {
                prop.param("SCHEDULE-STATUS") == Some(SCHEDULED_HERE)
                    && key_of(&prop.value).as_ref() == Some(guest)
            })
        })
    };
    everyone.retain(|guest| !is_told_here(guest));
    everyone
        .iter()
        .filter_map(|guest| letter_to(guest, before, after))
        .collect()
}

pub fn reply(root: &Node, mine: &[String], from: &str, said: &Said) -> Letter {
    let (status, word) = (said.answer.as_str(), &said.word);
    let zone = events(root).next().and_then(|node| start_of(node).ok());
    let zone = zone.and_then(|start| start.zone_name());
    let is_asked = |node: &&Node| {
        let key = said.date.as_deref();
        key.is_none_or(|key| matching_key(node, key, zone.as_deref()))
    };
    let answered = |node: &Node| {
        let own = node
            .all("ATTENDEE")
            .find(|prop| key_of(&prop.value).is_some_and(|key| mine.contains(&key)))?;
        let mut own = own.clone().with_param("PARTSTAT", status);
        own = own.without_param("EMAIL");
        own.value = format!("mailto:{from}");
        let mut answer = told(node);
        if let Some(sequence) = origin_sequence(node) {
            answer.replace(Prop::new("SEQUENCE", &[], &sequence.to_string()));
        }
        answer.remove("ATTENDEE");
        answer.items.extend(word.comment().map(Item::Prop));
        answer.push(
            word.proposing(note::without(own))
                .without_param("RSVP")
                .without_param("SCHEDULE-STATUS"),
        );
        answer.push(
            node.get("ORGANIZER")?
                .clone()
                .without_param("SCHEDULE-STATUS"),
        );
        Some(answer)
    };
    let events: Vec<Node> = events(root).filter(is_asked).filter_map(answered).collect();
    let to = events
        .iter()
        .find_map(|event| event.get("ORGANIZER"))
        .and_then(|prop| key_of(&prop.value))
        .filter(|key| key.starts_with("mailto:"));
    Letter {
        method: Method::Reply,
        is_new: false,
        to: to.into_iter().collect(),
        proof: None,
        events,
    }
}

fn span(node: &Node) -> Option<Span> {
    let start = start_of(node).ok()?;
    let seconds = super::read::duration_seconds(node, &start);
    let from = start.local();
    let zone = start.zone_name();
    let to = match zone.as_deref() {
        _ if start.is_date() => from + chrono::Duration::seconds((seconds - DAY).max(0)),
        Some(name) => local_of(Some(name), start.instant() + seconds),
        None => from + chrono::Duration::seconds(seconds),
    };
    Some(Span {
        from,
        to,
        whole_day: start.is_date(),
        zone,
    })
}

fn proposed(node: &Node) -> Option<Span> {
    let proposed = Word::of(node.get("ATTENDEE")?).proposed?;
    let start = start_of(node).ok()?;
    let zone = start.zone_name();
    if start.is_date() {
        return Some(Span {
            from: local_of(None, proposed.start),
            to: local_of(None, (proposed.end - DAY).max(proposed.start)),
            whole_day: true,
            zone: None,
        });
    }
    Some(Span {
        from: local_of(zone.as_deref(), proposed.start),
        to: local_of(zone.as_deref(), proposed.end),
        whole_day: false,
        zone: zone.or_else(|| Some("UTC".to_owned())),
    })
}

fn said(node: &Node) -> Option<ParticipationStatus> {
    let guest = node.get("ATTENDEE")?;
    Some(super::read::participant(guest, false).participation_status)
}

impl Letter {
    pub fn addresses(&self) -> Vec<String> {
        self.to.iter().map(|key| plain(key)).collect()
    }

    pub fn guests(&self) -> Vec<(String, String)> {
        let named = |key: &String| {
            let events = self.events.iter().flat_map(|event| event.all("ATTENDEE"));
            let mut own = events.filter(|prop| key_of(&prop.value).as_ref() == Some(key));
            let name = own.find_map(|prop| prop.param("CN"));
            (plain(key), name.unwrap_or_default().to_owned())
        };
        self.to.iter().map(named).collect()
    }

    pub fn uid(&self) -> String {
        let uid = self.events.first().and_then(|event| event.text("UID"));
        uid.unwrap_or_default()
    }

    pub fn summary(&self) -> Option<Summary> {
        let first = self.events.first()?;
        let fields = fields(first).ok()?;
        let named = |person: &super::model::Participant| match person.name.as_str() {
            "" => person.email.clone(),
            name => name.to_owned(),
        };
        Some(Summary {
            title: fields.title,
            time: span(first),
            place: fields.location,
            text: fields.description,
            guests: fields.participants.values().map(named).collect(),
            repeats: scope::is_recurring(first),
            note: first.text("COMMENT").unwrap_or_default(),
            proposed: proposed(first).filter(|_| self.method == Method::Reply),
            answer: said(first).filter(|_| self.method == Method::Reply),
        })
    }

    fn event(&self, node: &Node, from: (&str, &str), now: Timestamp) -> Node {
        let mut event = node.clone();
        event.retain_props(|prop| prop.name != "ATTACH" || !is_held_here(&prop.value));
        scope::stamp(&mut event, clock(now));
        if let Some(proof) = &self.proof {
            event.push(Prop::new(PROOF, &[], proof));
        }
        if self.method == Method::Reply {
            return event;
        }
        event.remove("ORGANIZER");
        event.push(
            Prop::new("ORGANIZER", &[], &format!("mailto:{}", from.1))
                .with_param("CN", &super::write::quote(from.0)),
        );
        if self.method == Method::Request {
            event.map_props(|prop| {
                let is_open = prop
                    .param("PARTSTAT")
                    .is_none_or(|said| said == "NEEDS-ACTION");
                (prop.name == "ATTENDEE" && is_open)
                    .then(|| prop.clone().with_param("RSVP", "TRUE"))
            });
        }
        if self.method == Method::Cancel {
            event.retain_props(|prop| {
                prop.name != "ATTENDEE"
                    || key_of(&prop.value).is_some_and(|key| self.to.contains(&key))
            });
            event.replace(Prop::new("STATUS", &[], "CANCELLED"));
            let next = scope::sequence(node) + 1;
            event.replace(Prop::new("SEQUENCE", &[], &next.to_string()));
        }
        event
    }

    pub fn file(&self, from: (&str, &str), now: Timestamp) -> String {
        let mut root = calendar_node();
        root.push(Prop::new("CALSCALE", &[], "GREGORIAN"));
        root.push(Prop::new("METHOD", &[], self.method.name()));
        let events = self.events.iter();
        root.items
            .extend(events.map(|node| Item::Node(self.event(node, from, now))));
        finish(root)
    }
}

fn is_held_here(address: &str) -> bool {
    address.starts_with("urn:")
        || address.starts_with(crate::files::LINKED)
        || address.starts_with(crate::begin::APPS)
}
