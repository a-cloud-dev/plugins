use acloud::prelude::*;

use crate::mime;
use crate::store::{ARCHIVE, DRAFTS, INBOX, JUNK, SENT, TRASH};

const LONGEST_LABEL: usize = 60;
const MOST_LABELS: usize = 20;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Hints {
    pub kind: Option<&'static str>,
    pub seen: bool,
    pub flagged: bool,
    pub answered: bool,
    pub gone: bool,
    pub labels: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Meaning {
    Place(&'static str),
    Unread,
    Starred,
    Nothing,
}

fn meaning(label: &str) -> Option<Meaning> {
    let label = label.to_lowercase();
    Some(match label.as_str() {
        "inbox" | "posteingang" => Meaning::Place(INBOX),
        "sent" | "gesendet" => Meaning::Place(SENT),
        "draft" | "drafts" | "entwurf" | "entwürfe" => Meaning::Place(DRAFTS),
        "spam" => Meaning::Place(JUNK),
        "trash" | "bin" | "papierkorb" => Meaning::Place(TRASH),
        "unread" | "ungelesen" => Meaning::Unread,
        "starred" | "markiert" => Meaning::Starred,
        "archived" | "archiviert" | "opened" | "geöffnet" | "important" | "wichtig" => {
            Meaning::Nothing
        }
        other
            if ["category ", "kategorie ", "kategorie:"]
                .iter()
                .any(|start| other.starts_with(start)) =>
        {
            Meaning::Nothing
        }
        _ => return None,
    })
}

fn listed(line: &str) -> Vec<String> {
    let mut found = vec![String::new()];
    let mut quoted = false;
    for c in line.chars() {
        match c {
            '"' => quoted = !quoted,
            ',' if !quoted => found.push(String::new()),
            _ => found.last_mut().into_iter().for_each(|name| name.push(c)),
        }
    }
    let names = found
        .iter()
        .map(|name| mime::clean(name, LONGEST_LABEL * 4));
    names.filter(|name| !name.is_empty()).collect()
}

fn from_labels(line: &str) -> Hints {
    let mut hints = Hints {
        seen: true,
        ..Hints::default()
    };
    let mut places = Vec::new();
    for name in listed(line) {
        match meaning(&name) {
            Some(Meaning::Place(kind)) => places.push(kind),
            Some(Meaning::Unread) => hints.seen = false,
            Some(Meaning::Starred) => hints.flagged = true,
            Some(Meaning::Nothing) => {}
            None if hints.labels.len() < MOST_LABELS => {
                hints
                    .labels
                    .push(name.chars().take(LONGEST_LABEL).collect());
            }
            None => {}
        }
    }
    let order = [TRASH, JUNK, DRAFTS, INBOX, SENT];
    let first = order.into_iter().find(|kind| places.contains(kind));
    hints.kind = Some(first.unwrap_or(ARCHIVE));
    hints
}

pub fn read(head: &[u8]) -> Hints {
    if let Some(line) = mime::text_field(head, "X-Gmail-Labels") {
        return from_labels(&line);
    }
    let bits = mime::text_field(head, "X-Mozilla-Status");
    if let Some(bits) = bits.and_then(|bits| u32::from_str_radix(bits.trim(), 16).ok()) {
        return Hints {
            seen: bits & 1 != 0,
            answered: bits & 2 != 0,
            flagged: bits & 4 != 0,
            gone: bits & 8 != 0,
            ..Hints::default()
        };
    }
    let status = mime::text_field(head, "Status");
    let marks = mime::text_field(head, "X-Status").unwrap_or_default();
    Hints {
        seen: status.is_none_or(|status| status.contains('R')),
        answered: marks.contains('A'),
        flagged: marks.contains('F'),
        gone: marks.contains('D'),
        ..Hints::default()
    }
}

pub fn moment(envelope: &str) -> Option<Timestamp> {
    let words: Vec<&str> = envelope.split_whitespace().collect();
    let time = words
        .iter()
        .position(|word| word.matches(':').count() == 2)?;
    let (month, day) = (words.get(time.checked_sub(2)?)?, words.get(time - 1)?);
    let zone = words[time + 1..]
        .iter()
        .find(|word| word.starts_with(['+', '-']));
    let year = words[time + 1..]
        .iter()
        .find(|word| word.len() == 4 && word.bytes().all(|byte| byte.is_ascii_digit()))?;
    let date = format!(
        "{day} {month} {year} {} {}",
        words[time],
        zone.unwrap_or(&"+0000")
    );
    mime::moment(&date).map(Timestamp::from_unix_seconds)
}
