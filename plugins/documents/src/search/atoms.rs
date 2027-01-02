use acloud::prelude::*;
use serde::{Deserialize, Serialize};

use super::names::{Known, Named, Place};
use super::spans::{Span, is_empty, span, truth};
use super::tree::Part;
use crate::facts::Class;
use crate::folded::folded;
use crate::own::{OwnField, Sort, Trial};
use crate::shelf::{Group, with_inner};

const PARTS: i64 = 10_000;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Atom {
    pub at: usize,
    sort: String,
    word: String,
    ids: Vec<i64>,
    texts: Vec<String>,
    least: Option<i64>,
    most: Option<i64>,
    field: Option<i64>,
    is_empty: bool,
}

struct Value<'a> {
    text: &'a str,
    folded: String,
    is_quoted: bool,
    is_empty: bool,
}

fn of(sort: &'static str) -> Atom {
    Atom {
        sort: sort.to_owned(),
        ..Atom::default()
    }
}

fn spanned(atom: Atom, span: Option<Span>) -> Option<Atom> {
    let (least, most) = span?;
    Some(Atom {
        least,
        most,
        ..atom
    })
}

fn picked<T: Clone>(all: &[(T, String)], value: &Value<'_>) -> Vec<T> {
    let same = all.iter().filter(|(_, name)| *name == value.folded);
    let same: Vec<T> = same.map(|(one, _)| one.clone()).collect();
    if value.is_quoted && !same.is_empty() {
        return same;
    }
    let near = all
        .iter()
        .filter(|(_, name)| !name.is_empty() && name.contains(&value.folded));
    near.map(|(one, _)| one.clone()).collect()
}

fn labels(person: &str, group: Group, value: &Value<'_>) -> Result<Vec<i64>> {
    let all: Vec<(i64, String)> = crate::shelf::folded_names(person, group)?;
    Ok(picked(&all, value))
}

fn classes(value: &Value<'_>) -> Vec<String> {
    let all = Class::all().into_iter().flat_map(|class| {
        let names = class.words().into_iter();
        names.map(move |word| (class.name().to_owned(), folded(word)))
    });
    let mut found = picked(&all.collect::<Vec<_>>(), value);
    found.dedup();
    found
}

fn with_word(sort: &'static str, value: &Value<'_>) -> Atom {
    Atom {
        word: value.folded.clone(),
        ..of(sort)
    }
}

fn numbers(text: &str) -> Option<Span> {
    let number = |one: &str| {
        one.trim()
            .trim_start_matches(|one: char| one.is_ascii_alphabetic())
            .to_owned()
    };
    let parts: Vec<String> = text.split("..").map(number).collect();
    let (least, most) = span(Sort::Number, &parts.join(".."))?;
    let least = least.map(|one| one.div_euclid(PARTS) + i64::from(one.rem_euclid(PARTS) > 0));
    Some((least, most.map(|one| one.div_euclid(PARTS))))
}

fn placed(person: &str, place: Place, value: &Value<'_>) -> Result<Option<Atom>> {
    Ok(match place {
        Place::Name => Some(with_word("name", value)),
        Place::Text => Some(with_word("text", value)),
        Place::Number => Some(with_word("number", value)),
        Place::Folder => Some(with_word("folder", value)),
        Place::Sender => Some(Atom {
            ids: labels(person, Group::Sender, value)?,
            ..with_word("sender", value)
        }),
        Place::Kind => Some(Atom {
            ids: labels(person, Group::Kind, value)?,
            texts: classes(value),
            ..of("kind")
        }),
        Place::Tag => {
            let mut ids = Vec::new();
            for tag in labels(person, Group::Tag, value)? {
                ids.extend(
                    with_inner(person, Some(tag))?
                        .into_iter()
                        .flat_map(|all| all.0),
                );
            }
            Some(Atom { ids, ..of("tag") })
        }
        Place::Day => spanned(of("day"), span(Sort::Day, value.text)),
        Place::Added => spanned(of("added"), span(Sort::Day, value.text)),
        Place::Archive => spanned(of("archive"), numbers(value.text)),
        Place::Note => Some(with_word("note", value)),
        Place::Due => spanned(of("due"), span(Sort::Day, value.text)),
        Place::Amount => spanned(of("amount"), span(Sort::Money, value.text)),
    })
}

fn sort_of(place: Place) -> &'static str {
    match place {
        Place::Sender => "sender",
        Place::Kind => "kind",
        Place::Tag => "tag",
        Place::Name => "name",
        Place::Text => "text",
        Place::Day => "day",
        Place::Added => "added",
        Place::Amount => "amount",
        Place::Number => "number",
        Place::Folder => "folder",
        Place::Archive => "archive",
        Place::Note => "note",
        Place::Due => "due",
    }
}

fn own(field: &OwnField, value: &Value<'_>) -> Option<Atom> {
    let atom = Atom {
        field: Some(field.id),
        ..of("own")
    };
    match field.sort {
        Sort::Text => Some(Atom {
            word: value.folded.clone(),
            ..atom
        }),
        Sort::Truth => truth(&value.folded).map(|text| Atom {
            texts: vec![text.to_owned()],
            ..atom
        }),
        Sort::Choice => {
            let all = field.choices.iter();
            let all = all.map(|choice| (choice.id.to_string(), folded(&choice.name)));
            let texts = picked(&all.collect::<Vec<_>>(), value);
            (!texts.is_empty()).then_some(Atom { texts, ..atom })
        }
        Sort::Link => None,
        sort => spanned(atom, span(sort, value.text)),
    }
}

pub fn atom(person: &str, known: &Known, part: &Part) -> Result<Atom> {
    let word = |word: String| Atom { word, ..of("word") };
    let (name, text, is_quoted) = match part {
        Part::Word(one) => return Ok(word(one.clone())),
        Part::Field {
            name,
            value,
            is_quoted,
        } => (name, value, *is_quoted),
    };
    let short = folded(text);
    let value = Value {
        text,
        is_quoted,
        is_empty: !is_quoted && is_empty(&short),
        folded: short,
    };
    let found = match known.named(name) {
        Some(Named::Place(place)) if value.is_empty => Some(empty(sort_of(place), None)),
        Some(Named::Own(field)) if value.is_empty => Some(empty("own", Some(field.id))),
        Some(Named::Place(place)) => placed(person, place, &value)?,
        Some(Named::Own(field)) => own(field, &value),
        None => None,
    };
    Ok(found.unwrap_or_else(|| word(folded(&format!("{name}:{text}")))))
}

pub fn empty(sort: &'static str, field: Option<i64>) -> Atom {
    Atom {
        is_empty: true,
        field,
        ..of(sort)
    }
}

pub fn tried(trial: Trial) -> Atom {
    let is_text = !trial.is_exact;
    let holds = trial.holds;
    Atom {
        field: trial.field,
        least: trial.least,
        most: trial.most,
        texts: Some(holds.clone())
            .filter(|holds| !is_text && !holds.is_empty())
            .into_iter()
            .collect(),
        word: if is_text { holds } else { String::new() },
        ..of("own")
    }
}

#[cfg(test)]
mod tests {
    use super::numbers;

    #[test]
    fn archive_numbers_are_whole_and_may_carry_their_letters() {
        for (text, wanted) in [
            ("12", Some((Some(12), Some(12)))),
            ("ASN00012", Some((Some(12), Some(12)))),
            (">100", Some((Some(101), None))),
            ("<100", Some((None, Some(99)))),
            ("ASN00005..ASN00009", Some((Some(5), Some(9)))),
            ("7..", Some((Some(7), None))),
            ("x", None),
        ] {
            assert_eq!(numbers(text), wanted, "{text}");
        }
    }
}
