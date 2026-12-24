use std::collections::{BTreeMap, BTreeSet};

use acloud::serde::{Deserialize, Serialize};
use acloud::serde_json::{Map, Value, json};

use crate::matrix::house::{Room, Standing};
use crate::matrix::marks::{Marks, Seen};
use crate::matrix::names;
use crate::matrix::sync::MOST;
use crate::matrix::wire::{Answered, Refusal};

const LARGEST: usize = 65_536;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(crate = "acloud::serde", default)]
pub struct View {
    pub limit: u32,
    pub facts: BTreeSet<(String, String)>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(crate = "acloud::serde", default)]
pub struct Sent {
    pub seen: Seen,
    pub unread: (u32, u32),
    pub view: View,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(crate = "acloud::serde", default)]
pub struct Talk {
    pub lists: BTreeMap<String, Value>,
    pub chosen: BTreeMap<String, Value>,
    pub extras: BTreeMap<String, Value>,
    pub sent: BTreeMap<String, Sent>,
    pub levels: BTreeMap<String, i64>,
    pub marks: Marks,
}

pub struct Shown<'a> {
    pub lists: Map<String, Value>,
    pub rooms: Vec<(&'a Room, View)>,
}

impl View {
    fn add(&mut self, config: &Value) {
        let limit = config["timeline_limit"].as_u64().unwrap_or_default();
        let limit = u32::try_from(limit).unwrap_or(MOST).min(MOST);
        self.limit = self.limit.max(limit);
        for pair in config["required_state"].as_array().into_iter().flatten() {
            if let (Some(kind), Some(key)) = (pair[0].as_str(), pair[1].as_str()) {
                self.facts.insert((kind.to_owned(), key.to_owned()));
            }
        }
    }

    pub fn wants(&self, fact: &Value, me: &str, speakers: &BTreeSet<String>) -> bool {
        let kind = fact["type"].as_str().unwrap_or_default();
        let Some(key) = fact["state_key"].as_str() else {
            return false;
        };
        self.facts.iter().any(|(wanted, of)| {
            let is_kind = wanted == "*" || wanted == kind;
            is_kind
                && match of.as_str() {
                    "*" => true,
                    "$ME" => key == me,
                    "$LAZY" => speakers.contains(key),
                    of => of == key,
                }
        })
    }
}

fn merge(into: &mut BTreeMap<String, Value>, more: &Value) {
    for (name, value) in more.as_object().into_iter().flatten() {
        let kept = into.entry(name.clone()).or_insert_with(|| json!({}));
        match (kept.as_object_mut(), value.as_object()) {
            (Some(kept), Some(value)) => kept.extend(value.clone()),
            _ => *kept = value.clone(),
        }
    }
}

fn is_in(room: &Room, filters: &Value) -> bool {
    let flag = |name: &str, state: bool| filters[name].as_bool().is_none_or(|one| one == state);
    let is_plain = filters["room_types"]
        .as_array()
        .is_none_or(|kinds| kinds.iter().any(Value::is_null));
    let is_wanted = !filters["not_room_types"]
        .as_array()
        .is_some_and(|kinds| kinds.iter().any(Value::is_null));
    is_plain
        && is_wanted
        && filters["spaces"].as_array().is_none_or(Vec::is_empty)
        && flag("is_dm", room.direct)
        && flag("is_encrypted", room.sealed)
        && flag("is_invite", room.standing == Standing::Invited)
}

fn is_inside(list: &Value, at: usize) -> bool {
    let end = |range: &Value, side: usize| {
        let number = range[side].as_u64().unwrap_or_default();
        usize::try_from(number).unwrap_or(usize::MAX)
    };
    list["ranges"].as_array().is_none_or(|ranges| {
        ranges
            .iter()
            .any(|range| (end(range, 0)..=end(range, 1)).contains(&at))
    })
}

impl Talk {
    pub fn hear(&mut self, body: &Value) -> Answered<()> {
        merge(&mut self.lists, &body["lists"]);
        merge(&mut self.chosen, &body["room_subscriptions"]);
        merge(&mut self.extras, &body["extensions"]);
        for room in body["unsubscribe_rooms"].as_array().into_iter().flatten() {
            self.chosen.remove(room.as_str().unwrap_or_default());
        }
        let size = json!([self.lists, self.chosen, self.extras]).to_string();
        if size.len() > LARGEST {
            return Err(Refusal::new(413, "M_TOO_LARGE", "The request is too large"));
        }
        Ok(())
    }

    pub fn has(&self, extra: &str) -> bool {
        self.extras
            .get(extra)
            .is_some_and(|one| one["enabled"] == true)
    }

    pub fn shown<'a>(&self, rooms: &'a [Room], server: &str) -> Shown<'a> {
        let mut views: BTreeMap<usize, View> = BTreeMap::new();
        let mut lists = Map::new();
        for (name, list) in &self.lists {
            let found = rooms.iter().enumerate();
            let found = found.filter(|(_, room)| is_in(room, &list["filters"]));
            let mut count = 0;
            for (at, _) in found {
                if is_inside(list, count) {
                    views.entry(at).or_default().add(list);
                }
                count += 1;
            }
            lists.insert(name.clone(), json!({ "count": count }));
        }
        for (at, room) in rooms.iter().enumerate() {
            if let Some(config) = self.chosen.get(&names::room(&room.id, server)) {
                views.entry(at).or_default().add(config);
            }
        }
        let rooms = views
            .into_iter()
            .filter_map(|(at, view)| rooms.get(at).map(|room| (room, view)));
        Shown {
            lists,
            rooms: rooms.collect(),
        }
    }
}
