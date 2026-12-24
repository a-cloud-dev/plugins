use super::address::{People, attendees, is_left_to_the_client, key_of};
use super::read::{events, events_mut, head};
use crate::ical::tree::{Node, Prop};
use crate::ical::{Word, without_word};

const VOLATILE: [&str; 3] = ["DTSTAMP", "LAST-MODIFIED", "SEQUENCE"];
const TIMES: [&str; 7] = [
    "DTSTART",
    "DTEND",
    "DURATION",
    "RRULE",
    "EXDATE",
    "RDATE",
    "RECURRENCE-ID",
];
const PERSONAL: [&str; 4] = ["PARTSTAT", "RSVP", STATUS, NOT_TOLD];
pub const STATUS: &str = "SCHEDULE-STATUS";
pub const NOT_TOLD: &str = "X-ACLOUD-NOT-NOTIFIED";

pub struct Guest {
    pub key: String,
    pub is_skipped: bool,
}

fn line(prop: &Prop) -> String {
    let hidden: &[&str] = if prop.name == "ATTENDEE" {
        &PERSONAL
    } else {
        &[]
    };
    let prop = &without_word(prop.clone());
    let params: Vec<String> = prop
        .params
        .iter()
        .filter(|(key, _)| !hidden.contains(&key.as_str()))
        .map(|(key, value)| format!("{key}={value}"))
        .collect();
    format!("{}|{}|{}", prop.name, params.join(";"), prop.value)
}

fn lines(root: &Node, keep: impl Fn(&str) -> bool) -> Vec<String> {
    events(root)
        .flat_map(|event| {
            let props = event.props().filter(|prop| keep(&prop.name)).map(line);
            std::iter::once("--".to_owned()).chain(props)
        })
        .collect()
}

pub fn times_differ(old: &Node, new: &Node) -> bool {
    let times = |root| lines(root, |name| TIMES.contains(&name));
    times(old) != times(new)
}

pub fn content_differs(old: &Node, new: &Node) -> bool {
    let content = |root| lines(root, |name| !VOLATILE.contains(&name));
    content(old) != content(new)
}

pub fn guests(root: &Node, owner: &str, people: &People) -> Vec<Guest> {
    let mut found: Vec<Guest> = Vec::new();
    for prop in events(root).flat_map(attendees) {
        let Some(key) = key_of(&prop.value) else {
            continue;
        };
        let is_known = found.iter().any(|guest| guest.key == key);
        if !is_known && !people.is(owner, &prop.value) {
            found.push(Guest {
                key,
                is_skipped: is_left_to_the_client(prop),
            });
        }
    }
    found
}

pub fn answer_of(root: &Node, person: &str, people: &People) -> Option<(String, Word)> {
    let own = attendees(head(root)?).find(|prop| people.is(person, &prop.value))?;
    let answer = own.param("PARTSTAT").unwrap_or("NEEDS-ACTION");
    Some((answer.to_ascii_uppercase(), Word::of(own)))
}

fn told(prop: Prop, is_reached: bool, is_mailed: bool) -> Prop {
    if is_reached || is_mailed {
        let status = if is_reached { "1.2" } else { "1.0" };
        prop.with_param(STATUS, status).without_param(NOT_TOLD)
    } else {
        prop.with_param(STATUS, "5.1").with_param(NOT_TOLD, "TRUE")
    }
}

pub fn mark_guests(root: &mut Node, is_moved: bool, guests: &[Guest], case: (&People, bool)) {
    let (people, can_mail) = case;
    for event in events_mut(root) {
        event.map_props(|prop| {
            if prop.name != "ATTENDEE" {
                return None;
            }
            let key = key_of(&prop.value)?;
            let guest = guests.iter().find(|guest| guest.key == key)?;
            let mut next = prop.clone();
            if is_moved {
                next = without_word(next)
                    .with_param("PARTSTAT", "NEEDS-ACTION")
                    .with_param("RSVP", "TRUE");
            }
            if guest.is_skipped {
                return Some(next);
            }
            let is_mailed = can_mail && key.starts_with("mailto:");
            Some(told(next, people.find(&key).is_some(), is_mailed))
        });
    }
}
