use std::collections::BTreeSet;

use super::read::{duration_seconds, events, start_of};
use super::spans::{Series, Window};
use super::time::When;
use super::tree::Node;

const AHEAD: i64 = 5 * 366 * 86_400;
const MOST_DATES: usize = 2_000;
const RULES: [&str; 2] = ["RRULE", "RDATE"];

type Times = (i64, i64, Option<String>, bool);

pub struct Moved {
    is_whole: bool,
    dates: BTreeSet<i64>,
}

fn times(event: &Node) -> Option<Times> {
    let start = start_of(event).ok()?;
    let length = duration_seconds(event, &start);
    Some((start.instant(), length, start.zone_name(), start.is_date()))
}

fn date_of(event: &Node) -> Option<i64> {
    Some(When::parse(event.get("RECURRENCE-ID")?).ok()?.instant())
}

fn series(root: &Node) -> Option<&Node> {
    events(root).find(|event| event.get("RECURRENCE-ID").is_none())
}

fn rules(event: &Node) -> Vec<&str> {
    let all = RULES.iter().flat_map(|name| event.all(name));
    all.map(|prop| prop.value.as_str()).collect()
}

fn dates(root: &Node, from: i64) -> Option<Vec<Window>> {
    let all = Series::of(root, "VEVENT").ok()?;
    Some(all.between((from, from + AHEAD), MOST_DATES))
}

fn has_new_dates(old: &Node, new: &Node, from: i64) -> bool {
    let Some((before, after)) = dates(old, from).zip(dates(new, from)) else {
        return true;
    };
    let before: BTreeSet<Window> = before.into_iter().collect();
    after.iter().any(|date| !before.contains(date))
}

fn is_whole(old: &Node, new: &Node) -> bool {
    let (before, after) = match (series(old), series(new)) {
        (Some(before), Some(after)) => (before, after),
        (None, None) => return false,
        _ => return true,
    };
    let now = times(after);
    if times(before) != now {
        return true;
    }
    let from = now.map_or(0, |(start, ..)| start);
    rules(before) != rules(after) && has_new_dates(old, new, from)
}

impl Moved {
    pub fn between(old: &Node, new: &Node) -> Self {
        let length = series(old).and_then(times).map(|(_, length, ..)| length);
        let was = |date: i64| {
            let single = events(old).find(|event| date_of(event) == Some(date));
            let single = single
                .and_then(times)
                .map(|(start, length, ..)| (start, length));
            single.or_else(|| Some((date, length?)))
        };
        let is_moved = |event: &Node| {
            let date = date_of(event)?;
            let now = times(event).map(|(start, length, ..)| (start, length));
            (was(date) != now).then_some(date)
        };
        Self {
            is_whole: is_whole(old, new),
            dates: events(new).filter_map(is_moved).collect(),
        }
    }

    pub fn is_any(&self) -> bool {
        self.is_whole || !self.dates.is_empty()
    }

    pub fn has(&self, event: &Node) -> bool {
        self.is_whole || date_of(event).is_some_and(|date| self.dates.contains(&date))
    }
}
