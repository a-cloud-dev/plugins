use crate::messenger::{self as chat, Mark, Member, Message};
use acloud::blobs::Blob;
use acloud::prelude::*;

use crate::context::Caller;
use crate::live;
use crate::notices::{self, Told};
use crate::{alarm, mentions, threads, urgency, work};

const MOST_KEY: usize = 40;
const UNDO_SECONDS: i64 = 15;

#[data]
pub struct Hidden {
    pub event: String,
}

#[data]
#[derive(Clone, Default)]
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
    #[serde(default)]
    pub nodes: Vec<String>,
    #[serde(default)]
    pub copies: Vec<String>,
    pub key: String,
}

#[data]
#[derive(Default)]
pub struct Outcome {
    pub event: Option<String>,
    pub go: Option<String>,
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<String>,
}

fn message(room: &str, words: &Words, key: String) -> Message {
    let made = Message::text(room, words.text.trim_end(), key);
    words.mentions.iter().cloned().fold(made, Message::mention)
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

fn checked(words: &Words, has_files: bool) -> Result<()> {
    if words.key.is_empty() || words.key.len() > MOST_KEY {
        return Err(Error::invalid("problem.key"));
    }
    if words.text.trim().is_empty() && !has_files {
        return Err(Error::invalid("problem.empty"));
    }
    urgency::known(&words.level)
}

fn carrying(room: &str, words: &Words, files: &[Blob]) -> Vec<Message> {
    let caption = |at: usize| if at == 0 { words.text.trim() } else { "" };
    let key = |at: usize| format!("{}-{at}", words.key);
    let sent = files.iter().enumerate();
    let sent = sent.map(|(at, file)| (at, Message::file(room, file, caption(at), key(at))));
    let linked = words.nodes.iter().zip(files.len()..);
    let linked = linked.map(|(node, at)| (at, Message::linked(room, node, caption(at), key(at))));
    sent.chain(linked)
        .map(|(at, mut made)| {
            if at == 0 {
                made.mentions.clone_from(&words.mentions);
            }
            placed(made, words)
        })
        .collect()
}

pub fn say(caller: &Caller, room: &str, words: &Words, files: &[Blob]) -> Result<Outcome> {
    let has_files = !files.is_empty() || !words.nodes.is_empty();
    checked(words, has_files)?;
    let details = chat::open(caller, room)?;
    let members = &details.members;
    let mut words = words.clone();
    let called = mentions::called(room, &words, members)?;
    words.mentions = called.people.clone();
    let words = &words;
    let mut messages = carrying(room, words, files);
    if !has_files {
        messages.push(placed(message(room, words, words.key.clone()), words));
    }
    if words.everywhere && words.thread.is_some() && !has_files {
        let mut again = message(room, words, format!("{}-all", words.key));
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
        threads::answered(caller, room, root, &called)?;
    } else if let Some(event) = sent.first() {
        threads::begun(room, event, &called)?;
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
        event: sent.first().cloned(),
        events: sent,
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
    let named = &words.mentions;
    let told = |kind| Told {
        kind,
        room,
        event,
        root: words.thread.as_deref(),
        sign: "",
        words: &words.text,
    };
    notices::tell(caller, named, &told("mention"))?;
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

pub fn reseal(caller: &Caller, room: &str, event: &str, content: &str, key: &str) -> Result<()> {
    chat::reseal(caller, room, event, content, key)?;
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
    chat::unfile(event)?;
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
