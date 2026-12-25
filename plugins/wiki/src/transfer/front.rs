use acloud::serde_json::{Value, from_value};

use crate::reader;
use crate::shortcuts::PlacedLink;
use crate::webpage::{self, Read as WebRead};

struct Front {
    emoji: String,
    posted: String,
    shortcut: Option<i32>,
    links: Vec<PlacedLink>,
    restricted: Vec<String>,
    labels: Vec<String>,
    files: Vec<String>,
}

fn front(text: &str) -> Front {
    let head = text
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---"))
        .map_or("", |(head, _)| head);
    let get = |name: &str| {
        let line = head.lines().find_map(|line| line.strip_prefix(name));
        line.and_then(|raw| acloud::serde_json::from_str::<Value>(raw.trim()).ok())
    };
    let list = |name: &str| {
        let found = get(name).and_then(|found| from_value(found).ok());
        found.unwrap_or_default()
    };
    let word = |name: &str| {
        let found = get(name).and_then(|found| found.as_str().map(str::to_owned));
        found.unwrap_or_default()
    };
    Front {
        emoji: word("emoji:"),
        posted: word("posted:"),
        shortcut: get("shortcut:").and_then(|found| from_value(found).ok()),
        links: get("links:")
            .and_then(|found| from_value(found).ok())
            .unwrap_or_default(),
        restricted: list("restricted:"),
        labels: list("labels:"),
        files: list("files:"),
    }
}

pub fn read_text(form: &str, text: &str) -> WebRead {
    if form != "markdown" {
        return webpage::read(text);
    }
    let front = front(text);
    WebRead {
        blocks: reader::read(text),
        emoji: front.emoji,
        posted: front.posted,
        shortcut: front.shortcut,
        links: front.links,
        restricted: front.restricted,
        labels: front.labels,
        files: front
            .files
            .into_iter()
            .map(|path| (path, String::new()))
            .collect(),
        ..WebRead::default()
    }
}
