use super::fault::{Fault, Outcome};
use crate::ical::spans::Series;
use crate::ical::tree::{Node, Prop, parse};
use crate::plain::plain;

pub const ALWAYS: i64 = i64::MAX;
pub const NEVER_BEGAN: i64 = i64::MIN;
const KINDS: [&str; 3] = ["VEVENT", "VTODO", "VJOURNAL"];
const EXPANDED: usize = 2048;
const LONGEST_TITLE: usize = 200;
const LONGEST_UID: usize = 1000;
const MOST_LETTERS: usize = 8_000;
const TOLD: [&str; 3] = ["SUMMARY", "LOCATION", "DESCRIPTION"];
const PEOPLE: [&str; 2] = ["ORGANIZER", "ATTENDEE"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Facts {
    pub uid: String,
    pub kind: &'static str,
    pub class: &'static str,
    pub title: String,
    pub starts: i64,
    pub ends: i64,
    pub repeats: bool,
    pub floats: bool,
    pub words: String,
}

fn invalid(reason: &str) -> Fault {
    Fault::Invalid(format!("calendar-data: {reason}"))
}

fn kind_of(node: &Node) -> Option<&'static str> {
    KINDS.into_iter().find(|kind| *kind == node.name)
}

fn mains(root: &Node) -> impl Iterator<Item = &Node> {
    root.nodes().filter(|node| kind_of(node).is_some())
}

fn uid(node: &Node) -> Option<&str> {
    node.get("UID").map(|prop| prop.value.trim())
}

fn identity(root: &Node) -> Outcome<(String, &'static str)> {
    let first = mains(root)
        .next()
        .ok_or_else(|| invalid("there is no event, task or journal"))?;
    let own = uid(first)
        .filter(|uid| !uid.is_empty() && uid.len() <= LONGEST_UID)
        .ok_or_else(|| invalid("the UID is missing or too long"))?;
    let kind = kind_of(first);
    let is_one = mains(root).all(|other| kind_of(other) == kind && uid(other) == Some(own));
    match kind {
        Some(kind) if is_one => Ok((own.to_owned(), kind)),
        _ => Err(invalid("all components must share one type and one UID")),
    }
}

fn class_of(root: &Node) -> &'static str {
    let written = mains(root)
        .find_map(|node| node.get("CLASS"))
        .map(|prop| prop.value.trim().to_ascii_uppercase());
    match written.as_deref() {
        Some("PRIVATE") => "PRIVATE",
        Some("CONFIDENTIAL") => "CONFIDENTIAL",
        _ => "PUBLIC",
    }
}

fn floats(root: &Node) -> bool {
    let start = mains(root).next().and_then(|node| node.get("DTSTART"));
    start.is_some_and(|prop| prop.param("TZID").is_none() && !prop.value.trim().ends_with('Z'))
}

fn title(root: &Node) -> String {
    mains(root)
        .find(|node| node.get("RECURRENCE-ID").is_none())
        .or_else(|| mains(root).next())
        .and_then(|node| node.text("SUMMARY"))
        .map(|text| text.chars().take(LONGEST_TITLE).collect())
        .unwrap_or_default()
}

fn named(prop: &Prop) -> String {
    let address = prop.value.trim();
    let is_mail = address
        .get(..7)
        .is_some_and(|start| start.eq_ignore_ascii_case("mailto:"));
    let address = if is_mail { &address[7..] } else { "" };
    let said = [prop.param("CN"), prop.param("EMAIL"), Some(address)];
    said.into_iter().flatten().collect::<Vec<_>>().join(" ")
}

fn words(root: &Node) -> String {
    let mut lines = vec![String::new()];
    for node in mains(root) {
        let told = TOLD.iter().filter_map(|name| node.text(name));
        let people = PEOPLE.iter().flat_map(|name| node.all(name)).map(named);
        for line in told.chain(people).map(|line| plain(&line)) {
            if !lines.contains(&line) {
                lines.push(line);
            }
        }
    }
    lines.push(String::new());
    lines.join("\n").chars().take(MOST_LETTERS).collect()
}

pub fn read(data: &str) -> Outcome<Facts> {
    let root = parse(data).map_err(|error| invalid(&error.to_string()))?;
    let (uid, kind) = identity(&root)?;
    let series = Series::of(&root, kind)?;
    let spans = series.first(EXPANDED);
    let repeats = series.repeats();
    let is_cut = repeats && spans.len() >= EXPANDED;
    let ends = spans.iter().map(|(_, end)| *end).max();
    Ok(Facts {
        uid,
        kind,
        class: class_of(&root),
        title: title(&root),
        starts: spans.first().map_or(NEVER_BEGAN, |(start, _)| *start),
        ends: ends.filter(|_| !is_cut).unwrap_or(ALWAYS),
        repeats,
        floats: floats(&root),
        words: words(&root),
    })
}
