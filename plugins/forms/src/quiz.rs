use std::collections::BTreeMap;

use acloud::prelude::*;

use crate::answer::{Value, Values, spoken, walk};
use crate::paper::{Item, Kind, OTHER, Retired};
use crate::tables::Form;

#[data]
pub struct Mark {
    pub item: String,
    pub title: String,
    pub said: String,
    pub points: Option<u32>,
    pub of: u32,
    pub rights: Vec<String>,
    pub words: String,
}

#[data]
pub struct Marks {
    pub got: u32,
    pub of: u32,
    pub waiting: u32,
    pub marks: Vec<Mark>,
}

pub type ByHand = BTreeMap<String, u32>;

pub fn is_by_hand(item: &Item) -> bool {
    let is_open = matches!(
        item.kind,
        Kind::Long | Kind::Grid | Kind::Address | Kind::File
    );
    is_open || item.right.is_empty()
}

fn plain(text: &str) -> String {
    text.trim().to_lowercase()
}

fn is_right(item: &Item, value: &Value) -> bool {
    if item.kind.has_options() {
        let mut picked: Vec<&str> = value.picks.iter().map(String::as_str).collect();
        if value.other.is_some() {
            picked.push(OTHER);
        }
        return picked.len() == item.right.len()
            && item.right.iter().all(|id| picked.contains(&id.as_str()));
    }
    if let Some(number) = value.number {
        return item.right.contains(&number.to_string());
    }
    let said = value.text.as_deref().unwrap_or_default();
    let same = |right: &String| match (right.trim().parse::<f64>(), said.trim().parse::<f64>()) {
        (Ok(right), Ok(said)) => (right - said).abs() < f64::EPSILON,
        _ => plain(right) == plain(said),
    };
    !said.trim().is_empty() && item.right.iter().any(same)
}

fn rights_of(item: &Item) -> Vec<String> {
    let words = |right: &String| item.option_text(right).unwrap_or(right).to_owned();
    item.right.iter().map(words).collect()
}

fn mark(item: &Item, retired: &Retired, value: &Value, by_hand: &ByHand) -> Mark {
    let given = by_hand.get(&item.id).copied();
    let is_right = is_right(item, value);
    let found = if is_right { item.points } else { 0 };
    let points = given.or_else(|| (!is_by_hand(item)).then_some(found));
    let words = if is_right && !is_by_hand(item) {
        &item.praise
    } else {
        &item.correction
    };
    Mark {
        item: item.id.clone(),
        title: item.title.clone(),
        said: spoken(&retired.whole(item), value),
        points,
        of: item.points,
        rights: if is_right || is_by_hand(item) {
            Vec::new()
        } else {
            rights_of(item)
        },
        words: words.clone(),
    }
}

pub fn marks(form: &Form, values: &Values, by_hand: &ByHand) -> Option<Marks> {
    if !form.rules.quiz {
        return None;
    }
    let shown = walk(&form.paper.items, values).into_iter().flatten();
    let counted = shown.filter(|item| item.points > 0 && item.kind.is_asked());
    let marks: Vec<Mark> = counted
        .map(|item| {
            let value = values.get(&item.id).cloned().unwrap_or_default();
            mark(item, &form.retired, &value, by_hand)
        })
        .collect();
    Some(Marks {
        got: marks.iter().filter_map(|mark| mark.points).sum(),
        of: marks.iter().map(|mark| mark.of).sum(),
        waiting: u32::try_from(marks.iter().filter(|mark| mark.points.is_none()).count())
            .unwrap_or(u32::MAX),
        marks,
    })
}
