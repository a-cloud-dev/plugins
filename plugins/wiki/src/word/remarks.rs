use std::collections::BTreeMap;

use super::xml::{Step, each, local, value};

const MOST: usize = 1000;
const DEEPEST: usize = 50;

#[derive(Default)]
pub struct Remark {
    id: String,
    place: String,
    pub person: String,
    pub day: String,
    pub lines: Vec<String>,
    pub quote: String,
    pub parent: Option<usize>,
    pub is_resolved: bool,
}

pub fn read(text: &str, threads: &str, quotes: &BTreeMap<String, String>) -> Vec<Remark> {
    let mut found = said(text);
    found.retain(|one| !one.lines.is_empty());
    found.truncate(MOST);
    for one in &mut found {
        one.quote = quotes.get(&one.id).cloned().unwrap_or_default();
    }
    joined(&mut found, threads);
    found
}

fn said(text: &str) -> Vec<Remark> {
    let mut found: Vec<Remark> = Vec::new();
    let mut is_text = false;
    let mut line = String::new();
    each(text, |step| match step {
        Step::Opens(tag) => match local(tag.name().as_ref()) {
            "comment" => {
                let told = |name: &str| value(tag, name).unwrap_or_default();
                found.push(Remark {
                    id: told("id"),
                    person: told("author"),
                    day: told("date"),
                    ..Remark::default()
                });
            }
            "p" => {
                line.clear();
                if let Some(one) = found.last_mut() {
                    one.place = value(tag, "paraId").unwrap_or_default();
                }
            }
            "t" => is_text = true,
            "br" | "tab" => line.push(' '),
            _ => {}
        },
        Step::Closes("t") => is_text = false,
        Step::Closes("p") => {
            if let Some(one) = found.last_mut().filter(|_| !line.trim().is_empty()) {
                one.lines.push(line.trim().to_owned());
            }
        }
        Step::Says(text) if is_text => line.push_str(text),
        _ => {}
    });
    found
}

fn joined(found: &mut [Remark], threads: &str) {
    let mut above: BTreeMap<String, String> = BTreeMap::new();
    let mut done: Vec<String> = Vec::new();
    each(threads, |step| {
        if let Step::Opens(tag) = step
            && let Some(place) = value(tag, "paraId")
        {
            if value(tag, "done").as_deref() == Some("1") {
                done.push(place.clone());
            }
            if let Some(parent) = value(tag, "paraIdParent") {
                above.insert(place, parent);
            }
        }
    });
    let places: Vec<String> = found.iter().map(|one| one.place.clone()).collect();
    for (at, one) in found.iter_mut().enumerate() {
        let mut top = &one.place;
        for _ in 0..DEEPEST {
            top = above.get(top).unwrap_or(top);
        }
        let first = places.iter().position(|place| place == top);
        one.parent = first.filter(|first| *first < at && !top.is_empty());
        one.is_resolved = done.contains(&one.place);
    }
}
