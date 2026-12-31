use acloud::prelude::*;

use super::names::{Known, Named, PLACES, Place};
use super::written::written;
use crate::archive::archive;
use crate::folded::folded;
use crate::own::{OwnField, Sort, fields};
use crate::shelf::{self, Groups, groups};

const MOST: usize = 6;
const OF_EACH: usize = 2;

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suggested {
    pub words: String,
    pub label: String,
    pub about: String,
}

struct Typed<'a> {
    head: &'a str,
    last: &'a str,
}

fn typed(text: &str) -> Typed<'_> {
    let mut from = 0;
    let mut is_quoted = false;
    for (at, one) in text.char_indices() {
        if one == '"' {
            is_quoted = !is_quoted;
        } else if !is_quoted && (one.is_whitespace() || (at == from && "(-".contains(one))) {
            from = at + one.len_utf8();
        }
    }
    Typed {
        head: &text[..from],
        last: &text[from..],
    }
}

fn starts(name: &str, start: &str) -> bool {
    let name = folded(name);
    name.starts_with(start) || name.contains(&format!(" {start}"))
}

fn shown(name: &str) -> String {
    if name.contains(char::is_whitespace) {
        format!("\"{name}\"")
    } else {
        name.to_owned()
    }
}

struct Offer<'a> {
    head: &'a str,
    language: usize,
    list: Vec<Suggested>,
}

impl Offer<'_> {
    fn add(&mut self, about: &str, label: &str, words: &str) {
        if self.list.len() < MOST {
            self.list.push(Suggested {
                words: format!("{}{words}", self.head),
                label: label.to_owned(),
                about: about.to_owned(),
            });
        }
    }

    fn name(&self, place: Place) -> &'static str {
        let found = PLACES.iter().find(|(one, ..)| *one == place);
        found.map_or("", |(_, names, _)| names[self.language])
    }

    fn values(&mut self, about: &str, name: &str, values: &[String], start: &str) -> usize {
        let before = self.list.len();
        let values = values.iter().filter(|one| !one.contains('"'));
        for value in values.filter(|one| starts(one, start)) {
            self.add(about, value, &format!("{name}:\"{value}\" "));
        }
        self.list.len() - before
    }

    fn nothing(&mut self, name: &str, start: &str) {
        let word = ["empty", "leer"][self.language];
        if word.starts_with(start) {
            self.list.truncate(MOST - 1);
            self.add("empty", word, &format!("{name}:{word} "));
        }
    }
}

fn names(all: &Groups, place: Place, language: usize) -> Vec<String> {
    let list = match place {
        Place::Sender => &all.senders,
        Place::Kind => &all.kinds,
        Place::Tag => &all.tags,
        _ => return Vec::new(),
    };
    let word = |one: &shelf::Named| match one.code.filter(|_| one.name.is_empty()) {
        Some(class) => class.words()[language].to_owned(),
        None => one.name.clone(),
    };
    list.iter().map(word).collect()
}

fn choices(field: &OwnField, language: usize) -> Vec<String> {
    match field.sort {
        Sort::Truth => [["yes", "no"], ["ja", "nein"]][language]
            .map(str::to_owned)
            .to_vec(),
        Sort::Choice => field.choices.iter().map(|one| one.name.clone()).collect(),
        _ => Vec::new(),
    }
}

fn kinds(all: &Groups, language: usize) -> Vec<String> {
    let mut kinds = names(all, Place::Kind, language);
    for class in crate::facts::Class::all() {
        let word = class.words()[language].to_owned();
        if !kinds.contains(&word) {
            kinds.push(word);
        }
    }
    kinds
}

pub fn suggested(text: &str, is_german: bool) -> Result<Vec<Suggested>> {
    let person = me()?.id;
    let Typed { head, last } = typed(text);
    let language = usize::from(is_german);
    let mut offer = Offer {
        head,
        language,
        list: Vec::new(),
    };
    if last.is_empty() {
        return Ok(offer.list);
    }
    let known = Known {
        fields: fields(&person)?,
        has_archive: archive(&person)?.is_some(),
    };
    let split = last.split_once(':');
    let split = split.map(|(name, value)| (name, name.trim_matches('"'), value));
    let split = split.and_then(|(shown, name, value)| Some((shown, known.named(name)?, value)));
    if let Some((shown, named, value)) = split {
        let start = folded(value.trim_matches('"'));
        if !value.ends_with('"') || value == "\"" {
            match named {
                Named::Place(Place::Kind) => {
                    let kinds = kinds(&groups(&person)?, language);
                    offer.values("kind", shown, &kinds, &start);
                }
                Named::Place(place) => {
                    let about = if place == Place::Sender {
                        "sender"
                    } else {
                        "tag"
                    };
                    let names = names(&groups(&person)?, place, language);
                    offer.values(about, shown, &names, &start);
                }
                Named::Own(field) => {
                    offer.values("own", shown, &choices(field, language), &start);
                }
            }
            let is_never = matches!(
                named,
                Named::Place(Place::Name | Place::Added | Place::Folder)
            );
            if !value.starts_with('"') && !is_never {
                offer.nothing(shown, &start);
            }
        }
        return Ok(offer.list);
    }
    anything(&person, last, &known, &mut offer)?;
    Ok(offer.list)
}

fn anything(person: &str, last: &str, known: &Known, offer: &mut Offer<'_>) -> Result<()> {
    let start = folded(last.trim_matches('"'));
    if start.chars().count() < 2 {
        return Ok(());
    }
    let all = groups(person)?;
    for (place, about) in [
        (Place::Sender, "sender"),
        (Place::Kind, "kind"),
        (Place::Tag, "tag"),
    ] {
        let names = names(&all, place, offer.language);
        let near = names.into_iter().filter(|name| starts(name, &start));
        let near: Vec<String> = near.take(OF_EACH).collect();
        offer.values(about, offer.name(place), &near, &start);
    }
    if last.starts_with('"') {
        return Ok(());
    }
    for (_, both, _) in PLACES.iter().filter(|(place, ..)| known.has(*place)) {
        let name = both[offer.language];
        if folded(name).starts_with(&start) {
            offer.add("field", &format!("{name}:"), &format!("{name}:"));
        }
    }
    for field in known.fields.iter().filter(|one| starts(&one.name, &start)) {
        let is_own =
            matches!(known.named(&field.name), Some(Named::Own(one)) if one.id == field.id);
        if is_own && !field.name.contains(['"', ':']) {
            let name = shown(&field.name);
            offer.add("field", &format!("{}:", field.name), &format!("{name}:"));
        }
    }
    for word in written(person, &start)? {
        if folded(&word) != start {
            offer.add("word", &word, &format!("{word} "));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::typed;

    #[test]
    fn only_the_last_word_is_completed() {
        for (text, head, last) in [
            ("Strom Süß", "Strom ", "Süß"),
            ("Strom ", "Strom ", ""),
            ("(Strom oder -abs", "(Strom oder -", "abs"),
            ("absender:\"Haus am", "", "absender:\"Haus am"),
            ("\"Zähler Nr\":5 b-c", "\"Zähler Nr\":5 ", "b-c"),
        ] {
            let found = typed(text);
            assert_eq!((found.head, found.last), (head, last), "{text}");
        }
    }
}
