mod limits;

use std::borrow::Cow;
use std::collections::BTreeMap;

use acloud::prelude::*;

pub use limits::{END, OTHER, check_head, check_items, is_colour};

#[data]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    Short,
    Long,
    One,
    Many,
    Drop,
    Scale,
    Stars,
    Grid,
    Number,
    Date,
    Time,
    Address,
    File,
    Text,
    Picture,
    Section,
}

impl Kind {
    pub fn is_asked(self) -> bool {
        !matches!(self, Self::Text | Self::Picture | Self::Section)
    }

    pub fn has_options(self) -> bool {
        matches!(self, Self::One | Self::Many | Self::Drop)
    }
}

#[data]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Choice {
    pub id: String,
    pub text: String,
    pub places: Option<u32>,
    pub goto: String,
}

#[data]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Line {
    pub id: String,
    pub text: String,
}

#[data]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Check {
    pub low: String,
    pub high: String,
    pub whole: bool,
    pub like: String,
    pub mask: String,
    pub words: String,
}

#[data]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct When {
    pub item: String,
    pub any: Vec<String>,
}

#[data]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Item {
    pub id: String,
    pub kind: Kind,
    pub title: String,
    pub hint: String,
    pub needed: bool,
    pub options: Vec<Choice>,
    pub other: bool,
    pub mixed: bool,
    pub rows: Vec<Line>,
    pub many: bool,
    pub low: u32,
    pub high: u32,
    pub low_words: String,
    pub high_words: String,
    pub check: Check,
    pub when: When,
    pub next: String,
    pub points: u32,
    pub right: Vec<String>,
    pub praise: String,
    pub correction: String,
    pub picture: Option<Id>,
}

#[data]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Paper {
    pub items: Vec<Item>,
}

#[data]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Head {
    pub title: String,
    pub intro: String,
    pub colour: String,
    pub picture: Option<Id>,
    pub position: u32,
    pub logo: Option<Id>,
}

#[data]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Retired {
    pub items: Vec<Item>,
    pub options: BTreeMap<String, String>,
    pub rows: BTreeMap<String, String>,
}

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
#[serde(default)]
pub struct Rules {
    pub names: bool,
    pub once: bool,
    pub change: bool,
    pub from: Option<Timestamp>,
    pub until: Option<Timestamp>,
    pub most: Option<u32>,
    pub closed: String,
    pub thanks: String,
    pub progress: bool,
    pub quiz: bool,
    pub marks_now: bool,
    pub approval: bool,
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            names: true,
            once: false,
            change: false,
            from: None,
            until: None,
            most: None,
            closed: String::new(),
            thanks: String::new(),
            progress: true,
            quiz: false,
            marks_now: true,
            approval: false,
        }
    }
}

impl Paper {
    pub fn find(&self, id: &str) -> Option<&Item> {
        self.items.iter().find(|item| item.id == id)
    }
}

fn gone<'a>(held: &'a BTreeMap<String, String>, item: &str) -> Vec<(&'a str, &'a str)> {
    let part = |(key, text): (&'a String, &'a String)| {
        let id = key.strip_prefix(item)?.strip_prefix('.')?;
        Some((id, text.as_str()))
    };
    held.iter().filter_map(part).collect()
}

impl Retired {
    pub fn whole<'a>(&self, item: &'a Item) -> Cow<'a, Item> {
        let mut options = gone(&self.options, &item.id);
        options.retain(|(id, _)| item.option_text(id).is_none());
        let mut rows = gone(&self.rows, &item.id);
        rows.retain(|(id, _)| item.rows.iter().all(|row| row.id != *id));
        if options.is_empty() && rows.is_empty() {
            return Cow::Borrowed(item);
        }
        let mut item = item.clone();
        item.options
            .extend(options.into_iter().map(|(id, text)| Choice {
                id: id.to_owned(),
                text: text.to_owned(),
                ..Choice::default()
            }));
        item.rows.extend(rows.into_iter().map(|(id, text)| Line {
            id: id.to_owned(),
            text: text.to_owned(),
        }));
        Cow::Owned(item)
    }
}

impl Item {
    pub fn has_choice(&self) -> bool {
        match self.kind {
            Kind::One | Kind::Many | Kind::Drop => self.other || !self.options.is_empty(),
            Kind::Grid => !self.options.is_empty() && !self.rows.is_empty(),
            _ => true,
        }
    }

    pub fn option_text(&self, id: &str) -> Option<&str> {
        let found = self.options.iter().find(|option| option.id == id)?;
        Some(&found.text)
    }
}
