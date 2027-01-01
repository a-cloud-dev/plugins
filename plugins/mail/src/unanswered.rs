use acloud::prelude::*;

use crate::connected;
use crate::mailbox::{self, Folders, Kind, Marks};
use crate::people;

const ASKS: &str = "$asks";

#[data]
pub struct Unanswered {
    pub message: String,
    pub talk: String,
    pub subject: String,
    pub people: Vec<String>,
}

pub fn asks(text: &str) -> bool {
    text.split_whitespace().any(|word| {
        let end = word.trim_end_matches(|c: char| "!)\"'\u{201c}\u{201d}\u{bb}*_".contains(c));
        end.ends_with('?') && !end.contains("://")
    })
}

pub fn remember(person: &str, letter: &str, text: &str) -> Result<()> {
    if connected::is_connected(person) || !asks(text) {
        return Ok(());
    }
    let marks = Marks {
        add: vec![ASKS.to_owned()],
        ..Marks::default()
    };
    mailbox::mark(&[letter.to_owned()], &marks)
}

pub fn all(folders: &Folders, used: &[String]) -> Result<Vec<Unanswered>> {
    if !used.iter().any(|keyword| keyword == ASKS) {
        return Ok(Vec::new());
    }
    let found = mailbox::unanswered(folders.of(Kind::Sent)?, ASKS)?;
    Ok(found
        .into_iter()
        .map(|head| Unanswered {
            people: people::receivers(&head),
            message: head.id,
            talk: head.talk,
            subject: head.subject,
        })
        .collect())
}

pub fn hide(message: &str) -> Result<()> {
    let marks = Marks {
        remove: vec![ASKS.to_owned()],
        ..Marks::default()
    };
    mailbox::mark(&[message.to_owned()], &marks)
}

#[cfg(test)]
mod tests {
    use super::asks;

    #[test]
    fn a_question_is_told_from_an_address() {
        for text in ["Is nine fine?", "Fine (is it?)", "Geht das?!\nLena"] {
            assert!(asks(text), "{text}");
        }
        for text in ["At nine.", "See https://example.com/?", "See a?b=c", ""] {
            assert!(!asks(text), "{text}");
        }
    }
}
