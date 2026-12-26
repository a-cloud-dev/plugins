use std::collections::BTreeMap;

use acloud::serde_json::Value;
use chat::matrix::house::{Kept, Notify, Person, Receipt, Said, Standing, What};
use chat::matrix::wire::{Answered, Carried, Refusal};

pub const SERVER: &str = "cloud.test";
pub const PASSWORD: &str = "a-word-for-programs";

pub struct Seat {
    pub standing: Option<Standing>,
    pub power: i32,
    pub since: i64,
    pub read: i64,
    pub read_event: Option<String>,
    pub notify: Notify,
}

#[derive(Default)]
pub struct Hall {
    pub name: String,
    pub topic: String,
    pub direct: bool,
    pub sealed: bool,
    pub past: bool,
    pub made_by: String,
    pub made_at: i64,
    pub seats: BTreeMap<String, Seat>,
    pub said: Vec<Said>,
    pub typing: Vec<String>,
}

pub struct Pass {
    pub person: String,
    pub device: String,
    pub name: String,
}

pub struct Keepsake {
    pub person: String,
    pub revision: i64,
    pub kept: Kept,
}

pub struct Deposit {
    pub name: String,
    pub media_type: String,
    pub bytes: Vec<u8>,
}

#[derive(Default)]
pub struct City {
    pub halls: BTreeMap<String, Hall>,
    pub passes: BTreeMap<String, Pass>,
    pub keepsakes: Vec<Keepsake>,
    pub notes: Vec<Value>,
    pub files: BTreeMap<String, Deposit>,
    pub status: BTreeMap<String, (String, String)>,
    pub transactions: BTreeMap<String, String>,
    pub clock: i64,
}

pub fn name_of(person: &str) -> Option<&'static str> {
    match person {
        "1" => Some("Ada Winter"),
        "2" => Some("Ben Okafor"),
        "3" => Some("Cleo Marsh"),
        _ => None,
    }
}

pub fn person(id: &str) -> Person {
    Person {
        id: id.to_owned(),
        name: name_of(id).unwrap_or_default().to_owned(),
    }
}

impl City {
    pub fn tick(&mut self) -> i64 {
        self.clock += 1;
        1_790_000_000_000 + self.clock * 1000
    }

    pub fn id(&mut self, word: &str) -> String {
        self.clock += 1;
        format!("{word}{}", self.clock)
    }

    pub fn hall(&self, room: &str, me: &str) -> Answered<&Hall> {
        self.halls
            .get(room)
            .filter(|hall| {
                hall.seats
                    .get(me)
                    .is_some_and(|seat| seat.standing.is_some())
            })
            .ok_or_else(|| Refusal::forbidden("You are not in this room"))
    }

    pub fn hall_mut(&mut self, room: &str, me: &str) -> Answered<&mut Hall> {
        self.hall(room, me)?;
        self.halls
            .get_mut(room)
            .ok_or_else(|| Refusal::missing("Unknown room"))
    }

    pub fn manages(&self, room: &str, me: &str) -> Answered<()> {
        let power = self
            .hall(room, me)?
            .seats
            .get(me)
            .map_or(0, |seat| seat.power);
        if power < 50 {
            return Err(Refusal::forbidden("You may not do this here"));
        }
        Ok(())
    }

    pub fn say(&mut self, room: &str, me: &str, what: What) -> Said {
        let (at, event) = (self.tick(), self.id("event"));
        let hall = self.halls.entry(room.to_owned()).or_default();
        let position = i64::try_from(hall.said.len()).unwrap_or_default() + 1;
        let said = Said {
            position,
            event,
            person: me.to_owned(),
            at,
            what,
            root: None,
            quoted: None,
            mentions: Vec::new(),
            transaction: None,
        };
        hall.said.push(said.clone());
        said
    }

    pub fn seat(&mut self, room: &str, by: &str, whom: &str, standing: Option<Standing>) {
        let state = match standing {
            Some(Standing::Joined) => "join",
            Some(Standing::Invited) => "invite",
            None => "leave",
        };
        let what = What::Member {
            whom: person(whom),
            state: state.to_owned(),
        };
        let position = self.say(room, by, what).position;
        let hall = self.halls.entry(room.to_owned()).or_default();
        let since = if hall.past { 0 } else { position };
        let seat = hall.seats.entry(whom.to_owned()).or_insert(Seat {
            standing,
            power: 0,
            since,
            read: position,
            read_event: None,
            notify: Notify::Everything,
        });
        seat.standing = standing;
    }

    pub fn once(&mut self, key: String, event: &str) -> String {
        self.transactions
            .entry(key)
            .or_insert_with(|| event.to_owned())
            .clone()
    }

    pub fn receipts(&self, room: &str) -> Vec<Receipt> {
        let hall = self.halls.get(room);
        let seats = hall.into_iter().flat_map(|hall| &hall.seats);
        seats
            .filter_map(|(person, seat)| {
                Some(Receipt {
                    person: person.clone(),
                    event: seat.read_event.clone()?,
                    at: 1_790_000_000_000,
                })
            })
            .collect()
    }

    pub fn deposit(&mut self, name: &str, media_type: &str, body: &Carried) -> String {
        let id = self.id("file");
        let bytes = match body {
            Carried::Bytes(bytes) => bytes.clone(),
            Carried::Stored(id) => id.clone().into_bytes(),
        };
        let kept = Deposit {
            name: name.to_owned(),
            media_type: media_type.to_owned(),
            bytes,
        };
        self.files.insert(id.clone(), kept);
        id
    }
}
