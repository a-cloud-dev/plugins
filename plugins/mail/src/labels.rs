use std::collections::{BTreeSet, HashMap};

use acloud::prelude::*;

use crate::jobs::{Stripping, work};
use crate::language::refuse;
use crate::mailbox;
use crate::tables::{Label, NewLabel};

pub const OF_PROGRAMS: [&str; 8] = [
    "junk",
    "nonjunk",
    "notjunk",
    "junkrecorded",
    "forwarded",
    "redirected",
    "mdnsent",
    "old",
];
const COLOURS: [&str; 10] = [
    "gray", "blue", "teal", "green", "amber", "orange", "red", "pink", "violet", "indigo",
];
const MOST: usize = 190;
const LONGEST: usize = 60;
const STRIPPED_AT_ONCE: i64 = 500;
const STRIPPED_IN_ONE_GO: usize = 8;

#[data]
#[derive(Clone)]
pub struct LabelRow {
    pub id: Option<Id>,
    pub keyword: String,
    pub name: String,
    pub colour: String,
    pub hidden: bool,
}

#[data]
pub struct LabelInput {
    pub name: String,
    pub colour: String,
    #[serde(default)]
    pub hidden: bool,
}

fn own(person: &str) -> Result<Vec<Label>> {
    Label::query()
        .filter(Label::PERSON.eq(person.to_owned()))
        .all()
}

pub fn all(person: &str) -> Result<Vec<LabelRow>> {
    among(person, &mailbox::keywords()?)
}

pub fn among(person: &str, keywords: &[String]) -> Result<Vec<LabelRow>> {
    let mut rows: Vec<LabelRow> = own(person)?
        .into_iter()
        .map(|label| LabelRow {
            id: Some(label.id),
            keyword: label.keyword,
            name: label.name,
            colour: label.colour,
            hidden: label.hidden,
        })
        .collect();
    for keyword in keywords {
        let known = rows.iter().any(|row| row.keyword == *keyword);
        if known || !is_label(keyword) {
            continue;
        }
        rows.push(LabelRow {
            id: None,
            name: keyword.clone(),
            keyword: keyword.clone(),
            colour: "gray".to_owned(),
            hidden: false,
        });
    }
    rows.sort_by_cached_key(|row| row.name.to_lowercase());
    Ok(rows)
}

pub fn is_label(keyword: &str) -> bool {
    !keyword.starts_with(['$', '\\']) && !OF_PROGRAMS.contains(&keyword)
}

fn plain(c: char) -> &'static str {
    match c {
        'ä' => "ae",
        'ö' => "oe",
        'ü' => "ue",
        'ß' => "ss",
        _ => "-",
    }
}

fn keyword_for(name: &str, taken: &[LabelRow]) -> String {
    let mut slug = String::new();
    for c in name.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c);
        } else {
            let next = plain(c);
            if next != "-" || (!slug.is_empty() && !slug.ends_with('-')) {
                slug.push_str(next);
            }
        }
    }
    slug.truncate(48);
    let slug = match slug.trim_matches('-') {
        "" => "label",
        slug => slug,
    };
    let is_free = |wanted: &str| is_label(wanted) && !taken.iter().any(|row| row.keyword == wanted);
    if is_free(slug) {
        return slug.to_owned();
    }
    let mut numbered = (2..).map(|number| format!("{slug}-{number}"));
    numbered
        .find(|wanted| is_free(wanted))
        .unwrap_or_else(|| slug.to_owned())
}

fn checked(input: &LabelInput, others: &[LabelRow]) -> Result<String> {
    let parts: Vec<&str> = input.name.split('/').map(str::trim).collect();
    if parts.iter().any(|part| part.is_empty()) {
        return Err(refuse(
            "A label needs a name.",
            "Ein Label braucht einen Namen.",
        ));
    }
    let name = parts.join("/");
    if name.chars().count() > LONGEST {
        return Err(refuse(
            "The name has more than 60 characters.",
            "Der Name hat mehr als 60 Zeichen.",
        ));
    }
    let same = |row: &LabelRow| row.name.to_lowercase() == name.to_lowercase();
    if others.iter().any(same) {
        return Err(refuse(
            "A label with this name exists.",
            "Ein Label mit diesem Namen gibt es schon.",
        ));
    }
    if !COLOURS.contains(&input.colour.as_str()) {
        return Err(refuse("Choose a colour.", "Wähle eine Farbe."));
    }
    Ok(name)
}

pub fn create(person: &str, input: &LabelInput) -> Result<LabelRow> {
    let rows = all(person)?;
    if rows.len() >= MOST {
        return Err(refuse(
            "There are too many labels.",
            "Es gibt zu viele Labels.",
        ));
    }
    let name = checked(input, &rows)?;
    let made = Label::insert(NewLabel {
        person: person.to_owned(),
        keyword: keyword_for(&name, &rows),
        name,
        colour: input.colour.clone(),
        hidden: input.hidden,
    })?;
    Ok(LabelRow {
        id: Some(made.id),
        keyword: made.keyword,
        name: made.name,
        colour: made.colour,
        hidden: made.hidden,
    })
}

pub fn keywords_for(person: &str, names: &BTreeSet<String>) -> Result<HashMap<String, String>> {
    if names.is_empty() {
        return Ok(HashMap::new());
    }
    let mut rows = all(person)?;
    let mut found = HashMap::new();
    for name in names {
        let same = |row: &&LabelRow| row.name.to_lowercase() == name.to_lowercase();
        let known = rows.iter().find(same).map(|row| row.keyword.clone());
        let keyword = match known {
            Some(keyword) => keyword,
            None if rows.len() >= MOST => continue,
            None => {
                let made = create(
                    person,
                    &LabelInput {
                        name: name.clone(),
                        colour: COLOURS[rows.len() % COLOURS.len()].to_owned(),
                        hidden: false,
                    },
                )?;
                let keyword = made.keyword.clone();
                rows.push(made);
                keyword
            }
        };
        found.insert(name.clone(), keyword);
    }
    Ok(found)
}

fn held(person: &str, keyword: &str) -> Result<Option<Label>> {
    Label::query()
        .filter(Label::PERSON.eq(person.to_owned()))
        .filter(Label::KEYWORD.eq(keyword.to_owned()))
        .first()
}

pub fn change(person: &str, keyword: &str, input: &LabelInput) -> Result<()> {
    let mut others = all(person)?;
    let known = others.iter().position(|row| row.keyword == keyword);
    others.remove(known.ok_or_else(Error::not_found)?);
    let name = checked(input, &others)?;
    match held(person, keyword)? {
        Some(label) => Label {
            name,
            colour: input.colour.clone(),
            hidden: input.hidden,
            ..label
        }
        .update()
        .map(|_| ()),
        None => Label::insert(NewLabel {
            person: person.to_owned(),
            keyword: keyword.to_owned(),
            name,
            colour: input.colour.clone(),
            hidden: input.hidden,
        })
        .map(|_| ()),
    }
}

pub fn delete(person: &str, keyword: &str) -> Result<bool> {
    let label = held(person, keyword)?;
    if let Some(label) = label {
        Label::delete(label.id)?;
    }
    strip(person, keyword)
}

pub fn go_on(stripping: &Stripping) -> Result<()> {
    let Stripping { person, keyword } = stripping;
    if held(person, keyword)?.is_some() {
        return Ok(());
    }
    mailbox::on_behalf_of(person, || strip(person, keyword)).map(|_| ())
}

fn strip(person: &str, keyword: &str) -> Result<bool> {
    let marks = mailbox::Marks {
        remove: vec![keyword.to_owned()],
        ..mailbox::Marks::default()
    };
    let mut before = String::new();
    for _ in 0..STRIPPED_IN_ONE_GO {
        let messages = mailbox::labelled(keyword, STRIPPED_AT_ONCE)?;
        let first = messages.first().cloned().unwrap_or_default();
        if first == before {
            return Ok(false);
        }
        before = first;
        mailbox::mark(&messages, &marks)?;
    }
    work::STRIP.enqueue(&Stripping {
        person: person.to_owned(),
        keyword: keyword.to_owned(),
    })?;
    Ok(true)
}
