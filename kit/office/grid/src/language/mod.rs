mod dates;
mod formula;
mod help;
mod values;

use std::collections::HashMap;
use std::sync::OnceLock;

use serde_json::Value as Json;

pub(crate) use help::lists;
pub use values::Shown;

const NAMES: &str = include_str!("de.txt");
const ERRORS: &[(&str, &str)] = &[
    ("#N/A", "#NV"),
    ("#VALUE!", "#WERT!"),
    ("#REF!", "#BEZUG!"),
    ("#NUM!", "#ZAHL!"),
    ("#SPILL!", "#ÜBERLAUF!"),
    ("#CALC!", "#KALK!"),
    ("#FIELD!", "#FELD!"),
    ("#BLOCKED!", "#BLOCKIERT!"),
    ("#UNKNOWN!", "#UNBEKANNT!"),
];
const FORMULAS: &[&str] = &[
    "refersTo", "formula", "formula1", "formula2", "criteria", "value", "value2",
];
const TYPED: &[&str] = &["input"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    English,
    German,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Way {
    In,
    Out,
}

struct Names {
    german: HashMap<&'static str, &'static str>,
    english: HashMap<&'static str, &'static str>,
}

fn names() -> &'static Names {
    static HELD: OnceLock<Names> = OnceLock::new();
    HELD.get_or_init(|| {
        let pairs = || NAMES.lines().filter_map(|line| line.split_once(' '));
        Names {
            german: pairs().collect(),
            english: pairs().map(|(en, de)| (de, en)).collect(),
        }
    })
}

pub(crate) fn name(word: &str, way: Way) -> Option<&'static str> {
    let upper = word.to_uppercase();
    match way {
        Way::Out => names().german.get(upper.as_str()).copied(),
        Way::In => names().english.get(upper.as_str()).copied(),
    }
}

pub(crate) fn error_at(rest: &str, way: Way) -> Option<(usize, &'static str)> {
    ERRORS.iter().find_map(|(english, german)| {
        let (from, to) = match way {
            Way::Out => (*english, *german),
            Way::In => (*german, *english),
        };
        let start = rest.get(..from.len())?;
        (start.to_uppercase() == from).then_some((from.len(), to))
    })
}

fn between(one: &str, other: &str) -> usize {
    let other: Vec<char> = other.chars().collect();
    let mut line: Vec<usize> = (0..=other.len()).collect();
    for (row, sign) in one.chars().enumerate() {
        let mut before = std::mem::replace(&mut line[0], row + 1);
        for (col, held) in other.iter().enumerate() {
            let changed = before + usize::from(sign != *held);
            before = line[col + 1];
            line[col + 1] = changed.min(line[col] + 1).min(before + 1);
        }
    }
    line[other.len()]
}

const FARTHEST: usize = 2;

impl Language {
    pub fn from_tag(tag: &str) -> Self {
        if tag.starts_with("de") {
            Self::German
        } else {
            Self::English
        }
    }

    pub fn function(self, english: &str) -> &str {
        match self {
            Self::English => english,
            Self::German => name(english, Way::Out).unwrap_or(english),
        }
    }

    pub fn closest(self, wrong: &str) -> Option<&'static str> {
        let known = match self {
            Self::English => &names().german,
            Self::German => &names().english,
        };
        let most = (wrong.chars().count() / 3).min(FARTHEST);
        known
            .keys()
            .map(|name| (between(wrong, name), *name))
            .filter(|(far, _)| *far <= most)
            .min()
            .map(|(_, name)| name)
    }

    pub fn formula_in(self, text: &str) -> String {
        match self {
            Self::English => text.to_string(),
            Self::German => formula::translate(text, Way::In),
        }
    }

    pub fn formula_out(self, text: &str) -> String {
        match self {
            Self::English => text.to_string(),
            Self::German => formula::translate(text, Way::Out),
        }
    }

    pub fn typed(self, text: &str) -> String {
        match self {
            Self::English => text.to_string(),
            Self::German => values::typed(text),
        }
    }

    pub fn edited(self, text: &str) -> String {
        match self {
            Self::English => text.to_string(),
            Self::German => values::edited(text),
        }
    }

    pub fn params(self, params: &Json) -> Json {
        if self == Self::English {
            return params.clone();
        }
        let mut params = params.clone();
        if let Some(fields) = params.as_object_mut() {
            for (key, value) in fields {
                let Some(text) = value.as_str() else { continue };
                if TYPED.contains(&key.as_str()) {
                    *value = Json::from(self.typed(text));
                } else if FORMULAS.contains(&key.as_str()) && text.starts_with('=') {
                    *value = Json::from(self.formula_in(text));
                }
            }
        }
        params
    }

    pub fn answer(self, value: &mut Json) {
        if self == Self::English {
            return;
        }
        match value {
            Json::Array(items) => items.iter_mut().for_each(|item| self.answer(item)),
            Json::Object(fields) => {
                for (key, field) in fields {
                    let formula = field
                        .as_str()
                        .filter(|text| text.starts_with('=') && FORMULAS.contains(&key.as_str()));
                    match formula.map(|text| self.formula_out(text)) {
                        Some(text) => *field = Json::from(text),
                        None => self.answer(field),
                    }
                }
            }
            _ => {}
        }
    }
}
