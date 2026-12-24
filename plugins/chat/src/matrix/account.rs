use std::collections::BTreeMap;

use acloud::serde_json::{Value, json};

use super::house::{House, Notify, Person, Room, Session, Standing, Status};
use super::names;
use super::rules;
use super::wire::{Answered, Ask, Refusal, Reply, text};

const PASSWORD: &str = "m.login.password";
const FILTER: &str = "acloud.filter.";
const FOUND: u32 = 50;

pub fn versions() -> Value {
    json!({
        "versions": ["r0.6.1", "v1.1", "v1.2", "v1.3", "v1.4", "v1.5", "v1.6"],
        "unstable_features": { (super::short::NAME): true },
    })
}

pub fn well_known(house: &dyn House) -> Value {
    json!({
        "m.homeserver": { "base_url": house.address() },
        "io.element.e2ee": { "default": false },
    })
}

pub fn capabilities() -> Value {
    let version = super::events::ROOM_VERSION;
    json!({ "capabilities": {
        "m.change_password": { "enabled": false },
        "m.room_versions": { "default": version, "available": { version: "stable" } },
        "m.set_displayname": { "enabled": false },
        "m.set_avatar_url": { "enabled": false },
        "m.3pid_changes": { "enabled": false },
    }})
}

pub fn flows() -> Value {
    json!({ "flows": [{ "type": PASSWORD }] })
}

fn login_name(body: &Value, server: &str) -> Option<String> {
    let name = text(body, "/identifier/user").or_else(|| text(body, "/user"))?;
    let bare = name
        .strip_prefix('@')
        .map(|_| names::person_of(name, server).ok());
    bare.unwrap_or(Some(name)).map(str::to_owned)
}

pub fn login(house: &dyn House, ask: &Ask) -> Answered<Value> {
    let (body, server) = (ask.json()?, house.server());
    if text(&body, "/type") != Some(PASSWORD) {
        return Err(Refusal::new(400, "M_UNKNOWN", "Unknown way to sign in"));
    }
    let password = text(&body, "/password").ok_or_else(|| Refusal::absent("password"))?;
    let name = login_name(&body, &server).ok_or_else(|| Refusal::absent("identifier"))?;
    let device = (
        text(&body, "/device_id").unwrap_or_default(),
        text(&body, "/initial_device_display_name").unwrap_or_default(),
    );
    let signed = house.sign_in(&name, password, device)?;
    Ok(json!({
        "user_id": names::user(&signed.session.person.id, &server),
        "access_token": signed.token,
        "device_id": signed.session.device,
        "home_server": server,
        "well_known": { "m.homeserver": { "base_url": house.address() } },
    }))
}

pub fn whoami(house: &dyn House, me: &Session) -> Value {
    json!({
        "user_id": names::user(&me.person.id, &house.server()),
        "device_id": me.device,
        "is_guest": false,
    })
}

fn known(house: &dyn House, user: &str) -> Answered<Person> {
    let server = house.server();
    house
        .person(names::person_of(user, &server)?)?
        .ok_or_else(|| Refusal::missing("Unknown person"))
}

pub fn profile(house: &dyn House, user: &str, part: Option<&str>) -> Answered<Value> {
    let person = known(house, user)?;
    match part {
        None | Some("displayname") => Ok(json!({ "displayname": person.name })),
        Some("avatar_url") => Ok(json!({})),
        Some(_) => Err(Refusal::missing("There is no such part")),
    }
}

pub fn directory(house: &dyn House, ask: &Ask) -> Answered<Value> {
    let (body, server) = (ask.json()?, house.server());
    let words = text(&body, "/search_term").ok_or_else(|| Refusal::absent("search_term"))?;
    let limit = body["limit"]
        .as_u64()
        .and_then(|limit| u32::try_from(limit).ok())
        .unwrap_or(FOUND)
        .clamp(1, FOUND);
    let found = house.people(words, limit + 1)?;
    let shown = usize::try_from(limit).unwrap_or(usize::MAX);
    let results: Vec<Value> = found
        .iter()
        .take(shown)
        .map(|person| json!({ "user_id": names::user(&person.id, &server), "display_name": person.name }))
        .collect();
    Ok(json!({ "results": results, "limited": found.len() > shown }))
}

pub fn presence(house: &dyn House, user: &str) -> Answered<Value> {
    let status = house.status(&known(house, user)?.id)?;
    Ok(json!({ "presence": status.presence, "status_msg": status.words }))
}

fn own(house: &dyn House, me: &Session, user: &str) -> Answered<()> {
    if user == names::user(&me.person.id, &house.server()) {
        return Ok(());
    }
    Err(Refusal::forbidden("This belongs to somebody else"))
}

pub fn set_presence(house: &dyn House, me: &Session, user: &str, ask: &Ask) -> Answered<Value> {
    own(house, me, user)?;
    let body = ask.json()?;
    let presence = text(&body, "/presence").ok_or_else(|| Refusal::absent("presence"))?;
    if !matches!(presence, "online" | "unavailable" | "offline") {
        return Err(Refusal::invalid("Unknown presence"));
    }
    house.set_status(&Status {
        presence: presence.to_owned(),
        words: text(&body, "/status_msg").unwrap_or_default().to_owned(),
    })?;
    Ok(json!({}))
}

pub fn devices(house: &dyn House, wanted: Option<&str>) -> Answered<Value> {
    let told = |device: &super::house::Device| json!({ "device_id": device.id, "display_name": device.name, "last_seen_ip": null, "last_seen_ts": device.seen });
    let all = house.devices()?;
    match wanted {
        None => Ok(json!({ "devices": all.iter().map(told).collect::<Vec<_>>() })),
        Some(id) => all
            .iter()
            .find(|device| device.id == id)
            .map(told)
            .ok_or_else(|| Refusal::missing("Unknown device")),
    }
}

fn mark(text: &str) -> String {
    let mixed = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |sum, byte| {
        (sum ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{mixed:016x}")
}

pub fn filters(
    house: &dyn House,
    me: &Session,
    (user, id): (&str, Option<&str>),
    ask: &Ask,
) -> Answered<Value> {
    own(house, me, user)?;
    if let Some(id) = id {
        return filter(house, id);
    }
    let body = ask.json()?;
    let id = mark(&body.to_string());
    let kind = format!("{FILTER}{id}");
    if house.kept(None, &kind)?.is_none() {
        house.keep(None, &kind, &body)?;
    }
    Ok(json!({ "filter_id": id }))
}

pub fn filter(house: &dyn House, id: &str) -> Answered<Value> {
    house
        .kept(None, &format!("{FILTER}{id}"))?
        .ok_or_else(|| Refusal::missing("Unknown filter"))
}

pub fn is_filter(kind: &str) -> bool {
    kind.starts_with(FILTER)
}

fn direct(house: &dyn House, rooms: &[Room], server: &str) -> Answered<Value> {
    let me = house.session().map(|session| session.person.id);
    let mut with: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for room in rooms.iter().filter(|room| room.direct) {
        let members = house.members(&room.id)?;
        let other = members
            .iter()
            .find(|one| Some(&one.person.id) != me.as_ref());
        if let Some(other) = other {
            with.entry(names::user(&other.person.id, server))
                .or_default()
                .push(names::room(&room.id, server));
        }
    }
    Ok(json!(with))
}

pub fn shown(rooms: &[Room], house: &dyn House, server: &str) -> Answered<Vec<Value>> {
    Ok(vec![
        json!({ "type": "m.direct", "content": direct(house, rooms, server)? }),
        json!({ "type": "m.push_rules", "content": { "global": rules::all(rooms, house) } }),
    ])
}

pub fn data(
    house: &dyn House,
    me: &Session,
    (user, room, kind): (&str, Option<&str>, &str),
    ask: &Ask,
) -> Answered<Value> {
    own(house, me, user)?;
    let made = kind == "m.direct" || kind == "m.push_rules";
    let is_general = made && room.is_none();
    if is_filter(kind) {
        return Err(Refusal::forbidden("This name is taken"));
    }
    if ask.method == "GET" {
        if is_general {
            let all = shown(&house.rooms()?, house, &house.server())?;
            let found = all.into_iter().find(|event| event["type"] == kind);
            return Ok(found
                .map(|event| event["content"].clone())
                .unwrap_or_default());
        }
        let found = house.kept(room, kind)?;
        return found.ok_or_else(|| Refusal::missing("Nothing is kept under this name"));
    }
    if !is_general {
        house.keep(room, kind, &ask.json()?)?;
    }
    Ok(json!({}))
}

pub fn tags(
    house: &dyn House,
    me: &Session,
    (user, room, tag): (&str, &str, Option<&str>),
    ask: &Ask,
) -> Answered<Value> {
    own(house, me, user)?;
    let mut kept = house
        .kept(Some(room), "m.tag")?
        .unwrap_or_else(|| json!({ "tags": {} }));
    let Some(tag) = tag else { return Ok(kept) };
    if ask.method == "DELETE" {
        if let Some(tags) = kept["tags"].as_object_mut() {
            tags.remove(tag);
        }
    } else {
        kept["tags"][tag] = ask.json()?;
    }
    house.keep(Some(room), "m.tag", &kept)?;
    Ok(json!({}))
}

pub fn notify(
    house: &dyn House,
    (kind, name): (&str, &str),
    method: &str,
    ask: &Ask,
) -> Answered<Value> {
    let server = house.server();
    let room = names::room_of(name, &server)
        .map_err(|_| Refusal::forbidden("Only rules of a room can be changed"))?;
    let level = match (method, kind) {
        ("DELETE", "room" | "override") => Notify::Everything,
        ("PUT", "room" | "override") => rules::wanted(kind, &ask.json()?),
        _ => return Err(Refusal::forbidden("Only rules of a room can be changed")),
    };
    house.set_notify(room, level)?;
    Ok(json!({}))
}

pub fn public_rooms() -> Reply {
    Reply::from(json!({ "chunk": [], "total_room_count_estimate": 0 }))
}

pub fn is_joined(room: &Room) -> bool {
    room.standing == Standing::Joined
}
