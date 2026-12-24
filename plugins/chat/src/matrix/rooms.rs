use acloud::serde_json::{Map, Value, json};

use super::events::{self, Place};
use super::house::{House, Member, Room, Standing, Wanted};
use super::names;
use super::wire::{Answered, Ask, Refusal, text};

const ADMIN: i32 = 100;
const MODERATOR: i32 = 50;

fn listed(value: &Value) -> impl Iterator<Item = &str> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
}

fn started<'a>(body: &'a Value, kind: &str) -> Option<&'a Value> {
    let all = body["initial_state"].as_array()?;
    all.iter()
        .find(|event| event["type"] == kind)
        .map(|event| &event["content"])
}

pub fn create(house: &dyn House, ask: &Ask) -> Answered<Value> {
    let (body, server) = (ask.json()?, house.server());
    if started(&body, "m.room.encryption").is_some() {
        return Err(Refusal::forbidden("Rooms with encryption are not offered"));
    }
    let people = listed(&body["invite"])
        .map(|user| names::person_of(user, &server).map(str::to_owned))
        .collect::<Answered<Vec<_>>>()?;
    let visible = started(&body, "m.room.history_visibility")
        .and_then(|content| text(content, "/history_visibility"));
    let said = |key: &str, kind: &str| {
        let direct = body[key].as_str();
        let begun = started(&body, kind).and_then(|content| content[key].as_str());
        direct.or(begun).unwrap_or_default().to_owned()
    };
    let wanted = Wanted {
        name: said("name", "m.room.name"),
        topic: said("topic", "m.room.topic"),
        direct: body["is_direct"] == true && people.len() == 1,
        past: !matches!(visible, Some("invited" | "joined")),
        people,
    };
    let room = house.create(&wanted)?;
    Ok(json!({ "room_id": names::room(&room, &server) }))
}

pub fn joined_rooms(house: &dyn House) -> Answered<Value> {
    let server = house.server();
    let rooms: Vec<String> = house
        .rooms()?
        .iter()
        .filter(|room| room.standing == Standing::Joined)
        .map(|room| names::room(&room.id, &server))
        .collect();
    Ok(json!({ "joined_rooms": rooms }))
}

pub fn join(house: &dyn House, name: &str) -> Answered<Value> {
    let server = house.server();
    let room = names::room_of(name, &server)?;
    house.join(room)?;
    Ok(json!({ "room_id": name }))
}

pub fn change(house: &dyn House, room: &str, change: &str, ask: &Ask) -> Answered<Value> {
    let body = ask.json()?;
    let user = text(&body, "/user_id").ok_or_else(|| Refusal::absent("user_id"))?;
    let server = house.server();
    let person = names::person_of(user, &server)?;
    match change {
        "invite" => house.invite(room, person)?,
        _ => house.remove(room, person)?,
    }
    Ok(json!({}))
}

struct Opened {
    server: String,
    room: Room,
    members: Vec<Member>,
}

impl Opened {
    fn of(house: &dyn House, room: &str) -> Answered<Self> {
        Ok(Self {
            server: house.server(),
            room: house.room(room)?,
            members: house.members(room)?,
        })
    }

    fn place(&self) -> Place<'_> {
        Place {
            server: &self.server,
            room: &self.room,
            members: &self.members,
        }
    }
}

pub fn state(house: &dyn House, room: &str) -> Answered<Value> {
    Ok(json!(events::state(&Opened::of(house, room)?.place())))
}

pub fn fact(house: &dyn House, room: &str, kind: &str, key: &str, whole: bool) -> Answered<Value> {
    let opened = Opened::of(house, room)?;
    let found = events::state(&opened.place())
        .into_iter()
        .find(|event| event["type"] == kind && event["state_key"] == key)
        .ok_or_else(|| Refusal::missing("There is no such state"))?;
    Ok(if whole {
        found
    } else {
        found["content"].clone()
    })
}

pub fn members(house: &dyn House, room: &str, ask: &Ask) -> Answered<Value> {
    let (opened, asked) = (Opened::of(house, room)?, ask.asked());
    let place = opened.place();
    let is_wanted = |event: &Value| {
        let state = text(event, "/content/membership");
        asked
            .get("membership")
            .is_none_or(|wanted| state == Some(wanted))
            && asked
                .get("not_membership")
                .is_none_or(|unwanted| state != Some(unwanted))
    };
    let all = opened.members.iter().map(|one| events::member(&place, one));
    let chunk: Vec<Value> = all.filter(is_wanted).collect();
    Ok(json!({ "chunk": chunk }))
}

pub fn joined_members(house: &dyn House, room: &str) -> Answered<Value> {
    let opened = Opened::of(house, room)?;
    let joined: Map<String, Value> = opened
        .members
        .iter()
        .filter(|one| one.standing == Standing::Joined)
        .map(|one| {
            let user = names::user(&one.person.id, &opened.server);
            (user, json!({ "display_name": one.person.name }))
        })
        .collect();
    Ok(json!({ "joined": joined }))
}

fn power_of(level: i64) -> i32 {
    match level {
        100.. => ADMIN,
        50.. => MODERATOR,
        _ => 0,
    }
}

fn set_levels(house: &dyn House, room: &str, content: &Value) -> Answered<()> {
    let server = house.server();
    let users = content["users"].as_object();
    for member in house.members(room)? {
        let user = names::user(&member.person.id, &server);
        let level = users.and_then(|users| users.get(&user));
        let power = power_of(level.and_then(Value::as_i64).unwrap_or_default());
        if power != member.power {
            house.set_power(room, &member.person.id, power)?;
        }
    }
    Ok(())
}

pub fn set_fact(house: &dyn House, room: &str, kind: &str, ask: &Ask) -> Answered<Value> {
    let content = ask.json()?;
    let event = match kind {
        "m.room.name" => house.set_name(room, text(&content, "/name").unwrap_or_default())?,
        "m.room.topic" => house.set_topic(room, text(&content, "/topic").unwrap_or_default())?,
        "m.room.power_levels" => {
            set_levels(house, room, &content)?;
            format!("power_levels-{room}-")
        }
        _ => return Err(Refusal::forbidden("This cannot be changed here")),
    };
    Ok(json!({ "event_id": names::event(&event) }))
}
