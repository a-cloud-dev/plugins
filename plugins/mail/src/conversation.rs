use acloud::pages::{Answer, Presentation};
use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::doc;
use crate::filters;
use crate::listing::Sight;
use crate::mailbox::{self, Contact, Head, Kind, Letter, Part};
use crate::people;
use crate::shown;

const OPENED: usize = 6;
const MOST_FILES: usize = 12;
const LARGEST_SHOWN: u64 = 20 * 1024 * 1024;

#[data]
#[derive(Clone)]
pub struct Attached {
    pub index: u32,
    pub name: String,
    pub media_type: String,
    pub size: u64,
    pub picture: bool,
    pub key: String,
}

#[data]
pub struct Body {
    pub text: Value,
    pub trimmed: Option<Value>,
    pub files: Vec<Attached>,
    pub reply_to: Vec<Contact>,
    pub bcc: Vec<Contact>,
    pub rich: bool,
    pub cut: bool,
    pub unsubscribe: Option<String>,
    pub message_id: String,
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
    pub body: Option<Body>,
}

#[data]
pub struct Conversation {
    pub id: String,
    pub subject: String,
    pub labels: Vec<String>,
    pub messages: Vec<Message>,
    pub hidden: u32,
    pub muted: bool,
    pub until: Option<Timestamp>,
    pub inbox: bool,
    pub away: Option<Kind>,
    pub with_files: bool,
}

fn attached(message: &str, part: &Part) -> Attached {
    let shown = ["image/png", "image/jpeg", "image/gif", "image/webp"];
    Attached {
        index: part.index,
        name: part.name.clone(),
        media_type: part.media_type.clone(),
        size: part.size,
        picture: shown.contains(&part.media_type.as_str()),
        key: format!("{message}-{}", part.index),
    }
}

fn unsubscribe(letter: &Letter) -> Option<String> {
    let html = letter.html.as_deref()?;
    let lower = html.to_ascii_lowercase();
    let words = ["unsubscribe", "abmelden", "abbestellen"];
    for (at, _) in lower.match_indices("<a ") {
        let end = lower[at..].find("</a>").map_or(lower.len(), |end| at + end);
        let link = &lower[at..end];
        if !words.iter().any(|word| link.contains(word)) {
            continue;
        }
        let start = link.find("href=\"").map(|start| at + start + 6)?;
        let close = html[start..].find('"')?;
        let to = html[start..start + close].replace("&amp;", "&");
        if to.starts_with("https://") && to.len() < 2000 {
            return Some(to);
        }
    }
    None
}

fn body(letter: Letter) -> Body {
    let (own, quoted) = doc::split(&letter.text);
    Body {
        text: doc::from_text(own),
        trimmed: (!quoted.trim().is_empty()).then(|| doc::from_text(quoted)),
        files: letter
            .parts
            .iter()
            .map(|part| attached(&letter.head.id, part))
            .collect(),
        unsubscribe: unsubscribe(&letter),
        rich: letter.html.is_some(),
        cut: letter.cut,
        message_id: letter.message_id.unwrap_or_default(),
        reply_to: letter.reply_to,
        bcc: letter.bcc,
    }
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

pub fn load(sight: &Sight<'_>, talk: &str, more: &[String]) -> Result<Option<Conversation>> {
    let mut heads = mailbox::heads(&[talk.to_owned()])?;
    if heads.is_empty() {
        return Ok(None);
    }
    heads.sort_by_key(|head| (head.at, head.id.parse::<i64>().unwrap_or(0)));
    let (heads, hidden) = visible(sight, heads);
    let mut letters = mailbox::letters(&opened(sight, &heads, more))?;
    let blocks = filters::own(&sight.me.id)?;
    let mut labels: Vec<String> = Vec::new();
    let inbox = sight.folders.of(Kind::Inbox)?;
    let subject = heads
        .iter()
        .map(|head| head.subject.clone())
        .find(|one| !one.is_empty());
    let is_inbox = heads.iter().any(|head| head.is_in(inbox));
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
        let place = letters.iter().position(|letter| letter.head.id == head.id);
        let letter = place.map(|place| letters.swap_remove(place));
        messages.push(Message {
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
            preview: head.preview,
            labels: head.labels,
            body: letter.map(body),
            id: head.id,
        });
    }
    Ok(Some(Conversation {
        id: talk.to_owned(),
        subject: subject.unwrap_or_default(),
        labels,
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
    let files = bodies
        .flatten()
        .filter(|(_, file)| file.size <= LARGEST_SHOWN);
    for (message, file) in files.take(MOST_FILES) {
        let blob = shown::blob(person, message, file.index as i32)?;
        answer = answer.file(&file.key, &blob, Presentation::Download);
        if file.picture {
            let key = format!("{}-picture", file.key);
            answer = answer.file(&key, &blob, Presentation::Inline);
        }
    }
    Ok(answer)
}
