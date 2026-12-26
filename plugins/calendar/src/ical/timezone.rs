use std::collections::BTreeSet;

use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveDateTime, Offset, TimeZone};
use chrono_tz::{OffsetComponents, OffsetName, Tz};

use super::tree::{Item, Node, Prop};
use super::zones::zone;

const ALWAYS: &str = "19700101T000000";
const LISTED_YEARS: i32 = 10;
const STEP: i64 = 5 * 86_400;
const WEEKDAYS: [&str; 7] = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"];

pub(super) struct Turn {
    local: NaiveDateTime,
    before: i32,
    after: i32,
    name: String,
    is_summer: bool,
}

pub(super) fn offset_at(tz: Tz, instant: i64) -> i32 {
    let utc = DateTime::from_timestamp(instant, 0).unwrap_or_default();
    tz.offset_from_utc_datetime(&utc.naive_utc())
        .fix()
        .local_minus_utc()
}

fn turn(tz: Tz, mut low: i64, mut high: i64) -> Turn {
    let before = offset_at(tz, low);
    while high - low > 1 {
        let middle = low + (high - low) / 2;
        if offset_at(tz, middle) == before {
            low = middle;
        } else {
            high = middle;
        }
    }
    let utc = DateTime::from_timestamp(high, 0)
        .unwrap_or_default()
        .naive_utc();
    let offset = tz.offset_from_utc_datetime(&utc);
    Turn {
        local: utc + Duration::seconds(before.into()),
        before,
        after: offset.fix().local_minus_utc(),
        name: offset.abbreviation().unwrap_or_default().to_owned(),
        is_summer: !offset.dst_offset().is_zero(),
    }
}

pub(super) fn turns(tz: Tz, year: i32) -> Vec<Turn> {
    let midnight = |year| {
        NaiveDate::from_ymd_opt(year, 1, 1)
            .and_then(|day| day.and_hms_opt(0, 0, 0))
            .unwrap_or_default()
            .and_utc()
            .timestamp()
    };
    let end = midnight(year + 1);
    let mut found = Vec::new();
    let mut from = midnight(year);
    while from < end {
        let to = end.min(from + STEP);
        if offset_at(tz, from) != offset_at(tz, to) {
            found.push(turn(tz, from, to));
        }
        from = to;
    }
    found
}

fn is_last(day: NaiveDate) -> bool {
    (day + Duration::days(7)).month() != day.month()
}

fn yearly(one: &Turn, next: &Turn) -> Option<String> {
    let (a, b) = (one.local.date(), next.local.date());
    let is_same = a.month() == b.month()
        && a.weekday() == b.weekday()
        && one.local.time() == next.local.time()
        && one.after == next.after;
    let week = |day: NaiveDate| (day.day() - 1) / 7 + 1;
    let place = if is_last(a) && is_last(b) {
        "-1".to_owned()
    } else if week(a) == week(b) {
        week(a).to_string()
    } else {
        return None;
    };
    let weekday = WEEKDAYS[a.weekday().num_days_from_monday() as usize];
    is_same.then(|| format!("FREQ=YEARLY;BYMONTH={};BYDAY={place}{weekday}", a.month()))
}

fn offset_text(seconds: i32) -> String {
    let sign = if seconds < 0 { '-' } else { '+' };
    let minutes = seconds.abs() / 60;
    format!("{sign}{:02}{:02}", minutes / 60, minutes % 60)
}

fn part(turn: &Turn, start: &str, rule: Option<&str>) -> Item {
    let mut node = Node::new(if turn.is_summer {
        "DAYLIGHT"
    } else {
        "STANDARD"
    });
    node.push(Prop::new("DTSTART", &[], start));
    node.push(Prop::new("TZOFFSETFROM", &[], &offset_text(turn.before)));
    node.push(Prop::new("TZOFFSETTO", &[], &offset_text(turn.after)));
    node.push(Prop::new("TZNAME", &[], &turn.name));
    if let Some(rule) = rule {
        node.push(Prop::new("RRULE", &[], rule));
    }
    Item::Node(node)
}

fn steady(tz: Tz, year: i32) -> Item {
    let noon = NaiveDate::from_ymd_opt(year, 1, 1).unwrap_or_default();
    let offset = tz.offset_from_utc_datetime(&noon.and_hms_opt(12, 0, 0).unwrap_or_default());
    let seconds = offset.fix().local_minus_utc();
    let same = Turn {
        local: NaiveDateTime::default(),
        before: seconds,
        after: seconds,
        name: offset.abbreviation().unwrap_or_default().to_owned(),
        is_summer: false,
    };
    part(&same, ALWAYS, None)
}

pub(super) fn describe(name: &str, tz: Tz, year: i32) -> Node {
    let mut node = Node::new("VTIMEZONE");
    node.push(Prop::new("TZID", &[], name));
    let start = |turn: &Turn| turn.local.format("%Y%m%dT%H%M%S").to_string();
    let (first, next) = (turns(tz, year - 1), turns(tz, year));
    let rules: Option<Vec<String>> = (first.len() == next.len() && !first.is_empty())
        .then(|| first.iter().zip(&next).map(|(a, b)| yearly(a, b)).collect())
        .flatten();
    if let Some(rules) = rules {
        let parts = first.iter().zip(&rules);
        node.items
            .extend(parts.map(|(turn, rule)| part(turn, &start(turn), Some(rule))));
        return node;
    }
    let all: Vec<Turn> = (year - 1..year + LISTED_YEARS)
        .flat_map(|year| turns(tz, year))
        .collect();
    if all.is_empty() {
        node.items.push(steady(tz, year));
    }
    node.items
        .extend(all.iter().map(|turn| part(turn, &start(turn), None)));
    node
}

fn used(node: &Node, names: &mut BTreeSet<String>) {
    for item in &node.items {
        match item {
            Item::Prop(prop) => names.extend(prop.param("TZID").map(ToOwned::to_owned)),
            Item::Node(child) if child.name != "VTIMEZONE" => used(child, names),
            Item::Node(_) => {}
        }
    }
}

pub(super) fn add_missing(root: &mut Node, year: i32) {
    let mut names = BTreeSet::new();
    used(root, &mut names);
    let zones = root.nodes().filter(|node| node.name == "VTIMEZONE");
    for known in zones.filter_map(|node| node.text("TZID")) {
        names.remove(&known);
    }
    let index = root
        .items
        .iter()
        .position(|item| matches!(item, Item::Node(node) if node.name != "VTIMEZONE"))
        .unwrap_or(root.items.len());
    let fresh = names
        .iter()
        .filter_map(|name| Some(Item::Node(describe(name, zone(name)?, year))));
    let fresh: Vec<Item> = fresh.collect();
    root.items.splice(index..index, fresh);
}
