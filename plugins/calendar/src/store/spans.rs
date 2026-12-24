use super::events::Object;
use super::facts::NEVER_BEGAN;
use crate::ical::spans::{Series, touches};
use crate::ical::tree::parse;

const MOST_AT_ONCE: usize = 1_000;
const KINDS: [&str; 3] = ["VEVENT", "VTODO", "VJOURNAL"];

fn only_span(object: &Object) -> Option<(i64, i64)> {
    let head = &object.head;
    (!head.repeats && head.starts != NEVER_BEGAN).then_some((head.starts, head.ends))
}

pub fn between(object: &Object, from: i64, to: i64) -> Vec<(i64, i64)> {
    match only_span(object) {
        Some(span) if touches(span, (from, to)) => vec![span],
        Some(_) => Vec::new(),
        None => read(&object.data, from, to),
    }
}

pub(super) fn read(data: &str, from: i64, to: i64) -> Vec<(i64, i64)> {
    let Ok(root) = parse(data) else {
        return Vec::new();
    };
    KINDS
        .iter()
        .filter_map(|kind| Series::of(&root, kind).ok())
        .flat_map(|series| series.between((from, to), MOST_AT_ONCE))
        .collect()
}
