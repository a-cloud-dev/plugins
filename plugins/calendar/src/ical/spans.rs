use std::collections::{BTreeMap, BTreeSet};

use acloud::Result;
use chrono::{DateTime, Duration, NaiveDateTime};

use super::expand::visit;
use super::model::RecurrenceRule;
use super::read::{duration_seconds, start_of};
use super::series::current_rules;
use super::time::When;
use super::tree::{Node, Prop};

pub type Window = (i64, i64);

pub struct Series {
    base: Option<Base>,
    moved: BTreeMap<i64, Window>,
}

struct Base {
    start: When,
    length: i64,
    rules: Vec<RecurrenceRule>,
    extra: Vec<i64>,
    left_out: BTreeSet<i64>,
}

pub fn touches((start, end): Window, (from, to): Window) -> bool {
    start < to && (end > from || (end == start && start >= from))
}

fn each(prop: &Prop) -> impl Iterator<Item = Result<When>> + '_ {
    let params: Vec<(&str, &str)> = prop
        .params
        .iter()
        .filter(|(name, value)| !(name == "VALUE" && value == "PERIOD"))
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    prop.value.split(',').map(move |value| {
        let start = value.split('/').next().unwrap_or(value);
        When::parse(&Prop::new(&prop.name, &params, start))
    })
}

fn instants(node: &Node, name: &str) -> Result<Vec<i64>> {
    node.all(name)
        .flat_map(each)
        .map(|when| Ok(when?.instant()))
        .collect()
}

fn length_of(node: &Node, start: &When) -> i64 {
    let due = node.get("DUE").and_then(|due| When::parse(due).ok());
    match due {
        Some(due) => (due.instant() - start.instant()).max(0),
        None => duration_seconds(node, start),
    }
}

fn local(seconds: i64) -> NaiveDateTime {
    DateTime::from_timestamp(seconds, 0)
        .unwrap_or_default()
        .naive_utc()
}

impl Base {
    fn of(node: &Node) -> Result<Option<Self>> {
        if node.get("DTSTART").is_none() {
            return Ok(None);
        }
        let start = start_of(node)?;
        Ok(Some(Self {
            length: length_of(node, &start),
            rules: current_rules(node)?,
            extra: instants(node, "RDATE")?,
            left_out: instants(node, "EXDATE")?.into_iter().collect(),
            start,
        }))
    }

    fn starts(&self, window: Option<Window>, most: usize) -> BTreeSet<i64> {
        let mut found: BTreeSet<i64> = self.extra.iter().copied().collect();
        if self.rules.is_empty() {
            found.insert(self.start.instant());
        }
        let day = Duration::days(1);
        let from = window.and_then(|(from, _)| {
            let from = from.saturating_sub(self.length);
            local(from).checked_sub_signed(day)
        });
        let end = window.and_then(|(_, to)| local(to).checked_add_signed(day));
        for rule in &self.rules {
            let mut left = most;
            visit(rule, self.start.local(), from, &mut |at| {
                if end.is_some_and(|end| at > end) || left == 0 {
                    return false;
                }
                let is_near = from.is_none_or(|from| at >= from);
                left -= usize::from(is_near);
                if is_near {
                    found.insert(self.start.with_local(at).instant());
                }
                true
            });
        }
        found.retain(|at| !self.left_out.contains(at));
        found
    }
}

impl Series {
    pub fn of(root: &Node, kind: &str) -> Result<Self> {
        let mut series = Self {
            base: None,
            moved: BTreeMap::new(),
        };
        for node in root.nodes().filter(|node| node.name == kind) {
            let own = Base::of(node)?;
            let Some(place) = node.get("RECURRENCE-ID") else {
                series.base = own;
                continue;
            };
            if let Some(own) = own {
                let start = own.start.instant();
                let window = (start, start.saturating_add(own.length));
                series.moved.insert(When::parse(place)?.instant(), window);
            }
        }
        Ok(series)
    }

    pub fn repeats(&self) -> bool {
        let repeats = |base: &Base| !base.rules.is_empty() || !base.extra.is_empty();
        let singles = self.moved.len() + usize::from(self.base.is_some());
        singles > 1 || self.base.as_ref().is_some_and(repeats)
    }

    fn all(&self, window: Option<Window>, most: usize) -> Vec<Window> {
        let mut found: Vec<Window> = self.moved.values().copied().collect();
        if let Some(base) = &self.base {
            let starts = base.starts(window, most).into_iter();
            found.extend(
                starts
                    .filter(|start| !self.moved.contains_key(start))
                    .map(|start| (start, start.saturating_add(base.length))),
            );
        }
        found.sort_unstable();
        found
    }

    pub fn first(&self, most: usize) -> Vec<Window> {
        self.all(None, most)
    }

    pub fn between(&self, window: Window, most: usize) -> Vec<Window> {
        let mut found = self.all(Some(window), most);
        found.retain(|span| touches(*span, window));
        found.truncate(most);
        found
    }
}
