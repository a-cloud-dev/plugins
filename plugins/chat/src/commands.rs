use crate::messenger::{self as chat, MembershipChange, Message, Notify, Settings};
use acloud::prelude::*;

use crate::channels::{self, Talking, channel_name};
use crate::context::Caller;
use crate::linked::encoded;
use crate::writing::{Outcome, Words, say};
use crate::{live, shelf};
use crate::{meetings, people};

fn noted(note: &str) -> Outcome {
    Outcome {
        note: Some(note.to_owned()),
        ..Outcome::default()
    }
}

fn going(path: &str) -> Outcome {
    Outcome {
        go: Some(path.to_owned()),
        ..Outcome::default()
    }
}

fn person_and_rest(rest: &str) -> (&str, &str) {
    let rest = rest.trim();
    if let Some(quoted) = rest
        .strip_prefix("@\"")
        .and_then(|text| text.split_once('"'))
    {
        return (quoted.0, quoted.1.trim());
    }
    rest.split_once(char::is_whitespace).unwrap_or((rest, ""))
}

pub fn emote(caller: &Caller, room: &str, words: &Words, text: &str) -> Result<Outcome> {
    if text.is_empty() {
        return Err(Error::invalid("problem.empty"));
    }
    let mut message = Message::emote(room, text, words.key.clone());
    message.thread = words.thread.clone();
    let is_main = message.thread.is_none();
    let sent = chat::send(caller, &[message])?;
    if is_main {
        crate::writing::answered(caller, &[room.to_owned()], &sent)?;
    }
    crate::writing::forget_draft(&caller.id, room, words.thread.as_deref())?;
    live::room_changed(room)?;
    Ok(Outcome {
        event: sent.into_iter().next(),
        ..Outcome::default()
    })
}

fn members_named(caller: &Caller, room: &str, name: &str) -> Result<Vec<String>> {
    let wanted = name.trim().trim_start_matches('@').to_lowercase();
    let members = chat::open(caller, room)?.members;
    let of = |fits: &dyn Fn(&str) -> bool| -> Vec<String> {
        let found = members.iter().filter(|one| fits(&one.name.to_lowercase()));
        found.map(|one| one.person.clone()).collect()
    };
    let exact = of(&|name| name == wanted);
    if exact.is_empty() && !wanted.is_empty() {
        return Ok(of(&|name| name.starts_with(&wanted)));
    }
    Ok(exact)
}

fn change_room(caller: &Caller, room: &str, changes: &Settings) -> Result<()> {
    chat::set_room(caller, room, changes)?;
    if let Some(name) = &changes.name {
        channels::describe(caller, room, |channel| channel.name.clone_from(name))?;
    }
    live::room_changed(room)
}

fn message_to(caller: &Caller, words: &Words, rest: &str) -> Result<Outcome> {
    let (name, text) = person_and_rest(rest);
    let person = people::named(caller, name)?;
    let room = channels::talk_to(
        caller,
        Talking {
            people: vec![person.id],
            key: words.key.clone(),
            ..Talking::default()
        },
    )?;
    if !text.is_empty() {
        let sent = Words {
            text: text.to_owned(),
            thread: None,
            quote: None,
            everywhere: false,
            level: String::new(),
            mentions: Vec::new(),
            nodes: Vec::new(),
            copies: Vec::new(),
            key: words.key.clone(),
        };
        say(caller, &room, &sent, &[])?;
    }
    Ok(going(&format!("/c/{room}")))
}

fn presence_of(name: &str) -> &str {
    match name.to_lowercase().as_str() {
        "busy" => "busy",
        "dnd" => "dnd",
        "brb" => "back",
        "away" => "away",
        "offline" => "offline",
        _ => "available",
    }
}

fn mute(caller: &Caller, room: &str) -> Result<Outcome> {
    let muted = chat::open(caller, room)?.notify == Notify::Nothing;
    let next = if muted {
        Notify::Everything
    } else {
        Notify::Nothing
    };
    chat::set_notify(caller, room, next)?;
    shelf::mute(caller, room, !muted)?;
    live::room_changed(room)?;
    Ok(noted(if muted { "note.unmuted" } else { "note.muted" }))
}

fn typed(text: &str) -> Option<(String, &str)> {
    let typed = text.trim().strip_prefix('/')?;
    let (name, rest) = typed.split_once(char::is_whitespace).unwrap_or((typed, ""));
    let is_name = name.starts_with(char::is_alphabetic) && !name.contains('/');
    is_name.then(|| (name.to_lowercase(), rest.trim()))
}

fn page_of(name: &str, room: &str) -> Option<String> {
    let page = match name {
        "call" => format!("/call/{room}"),
        "files" => format!("/c/{room}?panel=files"),
        "participants" => format!("/c/{room}?panel=members"),
        "teams" | "calls" | "meetings" | "people" => format!("/{name}"),
        "saved" => "/later".to_owned(),
        "mentions" | "activity" => "/activity".to_owned(),
        "browse" | "channels" => "/channels".to_owned(),
        _ => return None,
    };
    Some(page)
}

fn rename(caller: &Caller, room: &str, wanted: &str) -> Result<Outcome> {
    let name = channel_name(wanted);
    if name.is_empty() {
        return Err(Error::invalid("problem.channelName"));
    }
    let changes = Settings {
        name: Some(name),
        ..Settings::default()
    };
    change_room(caller, room, &changes)?;
    Ok(noted("note.renamed"))
}

fn describe(caller: &Caller, room: &str, topic: &str) -> Result<Outcome> {
    let changes = Settings {
        topic: Some(topic.to_owned()),
        ..Settings::default()
    };
    change_room(caller, room, &changes)?;
    Ok(noted("note.topic"))
}

fn invite(caller: &Caller, room: &str, name: &str) -> Result<Outcome> {
    let person = people::named(caller, name)?;
    chat::change_membership(caller, room, &person.id, MembershipChange::Add)?;
    live::room_changed(room)?;
    Ok(noted("note.invited"))
}

fn remove(caller: &Caller, room: &str, name: &str) -> Result<Outcome> {
    match members_named(caller, room, name)?.as_slice() {
        [] => Err(Error::invalid("problem.unknownPerson")),
        [person] => {
            crate::members::remove(caller, room, person)?;
            Ok(noted("note.removed"))
        }
        _ => {
            let name = encoded(name.trim().trim_start_matches('@'));
            Ok(going(&format!("/c/{room}?panel=members&find={name}")))
        }
    }
}

fn shrug(caller: &Caller, room: &str, words: &Words, rest: &str) -> Result<Outcome> {
    let shrugged = Words {
        text: format!("{rest} ¯\\_(ツ)_/¯").trim().to_owned(),
        thread: words.thread.clone(),
        quote: words.quote.clone(),
        everywhere: false,
        level: words.level.clone(),
        mentions: Vec::new(),
        nodes: Vec::new(),
        copies: Vec::new(),
        key: words.key.clone(),
    };
    say(caller, room, &shrugged, &[])
}

fn meet(caller: &Caller, title: &str, key: String) -> Result<Outcome> {
    let title = if title.is_empty() {
        caller.name.as_str()
    } else {
        title
    };
    let made = meetings::begin(caller, title, key)?;
    Ok(going(&format!("/call/{}", made.room)))
}

fn done(caller: &Caller, room: &str, words: &Words, name: &str, rest: &str) -> Result<Outcome> {
    match name {
        "me" => emote(caller, room, words, rest),
        "shrug" => shrug(caller, room, words, rest),
        "topic" | "description" => describe(caller, room, rest),
        "rename" => rename(caller, room, rest),
        "invite" => invite(caller, room, rest),
        "remove" | "kick" => remove(caller, room, rest),
        "leavechat" | "leave" => {
            chat::leave(caller, room)?;
            crate::calls::shut_out(room, &caller.id)?;
            crate::alarm::heard(&caller.id, &[room.to_owned()])?;
            Ok(going("/"))
        }
        "mute" | "unmute" => mute(caller, room),
        "msg" | "dm" => message_to(caller, words, rest),
        "available" | "active" | "busy" | "dnd" | "brb" | "away" | "offline" => {
            people::set_presence(caller, presence_of(name))?;
            Ok(noted("note.presence"))
        }
        "meetnow" => meet(caller, rest, words.key.clone()),
        "star" => {
            shelf::star(caller, room, true)?;
            Ok(noted("note.starred"))
        }
        _ => Err(Error::invalid("problem.command")),
    }
}

pub fn run(caller: &Caller, room: &str, words: &Words) -> Result<Option<Outcome>> {
    let Some((name, rest)) = typed(&words.text) else {
        return Ok(None);
    };
    let outcome = match page_of(&name, room) {
        Some(page) => going(&page),
        None => done(caller, room, words, &name, rest)?,
    };
    crate::writing::forget_draft(&caller.id, room, words.thread.as_deref())?;
    Ok(Some(outcome))
}
