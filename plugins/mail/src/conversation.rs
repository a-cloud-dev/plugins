use std::collections::BTreeMap;

use acloud::pages::{Answer, Presentation};
use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::category;
use crate::doc;
use crate::drawn;
use crate::farewell;
use crate::filters;
use crate::invitation;
use crate::listing::Sight;
use crate::mailbox::{self, Contact, Head, Kind, Letter, Part};
use crate::peek;
use crate::people;
use crate::proof::{Outcome, Proof};
use crate::shown;
use crate::subscriptions;
use crate::tables::Filter;
use crate::twins::twins;

const OPENED: usize = 6;
const MOST_DRAWN: usize = 600_000;
const LEAST_DRAWN: usize = 20_000;
const MOST_FILES: usize = 20;
const LARGEST_SHOWN: u64 = 20 * 1024 * 1024;

#[data]
#[derive(Clone)]
pub struct Attached {
    pub index: u32,
    pub name: String,
    pub media_type: String,
    pub size: u64,
    pub picture: bool,
    pub inside: bool,
    pub readable: bool,
    pub key: String,
}

#[data]
pub struct Origin {
    pub from: String,
    pub mailed: String,
    pub signed: String,
    pub forged: bool,
    pub open: bool,
}

#[data]
pub struct Leave {
    pub link: String,
    pub at_once: bool,
    pub state: String,
}

#[data]
pub struct Body {
    pub files: Vec<Attached>,
    pub reply_to: Vec<Contact>,
    pub bcc: Vec<Contact>,
    pub unsubscribe: Option<Leave>,
    pub message_id: String,
    pub invitation: Option<u32>,
    pub origin: Option<Origin>,
    pub blocks: Vec<Value>,
    pub hidden: u32,
    pub cut: bool,
}

#[data]
pub struct Message {
    pub id: String,
    pub from: Contact,
    pub to: Vec<Contact>,
    pub cc: Vec<Contact>,
    pub mine: bool,
    pub at: Timestamp,
    pub read: bool,
    pub starred: bool,
    pub draft: bool,
    pub leaving: bool,
    pub kind: Kind,
    pub preview: String,
    pub files: bool,
    pub labels: Vec<String>,
    pub blocked: bool,
    pub twin: String,
    pub body: Option<Body>,
}

#[data]
pub struct Conversation {
    pub id: String,
    pub subject: String,
    pub labels: Vec<String>,
    pub category: String,
    pub messages: Vec<Message>,
    pub hidden: u32,
    pub muted: bool,
    pub until: Option<Timestamp>,
    pub inbox: bool,
    pub away: Option<Kind>,
    pub with_files: bool,
}

fn attached(message: &str, part: &Part, pictures: &[u32]) -> Attached {
    let shown = ["image/png", "image/jpeg", "image/gif", "image/webp"];
    let is_picture = shown.contains(&part.media_type.as_str());
    let is_near = is_picture && part.size <= LARGEST_SHOWN;
    Attached {
        inside: is_near && pictures.contains(&part.index),
        index: part.index,
        name: part.name.clone(),
        media_type: part.media_type.clone(),
        size: part.size,
        picture: is_picture,
        readable: peek::is_text(&part.name, &part.media_type),
        key: format!("{message}-{}", part.index),
    }
}

fn origin(proof: &Proof) -> Origin {
    let mailed = match proof.spf == Outcome::Pass {
        true => proof.mailed.clone(),
        false => String::new(),
    };
    Origin {
        from: proof.from.clone(),
        mailed,
        signed: proof.signed.clone(),
        forged: proof.is_forged(),
        open: proof.is_open(),
    }
}

fn leave(letter: &Letter) -> Result<Option<Leave>> {
    let Some(way) = subscriptions::way_out(letter)? else {
        return Ok(None);
    };
    let said = farewell::to(&mailbox::person()?, &letter.from.address)?;
    Ok(Some(Leave {
        link: way.link,
        at_once: way.at_once,
        state: said.map_or_else(String::new, |said| said.state),
    }))
}

fn body(letter: Letter, room: &mut usize) -> Result<Body> {
    let drawn = mailbox::drawn(&letter.head.id, (*room).min(drawn::ROOM))?;
    let size: usize = drawn.blocks.iter().map(|one| one.to_string().len()).sum();
    *room = room.saturating_sub(size).max(LEAST_DRAWN);
    Ok(Body {
        files: letter
            .parts
            .iter()
            .filter(|part| !invitation::is_twin(part, &letter.parts))
            .map(|part| attached(&letter.head.id, part, &drawn.pictures))
            .collect(),
        invitation: invitation::among(&letter.parts),
        origin: letter.proof.as_ref().map(origin),
        unsubscribe: leave(&letter)?,
        message_id: letter.message_id.unwrap_or_default(),
        reply_to: letter.reply_to,
        bcc: letter.bcc,
        blocks: drawn.blocks,
        hidden: drawn.hidden,
        cut: drawn.is_cut,
    })
}

fn bodies(ids: &[String]) -> Result<BTreeMap<String, Body>> {
    let mut room = MOST_DRAWN;
    let mut found = BTreeMap::new();
    for letter in mailbox::letters(ids)?.into_iter().rev() {
        found.insert(letter.head.id.clone(), body(letter, &mut room)?);
    }
    Ok(found)
}

fn kind_of(sight: &Sight<'_>, head: &Head) -> Kind {
    let mut kinds = head.folders.iter().filter_map(|id| sight.folders.get(id));
    kinds.next().map_or(Kind::Folder, |folder| folder.kind)
}

fn visible(sight: &Sight<'_>, heads: Vec<Head>) -> (Vec<Head>, u32) {
    let all_away = heads.iter().all(|head| sight.is_away(head));
    if all_away {
        return (heads, 0);
    }
    let (away, kept): (Vec<Head>, Vec<Head>) =
        heads.into_iter().partition(|head| sight.is_away(head));
    (kept, u32::try_from(away.len()).unwrap_or(0))
}

fn opened(sight: &Sight<'_>, heads: &[Head], more: &[String]) -> Vec<String> {
    let last = heads.iter().rev().find(|head| !sight.is_draft(head));
    let unread = heads.iter().filter(|head| !head.read && !head.draft);
    let mut ids: Vec<String> = more.to_vec();
    ids.retain(|id| heads.iter().any(|head| head.id == *id));
    for head in last.into_iter().chain(unread.rev().take(OPENED)) {
        if !ids.contains(&head.id) {
            ids.push(head.id.clone());
        }
    }
    ids.truncate(mailbox::LETTERS_AT_ONCE);
    ids
}

fn message(
    sight: &Sight<'_>,
    blocks: &[Filter],
    head: Head,
    body: Option<Body>,
) -> Result<Message> {
    Ok(Message {
        from: Contact {
            name: people::shown(&head.sender, &head.address),
            address: head.address.clone(),
        },
        to: people::read(&head.recipients),
        cc: people::read(&head.copies),
        mine: sight.me.is(&head.address),
        at: head.at,
        read: head.read,
        starred: head.starred,
        draft: sight.is_draft(&head),
        leaving: sight.leaving.contains(&head.id),
        kind: kind_of(sight, &head),
        files: head.files,
        blocked: blocks
            .iter()
            .any(|one| filters::is_blocked(one, &head.address)),
        preview: doc::lead(&head.preview).to_owned(),
        labels: head.labels,
        twin: String::new(),
        body,
        id: head.id,
    })
}

pub fn load(sight: &Sight<'_>, talk: &str, more: &[String]) -> Result<Option<Conversation>> {
    let mut heads = mailbox::heads(&[talk.to_owned()])?;
    if heads.is_empty() {
        return Ok(None);
    }
    heads.sort_by_key(|head| (head.at, head.id.parse::<i64>().unwrap_or(0)));
    let (mut heads, hidden) = visible(sight, heads);
    let double = twins(sight.me, sight.folders, &heads);
    heads.retain(|head| !double.iter().any(|twin| twin.sent == head.id));
    let mut bodies = bodies(&opened(sight, &heads, more))?;
    let blocks = filters::own(&sight.me.id)?;
    let mut labels: Vec<String> = Vec::new();
    let inbox = sight.folders.of(Kind::Inbox)?;
    let subject = heads
        .iter()
        .map(|head| head.subject.clone())
        .find(|one| !one.is_empty());
    let is_inbox = heads.iter().any(|head| head.is_in(inbox));
    let category = heads.iter().find_map(category::of).unwrap_or("primary");
    let category = category.to_owned();
    let away = heads.last().filter(|head| sight.is_away(head));
    let away = away.map(|head| kind_of(sight, head));
    let mut messages = Vec::with_capacity(heads.len());
    for head in heads {
        for label in head
            .labels
            .iter()
            .filter(|label| !label.starts_with(['$', '\\']))
        {
            if !labels.contains(label) {
                labels.push(label.clone());
            }
        }
        let body = bodies.remove(&head.id);
        messages.push(message(sight, &blocks, head, body)?);
    }
    for twin in double {
        let shown = messages.iter_mut().find(|one| one.id == twin.received);
        if let Some(shown) = shown {
            shown.twin = twin.sent;
        }
    }
    Ok(Some(Conversation {
        id: talk.to_owned(),
        subject: subject.unwrap_or_default(),
        labels,
        category,
        hidden,
        muted: sight.muted.contains(talk),
        until: sight.snoozed.get(talk).copied(),
        inbox: is_inbox,
        away,
        with_files: false,
        messages,
    }))
}

pub fn show_files(mut answer: Answer, person: &str, conversation: &Conversation) -> Result<Answer> {
    let bodies = conversation.messages.iter().filter_map(|message| {
        let body = message.body.as_ref()?;
        Some(
            body.files
                .iter()
                .map(move |file| (message.id.as_str(), file)),
        )
    });
    let near = bodies.flatten();
    let near = near.filter(|(_, file)| file.size <= LARGEST_SHOWN);
    let (inside, below): (Vec<_>, Vec<_>) = near.partition(|(_, file)| file.inside);
    let mut room = MOST_FILES;
    for (message, file) in inside.into_iter().chain(below) {
        let needed = if file.picture { 2 } else { 1 };
        if room < needed {
            break;
        }
        room -= needed;
        let blob = shown::blob(person, message, file.index as i32)?;
        answer = answer.file(&file.key, &blob, Presentation::Download);
        if file.picture {
            let key = format!("{}-picture", file.key);
            answer = answer.file(&key, &blob, Presentation::Inline);
        }
    }
    Ok(answer)
}
