use acloud::prelude::*;

use crate::facts::Class;
use crate::shelf::Field;

const LONGEST: usize = 200;
const DEEPEST: usize = 6;
const MOST_BYTES: usize = 200;
const UNWANTED: [char; 9] = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];

#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    En,
    De,
}

impl Language {
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::De => "de",
        }
    }

    pub fn coded(code: &str) -> Self {
        if code == "de" { Self::De } else { Self::En }
    }

    pub fn word(self, class: Class) -> &'static str {
        let [english, german] = class.words();
        match self {
            Self::En => english,
            Self::De => german,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Sender,
    Kind,
    Year,
    Month,
    Day,
    Number,
    Name,
}

impl Part {
    fn named(word: &str) -> Option<Self> {
        Some(match word {
            "sender" => Self::Sender,
            "kind" => Self::Kind,
            "year" => Self::Year,
            "month" => Self::Month,
            "day" => Self::Day,
            "number" => Self::Number,
            "name" => Self::Name,
            _ => return None,
        })
    }

    pub fn field(self) -> Option<Field> {
        match self {
            Self::Sender => Some(Field::Sender),
            Self::Kind => Some(Field::Kind),
            Self::Year | Self::Month | Self::Day => Some(Field::Date),
            Self::Number => Some(Field::Number),
            Self::Name => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Piece {
    Word(String),
    Part(Part),
}

#[derive(Clone, Debug, Default)]
pub struct Known {
    pub sender: String,
    pub kind: String,
    pub day: String,
    pub number: String,
    pub stem: String,
}

impl Known {
    fn value(&self, part: Part) -> &str {
        match part {
            Part::Sender => &self.sender,
            Part::Kind => &self.kind,
            Part::Year => self.day.get(..4).unwrap_or_default(),
            Part::Month => self.day.get(5..7).unwrap_or_default(),
            Part::Day => &self.day,
            Part::Number => &self.number,
            Part::Name => &self.stem,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub folders: Vec<String>,
    pub stem: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pattern {
    folders: Vec<Vec<Piece>>,
    name: Vec<Piece>,
}

impl Pattern {
    pub fn read(text: &str) -> Result<Self> {
        if text.chars().count() > LONGEST {
            return Err(Error::invalid("this pattern is too long"));
        }
        let mut levels = text
            .split('/')
            .map(|level| pieces(level.trim()))
            .collect::<Result<Vec<_>>>()?;
        let name = levels.pop().unwrap_or_default();
        if levels.len() > DEEPEST || levels.iter().any(Vec::is_empty) {
            return Err(Error::invalid("a pattern has up to six folders with names"));
        }
        if !name.iter().any(|piece| matches!(piece, Piece::Part(_))) {
            return Err(Error::invalid("the name needs a part that differs"));
        }
        Ok(Self {
            folders: levels,
            name,
        })
    }

    pub fn fields(&self) -> Vec<Field> {
        let mut fields = Vec::new();
        for piece in self.folders.iter().flatten().chain(&self.name) {
            if let Piece::Part(part) = piece
                && let Some(field) = part.field()
                && !fields.contains(&field)
            {
                fields.push(field);
            }
        }
        fields
    }

    pub fn target(&self, known: &Known) -> std::result::Result<Target, Vec<Field>> {
        let folders: Vec<String> = self.folders.iter().map(|one| filled(one, known)).collect();
        let stem = filled(&self.name, known);
        let is_nameless = stem.is_empty() || !has_value(&self.name, known);
        let needed = self.folders.iter().zip(&folders);
        let mut missing: Vec<Field> = needed
            .flat_map(|(level, name)| lacking(level, known, name.is_empty()))
            .collect();
        if is_nameless {
            missing.extend(lacking(&self.name, known, true));
        }
        missing.sort_by_key(|field| *field as u8);
        missing.dedup();
        if missing.is_empty() && !is_nameless && folders.iter().all(|name| !name.is_empty()) {
            Ok(Target { folders, stem })
        } else {
            Err(missing)
        }
    }
}

fn has_value(level: &[Piece], known: &Known) -> bool {
    level.iter().any(|piece| match piece {
        Piece::Part(part) => !safe(known.value(*part)).is_empty(),
        Piece::Word(_) => false,
    })
}

fn lacking(level: &[Piece], known: &Known, is_blank: bool) -> Vec<Field> {
    let parts = level.iter().filter_map(|piece| match piece {
        Piece::Part(part) if is_blank || safe(known.value(*part)).is_empty() => part.field(),
        _ => None,
    });
    parts.collect()
}

fn pieces(level: &str) -> Result<Vec<Piece>> {
    let mut found = Vec::new();
    let mut rest = level;
    while let Some(start) = rest.find('{') {
        let (before, after) = rest.split_at(start);
        let Some(end) = after.find('}') else {
            return Err(Error::invalid("a bracket is not closed"));
        };
        let part = Part::named(after[1..end].trim())
            .ok_or_else(|| Error::invalid("the pattern names a part that does not exist"))?;
        if !before.is_empty() {
            found.push(Piece::Word(before.to_owned()));
        }
        found.push(Piece::Part(part));
        rest = &after[end + 1..];
    }
    if rest.contains('}') {
        return Err(Error::invalid("a bracket is not opened"));
    }
    if !rest.is_empty() {
        found.push(Piece::Word(rest.to_owned()));
    }
    Ok(found)
}

fn filled(level: &[Piece], known: &Known) -> String {
    let said: String = level
        .iter()
        .map(|piece| match piece {
            Piece::Word(word) => safe(word),
            Piece::Part(part) => safe(known.value(*part)),
        })
        .collect();
    tidy(&said)
}

fn safe(text: &str) -> String {
    let kept = |one: char| match one {
        _ if one.is_control() => ' ',
        _ if UNWANTED.contains(&one) => '-',
        _ => one,
    };
    text.chars().map(kept).collect()
}

fn tidy(text: &str) -> String {
    let mut words: Vec<&str> = Vec::new();
    for word in text.split_whitespace() {
        let is_mark = !word.chars().any(char::is_alphanumeric);
        if !(is_mark && words.last() == Some(&word)) {
            words.push(word);
        }
    }
    let is_edge = |one: char| one.is_whitespace() || matches!(one, '-' | '_' | ',' | '.');
    let mut text = words.join(" ");
    let mut end = text.len().min(MOST_BYTES);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text.truncate(end);
    text.trim_matches(is_edge).to_owned()
}

#[cfg(test)]
mod tests {
    use super::{Known, MOST_BYTES, Pattern, Target};
    use crate::shelf::Field;

    fn known() -> Known {
        Known {
            sender: "Müller / Söhne".to_owned(),
            kind: "Rechnung".to_owned(),
            day: "2025-08-18".to_owned(),
            number: "HW:2041".to_owned(),
            stem: "Scan".to_owned(),
        }
    }

    fn target(pattern: &str, known: &Known) -> Result<Target, Vec<Field>> {
        Pattern::read(pattern)
            .map_err(|_| Vec::new())?
            .target(known)
    }

    #[test]
    fn folders_and_name_are_filled_and_hold_no_forbidden_letter() {
        let found = target("{sender}/{year}/{day} {kind} {number}", &known());
        let folders = vec!["Müller - Söhne".to_owned(), "2025".to_owned()];
        let stem = "2025-08-18 Rechnung HW-2041".to_owned();
        assert_eq!(found, Ok(Target { folders, stem }));
    }

    #[test]
    fn a_missing_number_leaves_no_gap_but_a_missing_folder_stops_it() {
        let mut known = known();
        known.number.clear();
        let name = target("{day} - {number} - {kind} - {number}", &known);
        assert_eq!(
            name.map(|one| one.stem),
            Ok("2025-08-18 - Rechnung".to_owned())
        );
        known.sender.clear();
        known.day.clear();
        let found = target("{sender}/{year}-{month}/{kind}", &known);
        assert_eq!(found, Err(vec![Field::Date, Field::Sender]));
        assert_eq!(target("Brief {number}", &known), Err(vec![Field::Number]));
    }

    #[test]
    fn a_folder_never_points_elsewhere_and_a_name_is_never_too_long() {
        let mut known = known();
        known.sender = "..".to_owned();
        assert_eq!(target("{sender}/{kind}", &known), Err(vec![Field::Sender]));
        known.sender = "ä".repeat(500);
        let long = target("{sender}/{kind}", &known).map(|one| one.folders);
        assert!(long.is_ok_and(|all| all[0].len() == MOST_BYTES));
    }

    #[test]
    fn a_pattern_that_cannot_work_is_refused() {
        for wrong in ["", "Post", "{sender}/", "/{kind}", "{day", "day}", "{what}"] {
            assert!(Pattern::read(wrong).is_err(), "{wrong}");
        }
        assert!(Pattern::read("a/b/c/d/e/f/g/{kind}").is_err());
        assert!(Pattern::read(&"{kind}".repeat(40)).is_err());
    }
}
