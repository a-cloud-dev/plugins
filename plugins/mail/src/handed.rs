use acloud::blobs::Blob;
use acloud::pages::{Answer, Presentation};
use acloud::prelude::*;

use crate::conversation::{Attached, Conversation};
use crate::shown;

const MOST_FILES: usize = 20;
const MOST_AT_ONCE: u64 = 24 * 1024 * 1024;

pub struct Handed {
    key: String,
    picture: bool,
    blob: Blob,
}

struct Room {
    files: usize,
    bytes: u64,
}

impl Room {
    fn takes(&mut self, file: &Attached, is_held: bool, is_first: bool) -> bool {
        let needed = if file.picture { 2 } else { 1 };
        let is_dear = !is_held && file.size > self.bytes;
        if self.files < needed || (is_dear && !is_first) {
            return false;
        }
        self.files -= needed;
        if !is_held {
            self.bytes = self.bytes.saturating_sub(file.size);
        }
        true
    }
}

pub fn choose(person: &str, open: &mut Conversation, wanted: &str) -> Result<Vec<Handed>> {
    let bodies = open.messages.iter_mut().filter_map(|message| {
        let body = message.body.as_mut()?;
        Some((message.id.as_str(), &mut body.files))
    });
    let mut all: Vec<(&str, &mut Attached)> = bodies
        .flat_map(|(id, files)| files.iter_mut().map(move |file| (id, file)))
        .collect();
    all.sort_by_key(|(_, file)| (file.key != wanted, !file.inside));
    let mut room = Room {
        files: MOST_FILES,
        bytes: MOST_AT_ONCE,
    };
    let mut handed: Vec<Handed> = Vec::new();
    for (message, file) in all {
        let part = i32::try_from(file.index)?;
        let held = shown::held(person, message, part)?;
        if file.huge || !room.takes(file, held.is_some(), handed.is_empty()) {
            continue;
        }
        let blob = match held {
            Some(blob) => blob,
            None => shown::unpack(person, message, part)?,
        };
        file.ready = true;
        handed.push(Handed {
            key: file.key.clone(),
            picture: file.picture,
            blob,
        });
    }
    Ok(handed)
}

pub fn give(mut answer: Answer, files: &[Handed]) -> Answer {
    for file in files {
        answer = answer.file(&file.key, &file.blob, Presentation::Download);
        if file.picture {
            let key = format!("{}-picture", file.key);
            answer = answer.file(&key, &file.blob, Presentation::Inline);
        }
    }
    answer
}
