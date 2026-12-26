use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::document::children;

const MOST_SHOWN: usize = 60;
const MOST_CHANGES: usize = 12;
const BOX: &str = "box";
const IMAGE: &str = "image";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Look {
    what: String,
    text: String,
    detail: String,
}

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LookChange {
    pub change: String,
    pub what: String,
    pub text: String,
}

impl Look {
    fn new(what: &str, text: &str, detail: String) -> Self {
        Self {
            what: what.to_owned(),
            text: text.to_owned(),
            detail,
        }
    }

    pub fn boxed(kind: &Value) -> Self {
        Self::new(BOX, "", kind.to_string())
    }

    pub fn picture(&self) -> Option<&str> {
        (self.what == IMAGE).then_some(self.detail.as_str())
    }

    fn is_same_place(&self, other: &Self) -> bool {
        self.what == other.what && self.text == other.text
    }

    fn told(&self, change: &str) -> LookChange {
        LookChange {
            change: change.to_owned(),
            what: self.what.clone(),
            text: self.text.trim().chars().take(MOST_SHOWN).collect(),
        }
    }
}

pub fn of(block: &Value) -> Vec<Look> {
    let mut out = Vec::new();
    let attrs = &block["attrs"];
    if block["type"] == "heading" {
        out.push(Look::new("heading", "", attrs["level"].to_string()));
    }
    if attrs["list"].is_object() {
        let list = &attrs["list"];
        let detail = format!("{} {}", list["kind"], list["level"]);
        out.push(Look::new("list", "", detail));
    }
    inline(block, &mut out);
    out
}

fn inline(node: &Value, out: &mut Vec<Look>) {
    let mut running: Vec<Look> = Vec::new();
    for child in children(node) {
        let text = child["text"].as_str().unwrap_or_default();
        let marks = child["marks"].as_array().into_iter().flatten();
        let found: Vec<Look> = marks
            .map(|mark| {
                let kind = mark["type"].as_str().unwrap_or_default();
                let detail = mark["attrs"]["href"].as_str().unwrap_or_default();
                Look::new(kind, text, detail.to_owned())
            })
            .collect();
        let goes_on = |run: &Look, one: &Look| run.what == one.what && run.detail == one.detail;
        let (kept, ended): (Vec<Look>, Vec<Look>) = running
            .into_iter()
            .partition(|run| found.iter().any(|one| goes_on(run, one)));
        out.extend(ended);
        running = kept;
        for one in found {
            match running.iter_mut().find(|run| goes_on(run, &one)) {
                Some(run) => run.text.push_str(text),
                None => running.push(one),
            }
        }
        if child["type"] == IMAGE {
            let attrs = &child["attrs"];
            let name = attrs["alt"].as_str().unwrap_or_default();
            let source = attrs["src"].as_str().unwrap_or_default();
            out.push(Look::new(IMAGE, name, source.to_owned()));
        } else {
            inline(child, out);
        }
    }
    out.extend(running);
}

pub fn changes((before, old): (&str, &[Look]), (after, new): (&str, &[Look])) -> Vec<LookChange> {
    let mut lost: Vec<&Look> = old.iter().filter(|look| !new.contains(look)).collect();
    let mut out = Vec::new();
    for look in new.iter().filter(|look| !old.contains(look)) {
        if let Some(at) = lost.iter().position(|one| one.is_same_place(look)) {
            lost.remove(at);
            out.push(look.told("other"));
        } else if look.what == IMAGE || before.contains(&look.text) {
            out.push(look.told("gained"));
        }
    }
    let gone = lost
        .into_iter()
        .filter(|look| look.what == IMAGE || after.contains(&look.text));
    out.extend(gone.map(|look| look.told("lost")));
    out.truncate(MOST_CHANGES);
    out
}

pub fn pictures(looks: &[Look], change: &str) -> Vec<LookChange> {
    let shown = looks.iter().filter(|look| look.what == IMAGE);
    shown.map(|look| look.told(change)).collect()
}
