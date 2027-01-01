mod address;
mod answer;
mod checks;
#[cfg(test)]
mod differential_rrule_tests;
mod exceptions;
mod expand;
mod feed;
mod finish;
mod incoming;
mod index;
mod letter;
mod lines;
mod membership;
mod merged;
pub mod model;
mod moved;
mod note;
mod occasion;
#[cfg(test)]
mod participant_tests;
mod read;
mod rrule;
pub mod said;
mod scope;
mod series;
mod skipped;
pub mod spans;
mod subscribed;
mod task;
mod time;
mod timezone;
#[cfg(test)]
mod timezone_tests;
pub mod tree;
mod write;
mod zones;

use acloud::{Error, Result, Timestamp};
use chrono::{DateTime, NaiveDateTime};

pub use address::{full, plain};
pub use answer::{Answer, answers, is_answer};
pub use checks::check_zone;
pub use feed::{Entry, Split};
pub use incoming::{Age, Incoming, Mine, incoming, invited_as, said};
pub use index::{Index, Range, gathered, readable};
pub use letter::{Letter, Method, Span, Summary};
pub use merged::Merged;
pub use model::{EventFields, EventPatch, EventView, RecurrenceRule, Scope};
pub use moved::Moved;
pub use note::{Proposed, Word, is_beside, without as without_word};
pub use occasion::{at, duration, end, instant_in, shift, span_of};
pub use read::{attaches, may_change, may_invite, may_see, start_of};
pub use said::{Dates, Said};
use scope::Edit;
pub use skipped::Skipped;
pub use subscribed::subscribed;
pub use task::{About, Due, Task, Wish, changed_task, first_order, new_task, task};
use time::When;
pub use time::{parse_duration, resolve as instant};
use tree::{Item, Node, Prop};
pub use write::{quote, remind};
pub use zones::zone;

pub const PRODUCT: &str = "-//a.cloud//Calendar//EN";

const MOST_ANSWERS_BY_MAIL: usize = 50;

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

pub fn is_mail(address: &str) -> bool {
    let clean = |text: &str| {
        !text.is_empty()
            && !text
                .contains(|c: char| c.is_whitespace() || c.is_control() || "<>,;:\"@/".contains(c))
    };
    address
        .split_once('@')
        .is_some_and(|(name, host)| clean(name) && clean(host) && host.contains('.'))
}

pub fn letters(before: Option<&str>, after: Option<&str>) -> Result<Vec<Letter>> {
    let (before, after) = (
        before.map(parsed).transpose()?,
        after.map(parsed).transpose()?,
    );
    Ok(letter::letters(before.as_ref(), after.as_ref()))
}

pub fn reply(data: &str, mine: &[String], from: &str, said: &Said) -> Result<Letter> {
    let mine: Vec<String> = mine.iter().filter_map(|own| address::key_of(own)).collect();
    let mut root = parsed(data)?;
    if let Some(key) = &said.date {
        root = said::with_date(root, key)?.ok_or_else(Error::not_found)?;
    }
    Ok(letter::reply(&root, &mine, from, said))
}

fn named(mine: &[String]) -> impl Fn(&str) -> bool {
    let mine: Vec<String> = mine.iter().filter_map(|own| address::key_of(own)).collect();
    move |value| address::key_of(value).is_some_and(|key| mine.contains(&key))
}

pub fn keep_dates(next: &str, held: &str, mine: &[String]) -> Result<String> {
    let kept = said::keep_dates(parsed(next)?, &parsed(held)?, named(mine))?;
    Ok(finish::finish(kept))
}

pub fn answers_between(before: &str, after: Option<&str>, mine: &[String]) -> Result<Vec<Said>> {
    let is_me = named(mine);
    let after = after.map(parsed).transpose()?;
    let mut said = said::changes(Some(&parsed(before)?), after.as_ref(), is_me);
    said.retain(Said::is_answer);
    said.truncate(MOST_ANSWERS_BY_MAIL);
    Ok(said)
}

pub fn has_date(data: &str, date: Option<&str>) -> bool {
    let opened = |key| said::with_date(parsed(data)?, key);
    date.is_none_or(|key| matches!(opened(key), Ok(Some(_))))
}

pub fn lets_guests_change(data: &str) -> Result<bool> {
    Ok(may_change(read::master(&parsed(data)?)?))
}

pub fn organizer_address(data: &str) -> Result<Option<String>> {
    let root = parsed(data)?;
    let organizer = read::master(&root)?.get("ORGANIZER");
    Ok(organizer.map(|prop| prop.value.clone()))
}

pub fn organizer(data: &str) -> Result<Option<String>> {
    let root = parsed(data)?;
    let organizer = read::master(&root)?.get("ORGANIZER");
    Ok(organizer.map(|prop| short(&prop.value)))
}

pub fn is_organized_by(data: &str, mine: &[String]) -> Result<bool> {
    let organizer = organizer(data)?;
    Ok(organizer.is_some_and(|boss| {
        mine.iter()
            .any(|own| short(own).eq_ignore_ascii_case(&boss))
    }))
}

pub fn renewed(data: &str, over: Option<&str>) -> Result<String> {
    let mut root = parsed(data)?;
    let last = over.map(parsed).transpose()?;
    let last = last.as_ref().map(read::master).transpose()?;
    scope::outrun(&mut root, last)?;
    Ok(root.render())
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
