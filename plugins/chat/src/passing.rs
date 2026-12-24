use acloud::prelude::*;

use crate::context::Caller;
use crate::messenger::{self as chat, Entry, Message};
use crate::{live, origins, writing};

const MOST_MESSAGES: usize = 20;
const MOST_PLACES: usize = 10;
const MOST_KEY: usize = 40;

#[data]
pub struct Passed {
    pub events: Vec<String>,
    pub to: Vec<String>,
    pub text: String,
    pub key: String,
}

fn quoted(entry: &Entry, words: &str) -> String {
    let said: Vec<String> = entry
        .text()
        .lines()
        .map(|line| format!("> {line}"))
        .collect();
    let head = format!("> *{}*\n{}", entry.sender_name, said.join("\n"));
    if words.is_empty() {
        head
    } else {
        format!("{words}\n{head}")
    }
}

fn wanted(caller: &Caller, room: &str, passed: &Passed) -> Result<Vec<Entry>> {
    let mut found = chat::events(caller, &passed.events)?;
    found.retain(|entry| entry.room == room && !entry.redacted);
    let mut entries = Vec::with_capacity(found.len());
    for event in &passed.events {
        let at = found.iter().position(|entry| entry.id == *event);
        entries.push(found.swap_remove(at.ok_or_else(Error::not_found)?));
    }
    Ok(entries)
}

pub fn forward(caller: &Caller, room: &str, passed: &Passed) -> Result<()> {
    let Passed { events, to, .. } = passed;
    if to.is_empty() || passed.key.is_empty() || passed.key.len() > MOST_KEY {
        return Err(Error::invalid("problem.nobody"));
    }
    if to.len() > MOST_PLACES || events.is_empty() || events.len() > MOST_MESSAGES {
        return Err(Error::invalid("problem.tooMany"));
    }
    let entries = wanted(caller, room, passed)?;
    for (place, target) in to.iter().enumerate() {
        let messages: Vec<Message> = entries
            .iter()
            .enumerate()
            .map(|(at, entry)| {
                let words = if at == 0 { passed.text.trim() } else { "" };
                let body = quoted(entry, words);
                let key = format!("{}-{place}-{at}", passed.key);
                match &entry.file {
                    Some(file) => Message::file(target, file, body, key),
                    None => Message::text(target, body, key),
                }
            })
            .collect();
        let sent = chat::send(caller, &messages)?;
        for (entry, event) in entries.iter().zip(&sent) {
            origins::keep(entry, target, event)?;
        }
        writing::answered(caller, std::slice::from_ref(target), &sent)?;
        live::room_changed(target)?;
    }
    live::inbox_changed(&caller.id)
}
