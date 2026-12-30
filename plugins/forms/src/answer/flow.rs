use std::collections::BTreeSet;

use super::{Place, Value, Values};
use crate::paper::{END, Item, Kind, OTHER};

struct Part<'a> {
    section: Option<&'a Item>,
    items: Vec<&'a Item>,
}

fn parts_of(items: &[Item]) -> Vec<Part<'_>> {
    let mut parts = vec![Part {
        section: None,
        items: Vec::new(),
    }];
    for item in items {
        if item.kind == Kind::Section {
            parts.push(Part {
                section: Some(item),
                items: Vec::new(),
            });
        } else if let Some(part) = parts.last_mut() {
            part.items.push(item);
        }
    }
    if parts.len() > 1 && parts[0].items.is_empty() {
        parts.remove(0);
    }
    parts
}

fn is_met(value: Option<&Value>, any: &[String]) -> bool {
    let Some(value) = value else {
        return false;
    };
    value.picks.iter().any(|pick| any.contains(pick))
        || (value.other.is_some() && any.iter().any(|one| one == OTHER))
        || value
            .number
            .is_some_and(|number| any.contains(&number.to_string()))
}

fn goal_of<'a>(part: &Part<'a>, shown: &[&'a Item], values: &Values) -> &'a str {
    let led = shown
        .iter()
        .filter(|item| matches!(item.kind, Kind::One | Kind::Drop))
        .filter_map(|item| Some((item, values.get(&item.id)?)))
        .flat_map(|(item, value)| {
            let is_picked = |id: &String| value.picks.contains(id);
            item.options.iter().filter(move |one| is_picked(&one.id))
        })
        .filter(|option| !option.goto.is_empty())
        .last();
    led.map_or_else(
        || part.section.map_or("", |section| &section.next),
        |option| &option.goto,
    )
}

pub fn walk<'a>(items: &'a [Item], values: &Values) -> Vec<Vec<&'a Item>> {
    let known: BTreeSet<&str> = items.iter().map(|item| item.id.as_str()).collect();
    let parts = parts_of(items);
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut walked = Vec::new();
    let mut at = 0;
    while let Some(part) = parts.get(at) {
        let mut shown = Vec::new();
        for item in &part.items {
            let when = &item.when;
            let decider = when.item.as_str();
            let is_shown = !known.contains(decider)
                || (seen.contains(decider) && is_met(values.get(decider), &when.any));
            if is_shown {
                seen.insert(&item.id);
                shown.push(*item);
            }
        }
        let goal = goal_of(part, &shown, values);
        walked.push(shown);
        if goal == END {
            break;
        }
        let there = parts
            .iter()
            .position(|part| part.section.is_some_and(|section| section.id == goal));
        at = there.filter(|there| *there > at).unwrap_or(at + 1);
    }
    walked
}

fn place_words(place: &Place) -> String {
    let town = format!("{} {}", place.postcode, place.city);
    let parts = [place.street.as_str(), town.trim(), place.country.as_str()];
    let filled: Vec<&str> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    filled.join(", ")
}

pub fn spoken(item: &Item, value: &Value) -> String {
    let words = |ids: &[String]| -> Vec<String> {
        ids.iter()
            .map(|id| item.option_text(id).unwrap_or_default().to_owned())
            .collect()
    };
    if !value.lines.is_empty() {
        let said = item.rows.iter().filter_map(|row| {
            let picks = value.lines.get(&row.id).filter(|picks| !picks.is_empty())?;
            Some(format!("{}: {}", row.text, words(picks).join(", ")))
        });
        return said.collect::<Vec<_>>().join("; ");
    }
    if let Some(place) = &value.place {
        return place_words(place);
    }
    if !value.files.is_empty() {
        let names: Vec<&str> = value.files.iter().map(|file| file.name.as_str()).collect();
        return names.join(", ");
    }
    if !value.picks.is_empty() || value.other.is_some() {
        let own = value.other.iter().filter(|own| !own.is_empty()).cloned();
        return words(&value.picks)
            .into_iter()
            .chain(own)
            .collect::<Vec<_>>()
            .join(", ");
    }
    value.number.map_or_else(
        || value.text.as_deref().unwrap_or_default().trim().to_owned(),
        |number| number.to_string(),
    )
}

pub fn filled_in(text: &str, items: &[Item], values: &Values) -> String {
    let shown: Vec<&Item> = walk(items, values).into_iter().flatten().collect();
    let mut rest = text;
    let mut whole = String::new();
    while let Some((before, after)) = rest.split_once("{{") {
        whole.push_str(before);
        let Some((id, behind)) = after.split_once("}}") else {
            rest = &rest[before.len()..];
            break;
        };
        let found = shown.iter().find(|item| item.id == id);
        if let Some((item, value)) = found.and_then(|item| Some((item, values.get(id)?))) {
            whole.push_str(&spoken(item, value));
        }
        rest = behind;
    }
    whole.push_str(rest);
    whole
}
