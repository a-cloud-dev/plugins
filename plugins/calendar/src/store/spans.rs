use crate::ical::spans::Series;
use crate::ical::tree::parse;

const MOST_AT_ONCE: usize = 1_000;
const KINDS: [&str; 3] = ["VEVENT", "VTODO", "VJOURNAL"];

pub fn between(data: &str, from: i64, to: i64) -> Vec<(i64, i64)> {
    let Ok(root) = parse(data) else {
        return Vec::new();
    };
    KINDS
        .iter()
        .filter_map(|kind| Series::of(&root, kind).ok())
        .flat_map(|series| series.between((from, to), MOST_AT_ONCE))
        .collect()
}
