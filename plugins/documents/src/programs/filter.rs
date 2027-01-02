use acloud::prelude::*;
use serde::Serialize;

use super::asked::{Asked, is_on, numbers};
use super::labels::Labels;
use crate::folded::folded;
use crate::search::{Search, alike, plain};
use crate::shelf::Group;

#[derive(Default, Serialize)]
pub struct Filter {
    #[serde(skip_serializing_if = "Option::is_none")]
    marks: Option<Vec<i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    senders: Option<Vec<i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    kinds: Option<Vec<i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    all_tags: Option<Vec<i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    any_tags: Option<Vec<i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    has_sender: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    has_kind: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    is_tagged: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    is_open: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    numbers: Option<Vec<i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    is_numbered: Option<bool>,
    least: Option<i64>,
    most: Option<i64>,
    not_senders: Vec<i64>,
    not_kinds: Vec<i64>,
    no_tags: Vec<i64>,
    titles: Vec<String>,
    after: Vec<(String, String)>,
    before: Vec<(String, String)>,
    parts: Vec<(String, String)>,
    is_empty: bool,
    #[serde(skip)]
    words: Vec<String>,
    #[serde(skip)]
    pub search: Search,
}

fn moment(value: &str) -> String {
    value.chars().take(19).collect()
}

fn whole(value: &str) -> String {
    format!("{}~", moment(value))
}

fn like(person: &str, value: &str) -> Result<Vec<i64>> {
    match numbers(value).as_slice() {
        [mark] => alike::marks(person, *mark),
        _ => Ok(vec![-1]),
    }
}

impl Filter {
    pub fn of(person: &str, asked: &Asked, labels: &Labels) -> Result<Self> {
        let mut filter = Self::default();
        for (name, value) in asked.pairs().filter(|(_, value)| !value.is_empty()) {
            filter.add_words(name, value);
            filter.add_labels(name, value, labels);
            filter.add_number(name, value);
            filter.add_time(name, value);
            filter.add_unknown(name, value)?;
            if name == "more_like_id" {
                filter.marks = Some(like(person, value)?);
            }
        }
        let asks = |name: &str| ["query", "text", "title_content", "search"].contains(&name);
        let texts = asked.pairs().filter(|(name, _)| asks(name));
        let texts: Vec<String> = texts.map(|(_, text)| text.replace('*', "")).collect();
        let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
        filter.search = Search::of_all(person, &texts, &filter.words)?;
        Ok(filter)
    }

    fn add_words(&mut self, name: &str, value: &str) {
        match name {
            "title__icontains" => self.titles.push(folded(value.trim())),
            "title_search" => self.titles.extend(plain(value)),
            "content__icontains" => self.words.push(folded(value.trim())),
            _ => {}
        }
    }

    fn add_labels(&mut self, name: &str, value: &str, labels: &Labels) {
        let of = |group: Group| -> Vec<i64> {
            let marks = numbers(value).into_iter();
            marks
                .map(|mark| labels.id(group, mark).unwrap_or(-1))
                .collect()
        };
        let has = is_on(value).map(|is_null| !is_null);
        match name {
            "id" | "id__in" => self.marks = Some(numbers(value)),
            "correspondent__id" | "correspondent__id__in" => self.senders = Some(of(Group::Sender)),
            "correspondent__id__none" => self.not_senders = of(Group::Sender),
            "correspondent__isnull" => self.has_sender = has,
            "document_type__id" | "document_type__id__in" => self.kinds = Some(of(Group::Kind)),
            "document_type__id__none" => self.not_kinds = of(Group::Kind),
            "document_type__isnull" => self.has_kind = has,
            "tags__id" | "tags__id__all" => self.all_tags = Some(of(Group::Tag)),
            "tags__id__in" => self.any_tags = Some(of(Group::Tag)),
            "tags__id__none" => self.no_tags = of(Group::Tag),
            "is_tagged" => self.is_tagged = is_on(value),
            "is_in_inbox" => self.is_open = is_on(value),
            _ => {}
        }
    }

    fn add_number(&mut self, name: &str, value: &str) {
        let Some(way) = name.strip_prefix("archive_serial_number") else {
            return;
        };
        let one = numbers(value).first().copied().unwrap_or(-1);
        match way {
            "" | "__in" => self.numbers = Some(numbers(value)),
            "__isnull" => self.is_numbered = is_on(value).map(|is_null| !is_null),
            "__gt" => self.least = Some(one.saturating_add(1)),
            "__gte" => self.least = Some(one),
            "__lt" => self.most = Some(one.saturating_sub(1)),
            "__lte" => self.most = Some(one),
            _ => {}
        }
    }

    fn add_time(&mut self, name: &str, value: &str) {
        let mut parts = name.split("__");
        let field = match parts.next() {
            Some(field @ ("created" | "added" | "modified")) => field.to_owned(),
            _ => return,
        };
        match parts.last().unwrap_or_default() {
            "gt" => self.after.push((field, whole(value))),
            "gte" => self.after.push((field, moment(value))),
            "lt" => self.before.push((field, moment(value))),
            "lte" => self.before.push((field, whole(value))),
            "year" => self.parts.push((field, format!("{value:0>4}-__-__%"))),
            "month" => self.parts.push((field, format!("____-{value:0>2}-__%"))),
            "day" => self.parts.push((field, format!("____-__-{value:0>2}%"))),
            _ => {}
        }
    }

    fn add_unknown(&mut self, name: &str, value: &str) -> Result<()> {
        let never = ["storage_path__", "custom_fields__", "shared_by__"];
        match name {
            "custom_field_query" => {
                return Err(Error::invalid(format!("{name} is not there yet")));
            }
            "owner__id" | "owner__id__in" => self.is_empty |= !numbers(value).contains(&super::ME),
            "owner__id__none" => self.is_empty |= numbers(value).contains(&super::ME),
            "owner__isnull" | "has_custom_fields" => self.is_empty |= is_on(value) == Some(true),
            _ if never.iter().any(|start| name.starts_with(start)) => {
                let is_left_out = name.ends_with("__none");
                let is_null = name.ends_with("__isnull") && is_on(value) == Some(true);
                self.is_empty |= !is_left_out && !is_null;
            }
            _ => {}
        }
        Ok(())
    }
}
