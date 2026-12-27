use std::collections::HashMap;
use std::sync::OnceLock;

use serde_json::Value as Json;

use super::Language;

const HELP: &str = include_str!("help.de.txt");
const WORDS: &str = include_str!("words.de.txt");
const LISTS: &[&[&str]] = &[
    &["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"],
    &[
        "Montag",
        "Dienstag",
        "Mittwoch",
        "Donnerstag",
        "Freitag",
        "Samstag",
        "Sonntag",
    ],
    &[
        "Jan", "Feb", "Mrz", "Apr", "Mai", "Jun", "Jul", "Aug", "Sep", "Okt", "Nov", "Dez",
    ],
    &[
        "Januar",
        "Februar",
        "März",
        "April",
        "Mai",
        "Juni",
        "Juli",
        "August",
        "September",
        "Oktober",
        "November",
        "Dezember",
    ],
];

struct Help {
    texts: HashMap<&'static str, &'static str>,
    words: HashMap<&'static str, &'static str>,
}

fn help() -> &'static Help {
    static HELD: OnceLock<Help> = OnceLock::new();
    HELD.get_or_init(|| Help {
        texts: HELP
            .lines()
            .filter_map(|line| line.split_once(' '))
            .collect(),
        words: WORDS
            .lines()
            .filter_map(|line| line.split_once(' '))
            .collect(),
    })
}

pub(crate) fn lists() -> impl Iterator<Item = Vec<String>> {
    LISTS
        .iter()
        .map(|list| list.iter().map(ToString::to_string).collect())
}

fn word(name: &str) -> String {
    let stem = name.trim_end_matches(|letter: char| letter.is_ascii_digit());
    match help().words.get(stem) {
        Some(german) => format!("{german}{}", &name[stem.len()..]),
        None => name.to_string(),
    }
}

fn arguments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut name = String::new();
    for letter in text.chars() {
        if letter.is_ascii_alphanumeric() || letter == '_' {
            name.push(letter);
            continue;
        }
        out.push_str(&word(&name));
        name.clear();
        out.push(if letter == ',' { ';' } else { letter });
    }
    out + &word(&name)
}

impl Language {
    pub fn functions(self, value: &mut Json) {
        let Some(items) = value.as_array_mut().filter(|_| self == Self::German) else {
            return;
        };
        for item in items {
            let Some(english) = item["name"].as_str().map(str::to_string) else {
                continue;
            };
            let german = self.function(&english).to_string();
            if let Some(signature) = item["signature"].as_str() {
                let rest = signature.strip_prefix(&english).unwrap_or(signature);
                item["signature"] = Json::from(format!("{german}{}", arguments(rest)));
            }
            if let Some(text) = help().texts.get(english.as_str()) {
                item["description"] = Json::from(*text);
            }
            item["english"] = Json::from(english);
            item["name"] = Json::from(german);
        }
    }
}
