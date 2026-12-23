use crate::messenger::{self as chat, Content, MembershipChange, Message, Notify, Settings};
use acloud::prelude::*;

use crate::channels::{self, channel_name};
use crate::context::Caller;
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

fn emote(caller: &Caller, room: &str, words: &Words, text: &str) -> Result<Outcome> {
    if text.is_empty() {
        return Err(Error::invalid("problem.empty"));
    }
    let mut message = Message::text(room, text, words.key.clone());
    message.content = Content::Emote(text.to_owned());
    message.thread = words.thread.clone();
    let sent = chat::send(&[message])?;
    crate::writing::forget_draft(&caller.id, room, words.thread.as_deref())?;
    live::room_changed(room)?;
    Ok(Outcome {
        event: sent.into_iter().next(),
        ..Outcome::default()
    })
}

fn member_named(room: &str, name: &str) -> Result<String> {
    let wanted = name.trim().trim_start_matches('@').to_lowercase();
    let details = chat::open(room)?;
    let mut found = details
        .members
        .iter()
        .filter(|member| member.name.to_lowercase().starts_with(&wanted));
    match (found.next(), found.next()) {
        (Some(one), None) => one.person.clone().ok_or_else(Error::not_found),
        _ => Err(Error::invalid("problem.unknownPerson")),
    }
}

fn change_room(room: &str, changes: &Settings) -> Result<()> {
    chat::set_room(room, changes)?;
    if let Some(name) = &changes.name {
        channels::describe(room, |channel| channel.name.clone_from(name))?;
    }
    live::room_changed(room)
}

fn message_to(caller: &Caller, words: &Words, rest: &str) -> Result<Outcome> {
    let (name, text) = person_and_rest(rest);
    let person = people::named(caller, name)?;
    let room = channels::talk_to(caller, vec![person.id], words.key.clone())?;
    if !text.is_empty() {
        let sent = Words {
            text: text.to_owned(),
            thread: None,
            quote: None,
            everywhere: false,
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

fn mute(room: &str) -> Result<Outcome> {
    let muted = chat::open(room)?.notify == Notify::Nothing;
    let next = if muted {
        Notify::Everything
    } else {
        Notify::Nothing
    };
    chat::set_notify(room, next)?;
    live::room_changed(room)?;
    Ok(noted(if muted { "note.unmuted" } else { "note.muted" }))
}

pub fn run(caller: &Caller, room: &str, words: &Words) -> Result<Option<Outcome>> {
    let text = words.text.trim();
    let Some(typed) = text.strip_prefix('/').filter(|rest| {
        rest.starts_with(char::is_alphabetic)
            && !rest
                .split_whitespace()
                .next()
                .unwrap_or_default()
                .contains('/')
    }) else {
        return Ok(None);
    };
    let (name, rest) = typed
        .split_once(char::is_whitespace)
        .map_or((typed, ""), |(name, rest)| (name, rest.trim()));
    let outcome = match name.to_lowercase().as_str() {
        "me" => emote(caller, room, words, rest)?,
        "shrug" => {
            let shrugged = Words {
                text: format!("{rest} ¯\\_(ツ)_/¯").trim().to_owned(),
                thread: words.thread.clone(),
                quote: words.quote.clone(),
                everywhere: false,
                key: words.key.clone(),
            };
            say(caller, room, &shrugged, &[])?
        }
        "topic" | "description" => {
            change_room(
                room,
                &Settings {
                    topic: Some(rest.to_owned()),
                    ..Settings::default()
                },
            )?;
            noted("note.topic")
        }
        "rename" => {
            let name = channel_name(rest);
            if name.is_empty() {
                return Err(Error::invalid("problem.channelName"));
            }
            change_room(
                room,
                &Settings {
                    name: Some(name),
                    ..Settings::default()
                },
            )?;
            noted("note.renamed")
        }
        "invite" => {
            let person = people::named(caller, rest)?;
            chat::change_membership(room, &person.id, MembershipChange::Invite)?;
            live::room_changed(room)?;
            noted("note.invited")
        }
        "remove" | "kick" => {
            let person = member_named(room, rest)?;
            chat::change_membership(room, &person, MembershipChange::Remove)?;
            live::room_changed(room)?;
            noted("note.removed")
        }
        "leavechat" | "leave" => {
            chat::leave(room)?;
            going("/")
        }
        "mute" | "unmute" => mute(room)?,
        "msg" | "dm" => message_to(caller, words, rest)?,
        "available" | "active" | "busy" | "dnd" | "brb" | "away" | "offline" => {
            people::set_presence(caller, presence_of(name))?;
            noted("note.presence")
        }
        "meetnow" => {
            let title = if rest.is_empty() {
                caller.name.as_str()
            } else {
                rest
            };
            let made = meetings::begin(caller, title, words.key.clone())?;
            going(&format!("/call/{}", made.room))
        }
        "call" => going(&format!("/call/{room}")),
        "files" => going(&format!("/c/{room}?panel=files")),
        "participants" => going(&format!("/c/{room}?panel=members")),
        "teams" => going("/teams"),
        "calls" => going("/calls"),
        "meetings" => going("/meetings"),
        "star" => {
            shelf::star(caller, room, true)?;
            noted("note.starred")
        }
        "saved" => going("/later"),
        "drafts" => going("/drafts"),
        "mentions" | "activity" => going("/activity"),
        "browse" | "channels" => going("/channels"),
        "people" => going("/people"),
        "unreads" => going("/unreads"),
        "threads" => going("/threads"),
        _ => return Err(Error::invalid("problem.command")),
    };
    crate::writing::forget_draft(&caller.id, room, words.thread.as_deref())?;
    Ok(Some(outcome))
}
