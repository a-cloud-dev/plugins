use std::collections::BTreeMap;

use acloud::serde_json::{self, Map, Value, json};

use super::house::{House, Notify, Room, Standing};
use super::wire::{Answered, Refusal};

#[derive(Clone, Default, PartialEq)]
pub struct Seen {
    pub joined: bool,
    pub last: i64,
    pub read: i64,
    pub typing: Vec<String>,
    pub level: i64,
}

#[derive(Clone, Default, PartialEq)]
pub struct Marks {
    pub rooms: BTreeMap<String, Seen>,
    pub kept: i64,
    pub people: BTreeMap<String, i64>,
    pub post: i64,
    pub keys: BTreeMap<String, i64>,
}

impl Marks {
    pub fn to_value(&self) -> Value {
        let rooms: Map<String, Value> = self
            .rooms
            .iter()
            .map(|(room, seen)| {
                let line = json!([seen.joined, seen.last, seen.read, seen.typing, seen.level]);
                (room.clone(), line)
            })
            .collect();
        json!({ "rooms": rooms, "kept": self.kept, "people": self.people, "post": self.post, "keys": self.keys })
    }

    pub fn levels(&self) -> Vec<(&String, i64)> {
        self.rooms
            .iter()
            .map(|(room, seen)| (room, seen.level))
            .collect()
    }

    pub fn from_value(value: &Value) -> Self {
        let rooms = value["rooms"].as_object().into_iter().flatten();
        let seen = |line: &Value| Seen {
            joined: line[0].as_bool().unwrap_or_default(),
            last: line[1].as_i64().unwrap_or_default(),
            read: line[2].as_i64().unwrap_or_default(),
            typing: serde_json::from_value(line[3].clone()).unwrap_or_default(),
            level: line[4].as_i64().unwrap_or_default(),
        };
        Self {
            rooms: rooms
                .map(|(room, line)| (room.clone(), seen(line)))
                .collect(),
            kept: value["kept"].as_i64().unwrap_or_default(),
            people: serde_json::from_value(value["people"].clone()).unwrap_or_default(),
            post: value["post"].as_i64().unwrap_or_default(),
            keys: serde_json::from_value(value["keys"].clone()).unwrap_or_default(),
        }
    }
}

pub fn boundary(position: i64) -> String {
    format!("p{position}")
}

pub fn position(house: &dyn House, room: &str, token: &str) -> Answered<i64> {
    let unknown = || Refusal::invalid("Invalid pagination token");
    if let Some(digits) = token.strip_prefix('p') {
        return digits.parse().map_err(|_| unknown());
    }
    let marks = Marks::from_value(&house.recall(token)?.ok_or_else(unknown)?);
    let seen = marks.rooms.get(room).ok_or_else(unknown)?;
    Ok(seen.last + 1)
}

pub fn marked(rooms: &[Room], kept: i64) -> Marks {
    let seen = |room: &Room| Seen {
        joined: room.standing == Standing::Joined,
        last: room.last,
        read: room.read,
        typing: room.typing.clone(),
        level: match room.notify {
            Notify::Everything => 0,
            Notify::Mentions => 1,
            Notify::Nothing => 2,
        },
    };
    Marks {
        rooms: rooms
            .iter()
            .map(|room| (room.id.clone(), seen(room)))
            .collect(),
        kept,
        ..Marks::default()
    }
}

pub fn is_changed(room: &Room, seen: Option<&Seen>) -> bool {
    let Some(seen) = seen else { return true };
    let joined = room.standing == Standing::Joined;
    joined != seen.joined
        || (joined
            && (room.last > seen.last || room.read != seen.read || room.typing != seen.typing))
}
