use acloud::mail::{Draft, Identity, Sending};
use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::{Subject, Timestamp, log};
use serde::Deserialize;

use crate::ical::model::ParticipantKind;
use crate::ical::{self, EventFields};
use crate::provider::{self, Key};
use crate::schedule::{People, key_of};
use crate::words::Words;
use crate::{around, invitations, store};

const LONGEST: usize = 200;
const LONGEST_TITLE: usize = 60;
const MOST_ALONE: usize = 20;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Written {
    pub calendar_id: String,
    pub uid: String,
    pub start: i64,
    pub text: String,
}

struct Message<'a> {
    fields: &'a EventFields,
    start: i64,
    text: &'a str,
}

fn text_of(wanted: &Written) -> Result<&str> {
    let text = wanted.text.trim();
    if text.is_empty() || text.chars().count() > LONGEST {
        return Err(Error::invalid("write between one and 200 letters"));
    }
    Ok(text)
}

fn is_told(person: &str, uid: &str, message: &Message<'_>) -> Result<bool> {
    let Some(copy) = store::held(person, uid)? else {
        return Ok(false);
    };
    let title: String = message.fields.title.chars().take(LONGEST_TITLE).collect();
    let path = around::path(uid, Timestamp::from_unix_seconds(message.start));
    Notification::new("wrote", Subject::new("calendar", copy.calendar.id), path)
        .argument("who", me()?.name)
        .argument("title", title)
        .argument("text", message.text)
        .key(format!("wrote-{}", Uuid::random()))
        .send(&[person.to_owned()])?;
    Ok(true)
}

fn post(to: &[String], from: &Identity, message: &Message<'_>) -> Result<()> {
    let words = Words::of(me()?.language.as_deref());
    let span = ical::span_of(message.fields, message.start);
    let who = (from.name.as_str(), from.address.as_str());
    let text = words.message(who, message.fields, &span, message.text);
    let draft = Draft::from(&from.address)
        .subject(&message.fields.title)
        .text(text);
    let draft = to.iter().cloned().fold(draft, Draft::to);
    draft
        .send_with(&Sending::key(Uuid::random().to_string()))
        .map(drop)
}

fn mail(outside: Vec<String>, is_open: bool, message: &Message<'_>) -> Vec<String> {
    let Some(from) = invitations::sender() else {
        return outside;
    };
    let size = if is_open { outside.len().max(1) } else { 1 };
    let mut missed = Vec::new();
    for (at, to) in outside.chunks(size).enumerate() {
        if at >= MOST_ALONE {
            missed.extend_from_slice(to);
        } else if let Err(error) = post(to, &from, message) {
            log::warn!("a message was not sent: {}", error.message());
            missed.extend_from_slice(to);
        }
    }
    missed
}

pub fn write(wanted: &Written) -> Result<Vec<String>> {
    let text = text_of(wanted)?;
    let key = Key::new(&wanted.calendar_id, &wanted.uid);
    let held = provider::one_of_mine(key.clone())?;
    let fields = ical::at(&ical::view(&held.data, &key.calendar)?, wanted.start);
    let mine = invitations::mine()?;
    let me = me()?.id;
    let addresses: Vec<String> = fields
        .participants
        .values()
        .filter(|person| person.kind != ParticipantKind::Group)
        .map(|person| ical::full(&person.email))
        .collect();
    let people = People::of(addresses.iter().filter_map(|one| key_of(one)).collect())?;
    let is_me = |address: &String| {
        people.is(&me, address) || mine.iter().any(|own| own.eq_ignore_ascii_case(address))
    };
    if !addresses.iter().any(is_me) {
        return Err(Error::invalid("only guests write to each other"));
    }
    let message = Message {
        fields: &fields,
        start: wanted.start,
        text,
    };
    let (mut outside, mut missed) = (Vec::new(), Vec::new());
    for address in addresses.iter().filter(|address| !is_me(address)) {
        let party = key_of(address).and_then(|key| people.find(&key));
        match (party, address.strip_prefix("mailto:")) {
            (Some(party), _) if is_told(&party.id, &key.uid, &message)? => {}
            (Some(party), _) => missed.push(party.name.clone()),
            (None, Some(mail)) => outside.push(mail.to_owned()),
            (None, None) => missed.push(ical::plain(address)),
        }
    }
    missed.extend(mail(outside, fields.guests_may_see, &message));
    Ok(missed)
}
