use super::wire::{Answered, Refusal};

pub fn user(person: &str, server: &str) -> String {
    format!("@{person}:{server}")
}

pub fn room(room: &str, server: &str) -> String {
    format!("!{room}:{server}")
}

pub fn event(event: &str) -> String {
    format!("${event}")
}

pub fn address(file: &str, server: &str) -> String {
    format!("mxc://{server}/{file}")
}

fn local<'a>(text: &'a str, sign: char, server: &str) -> Option<&'a str> {
    let (name, at) = text.strip_prefix(sign)?.split_once(':')?;
    (at == server && !name.is_empty()).then_some(name)
}

pub fn person_of<'a>(text: &'a str, server: &str) -> Answered<&'a str> {
    local(text, '@', server).ok_or_else(|| Refusal::missing("Unknown person"))
}

pub fn room_of<'a>(text: &'a str, server: &str) -> Answered<&'a str> {
    local(text, '!', server).ok_or_else(|| Refusal::missing("Unknown room"))
}

pub fn event_of(text: &str) -> Answered<&str> {
    text.strip_prefix('$')
        .filter(|name| !name.is_empty())
        .ok_or_else(|| Refusal::missing("Unknown event"))
}

pub fn file_of<'a>(text: &'a str, server: &str) -> Answered<&'a str> {
    text.strip_prefix("mxc://")
        .and_then(|rest| rest.split_once('/'))
        .filter(|(at, file)| *at == server && !file.is_empty())
        .map(|(_, file)| file)
        .ok_or_else(|| Refusal::missing("Unknown file"))
}
