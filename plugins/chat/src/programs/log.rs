use acloud::prelude::*;
use acloud::serde_json::{Value, from_str};

use super::{Desk, Told, keeping};
use crate::matrix::house::{
    File, Letter, Log, Page, Person, Relation, Removed, Said, Span, Thread, Was, What, Words,
};
use crate::matrix::wire::{Answered, Refusal};
use crate::messenger::ledger::{self, Line, Lines, Reach};
use crate::messenger::{self as chat, Mark, Message};
use crate::writing;

const LONGEST_NAME: usize = 30;

fn mixed(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |sum, byte| {
        (sum ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn sign(device: &str) -> String {
    format!("x{:08x}-", mixed(device) >> 32)
}

fn key(device: &str, transaction: &str) -> String {
    if transaction.len() <= LONGEST_NAME {
        return format!("{}{transaction}", sign(device));
    }
    let (first, second) = transaction.split_at(transaction.floor_char_boundary(LONGEST_NAME));
    let whole = format!("{second}{first}{device}");
    format!("y{:016x}{:016x}", mixed(transaction), mixed(&whole))
}

fn pointed(line: &Line) -> Option<String> {
    line.node.as_ref()?;
    let cloud = acloud::cloud_address().ok()?;
    let way = format!("{cloud}/apps/chat/c/{}?at={}", line.room, line.event);
    Some(format!("{}\n{way}", line.text).trim().to_owned())
}

fn what(line: Line) -> What {
    let linked = pointed(&line);
    let about = line.about.unwrap_or_default();
    if line.redacted {
        let by = line.removed.map_or(
            Removed {
                event: String::new(),
                person: line.person,
                at: 0,
            },
            |by| Removed {
                event: by.event,
                person: by.person,
                at: by.at,
            },
        );
        let was = match line.kind.as_str() {
            "reaction" => Was::Reaction,
            "encrypted" | "change" => Was::Sealed,
            _ => Was::Message,
        };
        return What::Gone { was, by };
    }
    match line.kind.as_str() {
        "edit" => What::Edit {
            about,
            text: line.text,
        },
        "reaction" => What::Reaction {
            about,
            sign: line.text,
        },
        "removal" => What::Removal { about },
        "member" => What::Member {
            whom: Person {
                id: line.whom.unwrap_or_default(),
                name: line.whom_name,
            },
            state: line.text,
        },
        "role" => What::Power,
        "sealed" => What::Sealing,
        "encrypted" | "change" => What::Sealed(from_str(&line.text).unwrap_or_default()),
        "named" => What::Name(line.text),
        "topic" => What::Topic(line.text),
        _ => match line.file {
            Some(blob) => What::File {
                file: File {
                    id: blob.id,
                    name: blob.name,
                    media_type: blob.media_type,
                    size: blob.size,
                },
                caption: line.text,
            },
            None => What::Text {
                text: linked.unwrap_or(line.text),
                emote: line.emote,
            },
        },
    }
}

pub fn said(device: &str, (position, at, mut line): (i64, Timestamp, Line)) -> Said {
    let is_file = line.file.is_some();
    let transaction = line.key.take().and_then(|key| {
        let name = key.strip_prefix(&sign(device))?;
        let bare = if is_file {
            name.strip_suffix("-0").unwrap_or(name)
        } else {
            name
        };
        Some(bare.to_owned())
    });
    Said {
        position,
        event: line.event.clone(),
        person: line.person.clone(),
        at: at.unix_micros() / 1000,
        root: line.root.take(),
        quoted: line.quoted.take(),
        mentions: std::mem::take(&mut line.mentions),
        transaction,
        what: what(line),
    }
}

fn reach(span: Span) -> Reach {
    Reach {
        backward: span.backward,
        from: span.from,
        limit: span.limit,
    }
}

impl Desk {
    fn paged(&self, lines: Lines) -> Page {
        Page {
            said: lines
                .found
                .into_iter()
                .map(|line| said(&self.device, line))
                .collect(),
            more: lines.more,
        }
    }

    fn sealed(
        &self,
        room: &str,
        content: &Value,
        letter: &Letter,
        key: String,
    ) -> Answered<String> {
        if let Some(about) = &letter.about {
            writing::reseal(&self.caller, room, about, &content.to_string(), &key).told()?;
            return self.written(&key);
        }
        let mut message = Message::sealed(room, content.to_string(), key);
        message.thread.clone_from(&letter.root);
        let event = writing::sealed(&self.caller, message).told()?;
        keeping::tie(&self.caller.id, &event).told()?;
        Ok(event)
    }

    fn written(&self, key: &str) -> Answered<String> {
        let event = ledger::written(&self.caller, key).told()?;
        event.ok_or_else(|| Refusal::missing("Unknown event"))
    }
}

impl Log for Desk {
    fn page(&self, room: &str, span: Span) -> Answered<Page> {
        self.seated(room)?;
        let lines = ledger::lines(&self.caller, room, reach(span)).told()?;
        Ok(self.paged(lines))
    }

    fn said(&self, room: &str, event: &str) -> Answered<Said> {
        self.seated(room)?;
        let line = ledger::line(&self.caller, room, event).told()?;
        Ok(said(&self.device, line))
    }

    fn related(&self, room: &str, event: &str, kind: Relation, span: Span) -> Answered<Page> {
        let kind = match kind {
            Relation::Any => "",
            Relation::Reaction => "reaction",
            Relation::Edit => "edit",
            Relation::Answer => "message",
        };
        let lines = ledger::about(&self.caller, room, (event, kind), reach(span)).told()?;
        Ok(self.paged(lines))
    }

    fn threads(&self, room: &str, span: Span) -> Answered<(Vec<Thread>, bool)> {
        self.seated(room)?;
        let (found, more) = ledger::threads(&self.caller, room, reach(span)).told()?;
        let mut threads = Vec::with_capacity(found.len());
        for one in found {
            let last = Reach {
                backward: false,
                from: Some(one.last),
                limit: 1,
            };
            let latest = ledger::lines(&self.caller, room, last).told()?;
            let latest = self.paged(latest).said.pop();
            threads.push(Thread {
                root: self.said(room, &one.root)?,
                latest: latest.ok_or_else(|| Refusal::missing("Unknown event"))?,
                count: one.count,
                mine: one.mine,
            });
        }
        Ok((threads, more))
    }

    fn send(&self, room: &str, letter: &Letter, transaction: &str) -> Answered<String> {
        self.seated(room)?;
        let key = key(&self.device, transaction);
        let (text, files) = match &letter.words {
            Words::Text { text, .. } => (text.clone(), Vec::new()),
            Words::Sealed(content) => return self.sealed(room, content, letter, key),
            Words::File { id, caption } => {
                let blob = self.blob(id)?;
                keeping::used(id).told()?;
                (caption.clone(), vec![blob])
            }
        };
        let words = writing::Words {
            text,
            thread: letter.root.clone(),
            quote: letter.quoted.clone(),
            everywhere: false,
            level: String::new(),
            mentions: letter.mentions.clone(),
            nodes: Vec::new(),
            copies: Vec::new(),
            key,
        };
        let is_emote = matches!(letter.words, Words::Text { emote: true, .. });
        let sent = if is_emote {
            crate::commands::emote(&self.caller, room, &words, &words.text)
        } else {
            writing::say(&self.caller, room, &words, &files)
        };
        let sent = sent.told()?;
        sent.event.ok_or_else(|| Refusal::missing("Unknown event"))
    }

    fn edit(&self, room: &str, event: &str, text: &str, transaction: &str) -> Answered<String> {
        self.seated(room)?;
        let key = key(&self.device, transaction);
        writing::edit(&self.caller, room, event, text, &key).told()?;
        self.written(&key)
    }

    fn react(&self, room: &str, event: &str, sign: &str, transaction: &str) -> Answered<String> {
        self.seated(room)?;
        let found = chat::events(&self.caller, &[event.to_owned()]).told()?;
        let given = found
            .iter()
            .flat_map(|entry| &entry.reactions)
            .find(|given| given.key == sign)
            .and_then(|given| given.mine.clone());
        if let Some(own) = given {
            return Ok(own);
        }
        let key = key(&self.device, transaction);
        writing::react(&self.caller, room, event, sign, &key).told()?;
        self.written(&key)
    }

    fn redact(&self, room: &str, event: &str, transaction: &str) -> Answered<String> {
        self.seated(room)?;
        let key = key(&self.device, transaction);
        writing::remove(&self.caller, room, event, &key).told()?;
        if let Some(done) = ledger::written(&self.caller, &key).told()? {
            return Ok(done);
        }
        let (_, _, line) = ledger::line(&self.caller, room, event).told()?;
        line.removed
            .map(|by| by.event)
            .ok_or_else(|| Refusal::missing("Unknown event"))
    }

    fn read(&self, room: &str, event: &str, shown: bool) -> Answered<()> {
        self.seated(room)?;
        if !shown {
            return ledger::read_quietly(&self.caller, room, event).told();
        }
        let mark = Mark {
            room: room.to_owned(),
            event: event.to_owned(),
        };
        writing::read_up_to(&self.caller, vec![mark]).told()
    }

    fn typing(&self, room: &str, on: bool) -> Answered<()> {
        self.seated(room)?;
        chat::set_typing(&self.caller, room, on).told()?;
        crate::live::typing_changed(room).told()
    }
}
