use super::facts::ALWAYS;
use super::spans;
use crate::ical::parse_duration;
use crate::ical::tree::{Node, parse};

pub const LATE: i64 = 3_600;
const RINGING: [&str; 2] = ["VEVENT", "VTODO"];
const OVER: [&str; 2] = ["CANCELLED", "COMPLETED"];
const MAX_LEAD: i64 = 28 * 86_400;

#[derive(Debug, PartialEq, Eq)]
pub struct Ring {
    pub start: i64,
    pub minutes: i64,
    pub fires: i64,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Schedule {
    pub ringing: Vec<Ring>,
    pub next: Option<i64>,
}

struct Trigger {
    offset: i64,
    is_from_end: bool,
}

fn trigger(alarm: &Node) -> Option<Trigger> {
    let found = alarm.get("TRIGGER")?;
    let offset = parse_duration(found.value.trim())?;
    (-MAX_LEAD..=MAX_LEAD).contains(&offset).then_some(Trigger {
        offset,
        is_from_end: found.param("RELATED") == Some("END"),
    })
}

fn triggers(data: &str) -> Vec<Trigger> {
    let Ok(root) = parse(data) else {
        return Vec::new();
    };
    let events = || {
        root.nodes()
            .filter(|node| RINGING.contains(&node.name.as_str()))
    };
    let series = events().find(|node| node.get("RECURRENCE-ID").is_none());
    let Some(head) = series.or_else(|| events().next()) else {
        return Vec::new();
    };
    if head
        .get("STATUS")
        .is_some_and(|prop| OVER.contains(&prop.value.trim().to_ascii_uppercase().as_str()))
    {
        return Vec::new();
    }
    head.nodes()
        .filter(|child| child.name == "VALARM")
        .filter_map(trigger)
        .collect()
}

pub fn schedule(data: &str, since: i64, now: i64) -> Schedule {
    let since = since.max(now - LATE);
    let triggers = triggers(data);
    let mut answer = Schedule::default();
    if triggers.is_empty() {
        return answer;
    }
    let spans = spans::read(data, since - MAX_LEAD, now + 2 * MAX_LEAD);
    for trigger in &triggers {
        for (start, end) in &spans {
            let anchor = if trigger.is_from_end { *end } else { *start };
            let fires = anchor + trigger.offset;
            if fires > now {
                answer.next = Some(answer.next.map_or(fires, |next| next.min(fires)));
            } else if fires >= since {
                answer.ringing.push(Ring {
                    start: *start,
                    minutes: -trigger.offset / 60,
                    fires,
                });
            }
        }
    }
    answer
}

pub fn next(data: &str, ends: i64, now: i64) -> i64 {
    if !data.contains("VALARM") || triggers(data).is_empty() {
        return ALWAYS;
    }
    match schedule(data, now, now).next {
        Some(at) => at.min(now + MAX_LEAD),
        None if ends >= now - LATE => now + MAX_LEAD,
        None => ALWAYS,
    }
}
