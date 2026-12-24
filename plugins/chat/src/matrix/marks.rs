use std::collections::BTreeMap;

use acloud::serde::{Deserialize, Serialize, de::DeserializeOwned};
use acloud::serde_json;

use super::house::{House, Notify, Room, Standing};
use super::wire::{Answered, Refusal};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(crate = "acloud::serde", default)]
pub struct Seen {
    pub joined: bool,
    pub last: i64,
    pub read: i64,
    pub typing: Vec<String>,
    pub level: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(crate = "acloud::serde", default)]
pub struct Marks {
    pub rooms: BTreeMap<String, Seen>,
    pub kept: i64,
    pub people: BTreeMap<String, i64>,
    pub post: i64,
    pub keys: BTreeMap<String, i64>,
}

impl Seen {
    pub fn of(room: &Room) -> Self {
        Self {
            joined: room.standing == Standing::Joined,
            last: room.last,
            read: room.read,
            typing: room.typing.clone(),
            level: match room.notify {
                Notify::Everything => 0,
                Notify::Mentions => 1,
                Notify::Nothing => 2,
            },
        }
    }
}

impl Marks {
    pub fn levels(&self) -> Vec<(&String, i64)> {
        self.rooms
            .iter()
            .map(|(room, seen)| (room, seen.level))
            .collect()
    }

    pub fn has_same_keys(&self, other: &Self) -> bool {
        self.people == other.people && self.keys == other.keys
    }
}

pub fn remembered<T: DeserializeOwned>(
    house: &dyn House,
    lane: &str,
    mark: &str,
) -> Answered<Option<T>> {
    let known = house.recall(lane, mark)?;
    Ok(known.and_then(|value| serde_json::from_value(value).ok()))
}

pub fn noted(house: &dyn House, lane: &str, marks: &impl Serialize) -> Answered<String> {
    let value = serde_json::to_value(marks)
        .map_err(|_| Refusal::new(500, "M_UNKNOWN", "The marks cannot be written"))?;
    house.note(lane, &value)
}

pub fn unknown() -> Refusal {
    Refusal::new(400, "M_UNKNOWN_POS", "Unknown sync position")
}

pub fn boundary(position: i64) -> String {
    format!("p{position}")
}

pub fn position(house: &dyn House, room: &str, token: &str) -> Answered<i64> {
    let unknown = || Refusal::invalid("Invalid pagination token");
    if let Some(digits) = token.strip_prefix('p') {
        return digits.parse().map_err(|_| unknown());
    }
    let marks: Marks = remembered(house, "", token)?.ok_or_else(unknown)?;
    let seen = marks.rooms.get(room).ok_or_else(unknown)?;
    Ok(seen.last + 1)
}

pub fn marked(rooms: &[Room], kept: i64) -> Marks {
    Marks {
        rooms: rooms
            .iter()
            .map(|room| (room.id.clone(), Seen::of(room)))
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
