mod extras;
mod rooms;
mod talk;

use std::cmp::Reverse;

use acloud::serde_json::{Map, Value, json};

use self::talk::{Sent, Talk};
use super::house::{House, Session};
use super::marks::{Seen, noted, remembered, unknown};
use super::names;
use super::purse::Purse;
use super::sync::LONGEST_WAIT_MS;
use super::wire::{Answered, Ask, Refusal, Reply, text};

pub const NAME: &str = "org.matrix.simplified_msc3575";
const LONGEST_NAME: usize = 64;

struct Turn<'a> {
    house: &'a dyn House,
    me: &'a Session,
    server: &'a str,
    purse: Purse,
}

impl Turn<'_> {
    fn rooms(&self, talk: &mut Talk) -> Answered<(Map<String, Value>, Value)> {
        let mut rooms = self.house.rooms()?;
        rooms.sort_by_key(|room| Reverse(room.heard));
        let shown = talk.shown(&rooms, self.server);
        let before = talk.sent.clone();
        let mut told = Map::new();
        for (room, view) in shown.rooms {
            let sent = before.get(&room.id);
            if let Some(news) = rooms::told(self, room, &view, sent)? {
                told.insert(names::room(&room.id, self.server), news);
            }
            let mut view = view;
            if let Some(sent) = sent {
                view.facts.extend(sent.view.facts.iter().cloned());
            }
            let now = Sent {
                seen: Seen::of(room),
                unread: (room.unread, room.mentions),
                view,
            };
            talk.sent.insert(room.id.clone(), now);
        }
        for gone in before.keys() {
            if !rooms.iter().any(|room| room.id == *gone) {
                talk.sent.remove(gone);
                told.insert(names::room(gone, self.server), rooms::left(self, gone)?);
            }
        }
        let extras = extras::told(self, &rooms, &before, talk)?;
        Ok((told, json!({ "lists": shown.lists, "extensions": extras })))
    }
}

pub fn sync(house: &dyn House, me: &Session, ask: &Ask) -> Answered {
    let (asked, body) = (ask.asked(), ask.json()?);
    let name = text(&body, "/conn_id").unwrap_or_default();
    if name.len() > LONGEST_NAME {
        return Err(Refusal::invalid("The name of the connection is too long"));
    }
    let lane = format!("short {name}");
    let mark = asked.get("pos").filter(|mark| !mark.is_empty());
    let before: Option<Talk> = match mark {
        Some(mark) => Some(remembered(house, &lane, mark)?.ok_or_else(unknown)?),
        None => None,
    };
    let mut talk = before.clone().unwrap_or_default();
    talk.hear(&body)?;
    let server = house.server();
    let turn = Turn {
        house,
        me,
        server: &server,
        purse: Purse::default(),
    };
    let (rooms, mut answer) = turn.rooms(&mut talk)?;
    let is_same = before.as_ref() == Some(&talk);
    let is_quiet = is_same && rooms.is_empty() && extras::is_bare(&answer["extensions"]);
    answer["rooms"] = Value::Object(rooms);
    answer["pos"] = match mark {
        Some(mark) if is_same => json!(mark),
        _ => json!(noted(house, &lane, &talk)?),
    };
    if let Some(transaction) = body.get("txn_id") {
        answer["txn_id"] = transaction.clone();
    }
    let mut reply = Reply::from(answer);
    let wait = asked.get("timeout").and_then(|text| text.parse().ok());
    reply.wait = wait
        .filter(|wait: &u64| is_quiet && *wait > 0)
        .map(|wait| wait.min(LONGEST_WAIT_MS));
    Ok(reply)
}
