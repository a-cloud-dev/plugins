use acloud::serde_json::{Value, json};

use super::events::{self, Place};
use super::house::{House, Letter, Relation, Said, Span, Words};
use super::marks::{boundary, position};
use super::names;
use super::wire::{Answered, Ask, Refusal, text};

const USUAL: u32 = 10;
const MOST: u32 = 100;
const MEGOLM: &str = "m.megolm.v1.aes-sha2";
const SEALED: [&str; 6] = [
    "algorithm",
    "ciphertext",
    "device_id",
    "m.relates_to",
    "sender_key",
    "session_id",
];

fn relation<'a>(content: &'a Value, kind: &str) -> Option<&'a str> {
    let is_kind = text(content, "/m.relates_to/rel_type") == Some(kind);
    text(content, "/m.relates_to/event_id").filter(|_| is_kind)
}

fn own_words(body: &str) -> &str {
    if !body.starts_with("> <@") && !body.starts_with("> * <@") {
        return body;
    }
    body.split_once("\n\n").map_or(body, |(_, words)| words)
}

fn words(content: &Value, server: &str) -> Answered<Words> {
    let body = text(content, "/body").ok_or_else(|| Refusal::absent("body"))?;
    let kind = text(content, "/msgtype").ok_or_else(|| Refusal::absent("msgtype"))?;
    if let Some(address) = text(content, "/url") {
        let name = text(content, "/filename");
        return Ok(Words::File {
            id: names::file_of(address, server)?.to_owned(),
            caption: name
                .filter(|name| *name != body)
                .map_or("", |_| body)
                .to_owned(),
        });
    }
    Ok(Words::Text {
        text: own_words(body).to_owned(),
        emote: kind == "m.emote",
    })
}

fn letter(content: &Value, server: &str, words: Words) -> Answered<Letter> {
    let root = relation(content, "m.thread")
        .map(names::event_of)
        .transpose()?;
    let is_fallback = content.pointer("/m.relates_to/is_falling_back") == Some(&json!(true));
    let quoted = text(content, "/m.relates_to/m.in_reply_to/event_id")
        .filter(|_| !(root.is_some() && is_fallback))
        .map(names::event_of)
        .transpose()?;
    let named = content.pointer("/m.mentions/user_ids");
    let mentions = named.and_then(Value::as_array).into_iter().flatten();
    Ok(Letter {
        words,
        root: root.map(str::to_owned),
        quoted: quoted.map(str::to_owned),
        about: None,
        mentions: mentions
            .filter_map(Value::as_str)
            .filter_map(|user| names::person_of(user, server).ok())
            .map(str::to_owned)
            .collect(),
    })
}

pub fn send(
    house: &dyn House,
    room: &str,
    (kind, transaction): (&str, &str),
    ask: &Ask,
) -> Answered<Value> {
    let content = ask.json()?;
    let event = match kind {
        "m.room.message" => {
            if let Some(about) = relation(&content, "m.replace") {
                let text = text(&content, "/m.new_content/body")
                    .ok_or_else(|| Refusal::absent("m.new_content"))?;
                house.edit(room, names::event_of(about)?, text, transaction)?
            } else {
                let server = house.server();
                let words = words(&content, &server)?;
                house.send(room, &letter(&content, &server, words)?, transaction)?
            }
        }
        "m.room.encrypted" => {
            only_sealed(&content)?;
            let mut sealed = letter(&content, &house.server(), Words::Sealed(content.clone()))?;
            sealed.quoted = None;
            let about = relation(&content, "m.replace").map(names::event_of);
            sealed.about = about.transpose()?.map(str::to_owned);
            house.send(room, &sealed, transaction)?
        }
        "m.reaction" => {
            let about = relation(&content, "m.annotation")
                .ok_or_else(|| Refusal::absent("m.relates_to"))?;
            let sign = text(&content, "/m.relates_to/key").ok_or_else(|| Refusal::absent("key"))?;
            house.react(room, names::event_of(about)?, sign, transaction)?
        }
        _ => {
            return Err(Refusal::forbidden(
                "This kind of event is not kept in this chat",
            ));
        }
    };
    Ok(json!({ "event_id": names::event(&event) }))
}

fn only_sealed(content: &Value) -> Answered<()> {
    let is_sealed = content["algorithm"] == MEGOLM && content["ciphertext"].is_string();
    let fields = content.as_object().into_iter().flatten();
    match fields
        .map(|(name, _)| name)
        .find(|name| !SEALED.contains(&name.as_str()))
    {
        Some(name) => Err(Refusal::invalid(&format!(
            "{name} does not belong into a sealed message"
        ))),
        None if is_sealed => Ok(()),
        None => Err(Refusal::absent("ciphertext")),
    }
}

pub fn redact(house: &dyn House, room: &str, event: &str, transaction: &str) -> Answered<Value> {
    let done = house.redact(room, names::event_of(event)?, transaction)?;
    Ok(json!({ "event_id": names::event(&done) }))
}

struct Reading<'a> {
    house: &'a dyn House,
    server: String,
    room: &'a str,
}

impl<'a> Reading<'a> {
    fn of(house: &'a dyn House, room: &'a str) -> Self {
        Self {
            house,
            server: house.server(),
            room,
        }
    }

    fn told(&self, said: &[Said]) -> Answered<Vec<Value>> {
        let (room, members) = (self.house.room(self.room)?, self.house.members(self.room)?);
        let place = Place {
            server: &self.server,
            room: &room,
            members: &members,
        };
        Ok(events::events(&place, said))
    }
}

fn span(house: &dyn House, room: &str, ask: &Ask, usual: u32) -> Answered<Span> {
    let asked = ask.asked();
    let limit = asked.get("limit").and_then(|text| text.parse().ok());
    Ok(Span {
        backward: asked.get("dir").is_none_or(|way| way != "f"),
        from: asked
            .get("from")
            .map(|token| position(house, room, token))
            .transpose()?,
        limit: limit.unwrap_or(usual).clamp(1, MOST),
    })
}

fn beyond(span: Span, last: &Said) -> String {
    boundary(if span.backward {
        last.position
    } else {
        last.position + 1
    })
}

pub fn messages(house: &dyn House, room: &str, ask: &Ask) -> Answered<Value> {
    let span = span(house, room, ask, USUAL)?;
    let page = house.page(room, span)?;
    let newest = if span.backward {
        house.room(room)?.last + 1
    } else {
        0
    };
    let mut told = json!({
        "chunk": Reading::of(house, room).told(&page.said)?,
        "start": boundary(span.from.unwrap_or(newest)),
        "state": [],
    });
    if let Some(last) = page.said.last().filter(|_| page.more) {
        told["end"] = json!(beyond(span, last));
    }
    Ok(told)
}

pub fn event(house: &dyn House, room: &str, event: &str) -> Answered<Value> {
    let said = house.said(room, names::event_of(event)?)?;
    let mut told = Reading::of(house, room).told(&[said])?;
    told.pop().ok_or_else(|| Refusal::missing("Unknown event"))
}

pub fn context(house: &dyn House, room: &str, event: &str, ask: &Ask) -> Answered<Value> {
    let said = house.said(room, names::event_of(event)?)?;
    let limit = (span(house, room, ask, USUAL)?.limit / 2).max(1);
    let around = |backward, from| {
        let span = Span {
            backward,
            from: Some(from),
            limit,
        };
        house.page(room, span)
    };
    let before = around(true, said.position)?;
    let after = around(false, said.position + 1)?;
    let first = before.said.last().unwrap_or(&said).position;
    let last = after.said.last().unwrap_or(&said).position;
    let reading = Reading::of(house, room);
    Ok(json!({
        "events_before": reading.told(&before.said)?,
        "events_after": reading.told(&after.said)?,
        "event": reading.told(&[said])?.pop(),
        "state": super::rooms::state(house, room)?,
        "start": boundary(first),
        "end": boundary(last + 1),
    }))
}

pub fn relations(
    house: &dyn House,
    room: &str,
    (event, kind): (&str, Option<&str>),
    ask: &Ask,
) -> Answered<Value> {
    let kind = match kind {
        None => Relation::Any,
        Some("m.annotation") => Relation::Reaction,
        Some("m.replace") => Relation::Edit,
        Some("m.thread") => Relation::Answer,
        Some(_) => return Ok(json!({ "chunk": [] })),
    };
    let span = span(house, room, ask, USUAL)?;
    let page = house.related(room, names::event_of(event)?, kind, span)?;
    let mut told = json!({ "chunk": Reading::of(house, room).told(&page.said)? });
    if let Some(last) = page.said.last().filter(|_| page.more) {
        told["next_batch"] = json!(beyond(span, last));
    }
    Ok(told)
}

pub fn threads(house: &dyn House, room: &str, ask: &Ask) -> Answered<Value> {
    let span = span(house, room, ask, USUAL)?;
    let (threads, more) = house.threads(room, span)?;
    let reading = Reading::of(house, room);
    let mut chunk = Vec::with_capacity(threads.len());
    for thread in &threads {
        let mut both = reading.told(&[thread.root.clone(), thread.latest.clone()])?;
        let (latest, root) = (both.pop(), both.pop());
        let mut root = root.unwrap_or_default();
        root["unsigned"]["m.relations"]["m.thread"] = json!({
            "latest_event": latest,
            "count": thread.count,
            "current_user_participated": thread.mine,
        });
        chunk.push(root);
    }
    let mut told = json!({ "chunk": chunk });
    if let Some(last) = threads.last().filter(|_| more) {
        told["next_batch"] = json!(boundary(last.latest.position));
    }
    Ok(told)
}
