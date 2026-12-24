mod address;
mod checks;
#[cfg(test)]
mod differential_rrule_tests;
mod exceptions;
mod expand;
mod feed;
mod finish;
pub mod model;
#[cfg(test)]
mod participant_tests;
mod read;
mod rrule;
mod scope;
mod series;
pub mod spans;
mod time;
mod timezone;
#[cfg(test)]
mod timezone_tests;
pub mod tree;
mod write;
mod zones;

use acloud::{Error, Result, Timestamp};
use chrono::{DateTime, NaiveDateTime};

pub use checks::check_zone;
pub use feed::{Entry, merge, split};
pub use model::{EventFields, EventPatch, EventView, RecurrenceRule, Scope};
use scope::Edit;
use time::When;
pub use time::parse_duration;
use tree::{Item, Node, Prop};
pub use zones::zone;

pub const PRODUCT: &str = "-//a.cloud//Calendar//EN";

pub struct Change<'a> {
    pub scope: Scope,
    pub recurrence_id: Option<&'a str>,
    pub patch: &'a EventPatch,
    pub rules: Option<&'a [RecurrenceRule]>,
}

pub struct Changed {
    pub head: Option<String>,
    pub tail: Option<String>,
}

fn invalid(field: &'static str, reason: &str) -> Error {
    Error::invalid(format!("{field}: {reason}"))
}

fn parsed(data: &str) -> Result<Node> {
    tree::parse(data).map_err(|error| invalid("calendar-data", &error.to_string()))
}

fn clock(now: Timestamp) -> NaiveDateTime {
    DateTime::from_timestamp(now.unix_seconds(), 0)
        .unwrap_or_default()
        .naive_utc()
}

pub fn view(data: &str, calendar: &str) -> Result<EventView> {
    read::view(&parsed(data)?, calendar)
}

pub fn short(address: &str) -> String {
    address::plain(address)
}

pub fn create(
    uid: &str,
    fields: &EventFields,
    rules: &[RecurrenceRule],
    now: Timestamp,
) -> Result<String> {
    let patch = write::full_patch(fields);
    checks::check_patch(&patch)?;
    checks::check_rules(rules)?;
    let start = When::build(
        time::parse_local(&fields.start)?,
        fields.time_zone.as_deref(),
        fields.show_without_time,
    );
    let mut event = Node::new("VEVENT");
    event.push(Prop::new("UID", &[], uid));
    event.push(Prop::new("SEQUENCE", &[], "0"));
    event.push(start.prop("DTSTART"));
    write::apply(&mut event, &patch)?;
    for rule in rules {
        event.push(Prop::new("RRULE", &[], &rrule::format(rule, &start)?));
    }
    scope::stamp(&mut event, clock(now));
    let mut root = feed::calendar_node();
    root.items.push(Item::Node(event));
    Ok(finish::finish(root))
}

pub fn change(data: &str, change: &Change<'_>, tail: &str, now: Timestamp) -> Result<Changed> {
    checks::check_patch(change.patch)?;
    checks::check_rules(change.rules.unwrap_or_default())?;
    let edit = Edit {
        scope: change.scope,
        recurrence_id: change.recurrence_id,
        patch: change.patch,
        rules: change.rules,
    };
    let outcome = scope::apply(parsed(data)?, &edit, tail, clock(now))?;
    Ok(Changed {
        head: outcome.head.map(finish::finish),
        tail: outcome.tail.map(finish::finish),
    })
}

pub fn remove(
    data: &str,
    scope: Scope,
    recurrence_id: Option<&str>,
    now: Timestamp,
) -> Result<Option<String>> {
    let left = scope::remove(parsed(data)?, scope, recurrence_id, clock(now))?;
    Ok(left.map(finish::finish))
}
