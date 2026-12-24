use std::collections::BTreeSet;

use crate::messenger::{self as chat, Mark, Member, Message};
use acloud::blobs::Blob;
use acloud::prelude::*;

use crate::context::Caller;
use crate::live;
use crate::notices::{self, Told};
use crate::{alarm, threads, urgency, work};

const MOST_KEY: usize = 40;
const MOST_CALLED: usize = 1000;
const UNDO_SECONDS: i64 = 15;

#[data]
pub struct Hidden {
    pub event: String,
}

#[data]
#[derive(Default)]
pub struct Words {
    pub text: String,
    pub thread: Option<String>,
    pub quote: Option<String>,
    #[serde(default)]
    pub everywhere: bool,
    #[serde(default)]
    pub level: String,
    #[serde(skip)]
    pub mentions: Vec<String>,
    pub key: String,
}

#[data]
#[derive(Default)]
pub struct Outcome {
    pub event: Option<String>,
    pub go: Option<String>,
    pub note: Option<String>,
}

pub fn calls_everybody(text: &str) -> bool {
    ["@channel", "@here", "@everyone", "@team"]
        .iter()
        .any(|word| holds_name(text, word))
}

pub fn mentioned<'m>(text: &str, members: &'m [Member]) -> Vec<&'m Member> {
    let everybody = calls_everybody(text);
    members
        .iter()
        .filter(|member| member.is_inside())
        .filter(|member| everybody || holds_name(text, &format!("@{}", member.name)))
        .take(MOST_CALLED)
        .collect()
}

pub fn holds_name(text: &str, name: &str) -> bool {
    text.match_indices(name).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + name.len()..].chars().next();
        !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
    })
}

fn called(words: &Words, members: &[Member]) -> Vec<String> {
    let named = mentioned(&words.text, members).into_iter();
    let chosen = members
        .iter()
        .filter(|member| member.is_inside() && words.mentions.contains(&member.person));
    let all: BTreeSet<String> = named
        .chain(chosen)
        .map(|member| member.person.clone())
        .collect();
    all.into_iter().take(MOST_CALLED).collect()
}

fn message(room: &str, words: &Words, members: &[Member], key: String) -> Message {
    let made = Message::text(room, words.text.trim_end(), key);
    called(words, members)
        .into_iter()
        .fold(made, Message::mention)
}

fn placed(mut message: Message, words: &Words) -> Message {
    if let Some(root) = &words.thread {
        message = message.in_thread(root.clone());
    }
    if let Some(quote) = &words.quote {
        message = message.reply_to(quote.clone());
    }
    message
}

pub fn say(caller: &Caller, room: &str, words: &Words, files: &[Blob]) -> Result<Outcome> {
    if words.key.is_empty() || words.key.len() > MOST_KEY {
        return Err(Error::invalid("problem.key"));
    }
    if words.text.trim().is_empty() && files.is_empty() {
        return Err(Error::invalid("problem.empty"));
    }
    urgency::known(&words.level)?;
    let details = chat::open(caller, room)?;
    let members = &details.members;
    let mut messages: Vec<Message> = files
        .iter()
        .enumerate()
        .map(|(at, file)| {
            let caption = if at == 0 { words.text.trim() } else { "" };
            let mut made = Message::file(room, file, caption, format!("{}-{at}", words.key));
            if at == 0 {
                made.mentions = called(words, members);
            }
            placed(made, words)
        })
        .collect();
    if files.is_empty() {
        messages.push(placed(
            message(room, words, members, words.key.clone()),
            words,
        ));
    }
    if words.everywhere && words.thread.is_some() && files.is_empty() {
        let mut again = message(room, words, members, format!("{}-all", words.key));
        again.reply_to = words.thread.clone();
        messages.push(again);
    }
    let sent = chat::send(caller, &messages)?;
    chat::set_typing(caller, room, false)?;
    urgency::mark(room, &sent, &words.level)?;
    if words.thread.is_none() {
        answered(caller, &[room.to_owned()], &sent)?;
    }

    forget_draft(&caller.id, room, words.thread.as_deref())?;
    if let Some(root) = &words.thread {
        threads::answered(caller, room, root, &words.text, members)?;
    } else if let Some(event) = sent.first() {
        threads::begun(room, event, &words.text, members)?;
    }
    if words.level == "urgent"
        && let Some(event) = sent.first()
    {
        alarm::begin(caller, &details, event)?;
    }
    if let Some(event) = sent.first() {
        tell(caller, room, words, event, members)?;
    }
    live::room_changed(room)?;
    Ok(Outcome {
        event: sent.into_iter().next(),
        ..Outcome::default()
    })
}

pub fn sealed(caller: &Caller, message: Message) -> Result<String> {
    let room = message.room.clone();
    let is_answer = message.thread.is_some();
    let sent = chat::send(caller, &[message])?;
    chat::set_typing(caller, &room, false)?;
    if !is_answer {
        answered(caller, std::slice::from_ref(&room), &sent)?;
    }
    live::room_changed(&room)?;
    sent.into_iter().next().ok_or_else(Error::not_found)
}

pub fn answered(caller: &Caller, rooms: &[String], sent: &[String]) -> Result<()> {
    let marks = if rooms.len() == sent.len() {
        rooms.iter().zip(sent).map(mark).collect()
    } else {
        rooms
            .first()
            .zip(sent.last())
            .map(mark)
            .into_iter()
            .collect()
    };
    read_up_to(caller, marks)
}

fn mark((room, event): (&String, &String)) -> Mark {
    Mark {
        room: room.clone(),
        event: event.clone(),
    }
}

fn tell(caller: &Caller, room: &str, words: &Words, event: &str, members: &[Member]) -> Result<()> {
    let named = called(words, members);
    let told = |kind| Told {
        kind,
        room,
        event,
        root: words.thread.as_deref(),
        sign: "",
        words: &words.text,
    };
    notices::tell(caller, &named, &told("mention"))?;
    let mut answered = match &words.thread {
        Some(root) => threads::followers(root)?,
        None => Vec::new(),
    };
    if let Some(quote) = &words.quote {
        let found = chat::events(caller, std::slice::from_ref(quote))?;
        let same = found.into_iter().filter(|entry| entry.room == room);
        answered.extend(same.map(|entry| entry.person));
    }
    answered.sort();
    answered.dedup();
    answered.retain(|person| {
        !named.contains(person)
            && members
                .iter()
                .any(|member| member.is_inside() && member.person == *person)
    });
    notices::tell(caller, &answered, &told("answer"))
}

pub fn edit(caller: &Caller, room: &str, event: &str, text: &str, key: &str) -> Result<()> {
    if text.trim().is_empty() {
        return Err(Error::invalid("problem.empty"));
    }
    if crate::polls::is_poll(event)? {
        return Err(Error::invalid("problem.poll"));
    }
    chat::edit(caller, room, event, text.trim_end(), key)?;
    live::room_changed(room)
}

pub fn remove(caller: &Caller, room: &str, event: &str, key: &str) -> Result<()> {
    chat::redact(caller, room, event, key)?;
    tidy(room, event)
}

pub fn hide(caller: &Caller, room: &str, event: &str, key: &str) -> Result<()> {
    if !chat::hide(caller, room, event, key)? {
        return Ok(());
    }
    let at = Timestamp::from_unix_seconds(Timestamp::now().unix_seconds() + UNDO_SECONDS);
    work::CLEAR.at(at).key(event.to_owned()).enqueue(&Hidden {
        event: event.to_owned(),
    })
}

pub fn restore(caller: &Caller, room: &str, event: &str) -> Result<()> {
    chat::restore(caller, room, event)?;
    work::CLEAR.cancel(event).map(drop)
}

pub fn clear(hidden: &Hidden) -> Result<()> {
    match chat::clear(&hidden.event)? {
        Some(room) => tidy(&room, &hidden.event),
        None => Ok(()),
    }
}

fn tidy(room: &str, event: &str) -> Result<()> {
    acloud::db::statement(r#"DELETE FROM "pin" WHERE "room" = $1 AND "event" = $2"#)
        .bind(room.to_owned())
        .bind(event.to_owned())
        .execute()?;
    acloud::db::statement(r#"UPDATE "saved" SET "words" = '' WHERE "event" = $1"#)
        .bind(event.to_owned())
        .execute()?;
    alarm::forget(event)?;
    urgency::forget(event)?;
    crate::polls::forget(event)?;
    crate::origins::forget(event)?;
    notices::forget_event(event)?;
    crate::programs::untie(event)?;
    live::room_changed(room)
}

pub fn react(caller: &Caller, room: &str, event: &str, reaction: &str, key: &str) -> Result<()> {
    let found = chat::events(caller, &[event.to_owned()])?;
    let entry = found
        .into_iter()
        .find(|entry| entry.room == room)
        .ok_or_else(Error::not_found)?;
    let own = entry
        .reactions
        .iter()
        .find(|given| given.key == reaction)
        .and_then(|given| given.mine.clone());
    let is_new = own.is_none();
    match own {
        Some(given) => chat::redact(caller, room, &given, key)?,
        None => chat::react(caller, room, event, reaction, key)?,
    }
    notices::reacted(caller, &entry, reaction, is_new)?;
    live::room_changed(room)
}

pub fn read_up_to(caller: &Caller, marks: Vec<Mark>) -> Result<()> {
    if marks.is_empty() {
        return Ok(());
    }
    let rooms: Vec<String> = marks.iter().map(|mark| mark.room.clone()).collect();
    let read = rooms.clone();
    chat::mark_read(caller, &marks)?;
    acloud::db::statement(
        r#"UPDATE "placement" SET "unread_from" = NULL WHERE "person" = $1 AND "unread_from" IS NOT NULL
            AND "room" = ANY(ARRAY(SELECT jsonb_array_elements_text($2::jsonb)))"#,
    )
    .bind(caller.id.clone())
    .bind(Json(rooms))
    .execute()?;
    alarm::heard(&caller.id, &read)?;
    notices::seen_in(&caller.id, &read)?;
    live::inbox_changed(&caller.id)
}

pub fn keep_draft(me: &str, room: &str, thread: Option<&str>, text: &str) -> Result<()> {
    if text.trim().is_empty() {
        return forget_draft(me, room, thread);
    }
    acloud::db::statement(
        r#"INSERT INTO "draft" ("person", "room", "thread", "text", "changed_at") VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT ("person", "room", "thread") DO UPDATE
            SET "text" = excluded."text", "changed_at" = excluded."changed_at""#,
    )
    .bind(me.to_owned())
    .bind(room.to_owned())
    .bind(thread.unwrap_or_default().to_owned())
    .bind(text.chars().take(20_000).collect::<String>())
    .bind(Timestamp::now())
    .execute()
    .map(drop)
}

pub fn forget_draft(me: &str, room: &str, thread: Option<&str>) -> Result<()> {
    acloud::db::statement(
        r#"DELETE FROM "draft" WHERE "person" = $1 AND "room" = $2 AND "thread" = $3"#,
    )
    .bind(me.to_owned())
    .bind(room.to_owned())
    .bind(thread.unwrap_or_default().to_owned())
    .execute()
    .map(drop)
}

pub fn forward(
    caller: &Caller,
    room: &str,
    event: String,
    to: &[String],
    text: &str,
    key: &str,
) -> Result<()> {
    if to.is_empty() || to.len() > 10 || key.is_empty() || key.len() > MOST_KEY {
        return Err(Error::invalid("problem.nobody"));
    }
    let entry = chat::events(caller, &[event])?
        .into_iter()
        .find(|entry| entry.room == room && !entry.redacted)
        .ok_or_else(Error::not_found)?;
    let said: Vec<String> = entry
        .text()
        .lines()
        .map(|line| format!("> {line}"))
        .collect();
    let head = format!("> *{}*\n{}", entry.sender_name, said.join("\n"));
    let body = if text.trim().is_empty() {
        head
    } else {
        format!("{}\n{head}", text.trim())
    };
    let messages: Vec<Message> = to
        .iter()
        .enumerate()
        .map(|(at, target)| match &entry.file {
            Some(file) => Message::file(target, file, body.clone(), format!("{key}-{at}")),
            None => Message::text(target, body.clone(), format!("{key}-{at}")),
        })
        .collect();
    let sent = chat::send(caller, &messages)?;
    crate::origins::keep(&entry, to, &sent)?;
    answered(caller, to, &sent)?;
    for target in to {
        live::room_changed(target)?;
    }
    live::inbox_changed(&caller.id)
}
