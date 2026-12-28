use std::collections::BTreeMap;

use acloud::serde_json::{Map, Value, json};

use super::house::{House, OneTime, Posted, Ring, Session, Signature};
use super::marks::{Marks, remembered};
use super::names;
use super::wire::{Answered, Ask, Refusal, Reply, text};

const MOST: usize = 500;
const PASSWORD: &str = "m.login.password";

fn too_many() -> Refusal {
    Refusal::new(413, "M_TOO_LARGE", "Too many at once")
}

fn malformed(message: &str) -> Refusal {
    Refusal::new(400, "M_BAD_JSON", message)
}

fn one_time(found: &Value) -> Answered<Vec<OneTime>> {
    let all = found.as_object().into_iter().flatten();
    all.map(|(name, value)| {
        let (algorithm, id) = name
            .split_once(':')
            .ok_or_else(|| malformed("Key names look like algorithm:id"))?;
        Ok(OneTime {
            algorithm: algorithm.to_owned(),
            id: id.to_owned(),
            value: value.clone(),
        })
    })
    .collect()
}

pub fn upload(house: &dyn House, me: &Session, ask: &Ask) -> Answered<Value> {
    let body = ask.json()?;
    if let Some(keys) = body.get("device_keys").filter(|keys| !keys.is_null()) {
        let own = names::user(&me.person.id, &house.server());
        if keys["user_id"] != own.as_str() || keys["device_id"] != me.device.as_str() {
            return Err(malformed("Device keys must name your own user and device"));
        }
        house.set_device(keys)?;
    }
    for (name, is_spare) in [("fallback_keys", true), ("one_time_keys", false)] {
        let keys = one_time(&body[name])?;
        if keys.len() > MOST {
            return Err(too_many());
        }
        if !keys.is_empty() {
            house.bring_keys(&keys, is_spare)?;
        }
    }
    Ok(json!({ "one_time_key_counts": house.key_counts()?.0 }))
}

fn signed(mut keys: Value, id: &str, ring: &Ring, server: &str) -> Value {
    for one in ring.signatures.iter().filter(|one| one.target == id) {
        let signer = names::user(&one.signer, server);
        keys["signatures"][signer][&one.key] = json!(one.value);
    }
    keys
}

fn id_of(key: &Value) -> String {
    let first = key["keys"].as_object().and_then(|keys| keys.keys().next());
    first
        .and_then(|name| name.split_once(':'))
        .map(|(_, id)| id.to_owned())
        .unwrap_or_default()
}

fn devices(ring: &Ring, wanted: &Value, server: &str) -> Value {
    let wanted = wanted.as_array().filter(|all| !all.is_empty());
    let shown = ring
        .devices
        .iter()
        .filter(|(device, _)| wanted.is_none_or(|all| all.iter().any(|one| one == *device)));
    let told: Map<String, Value> = shown
        .map(|(device, keys)| {
            let mut keys = signed(keys.clone(), device, ring, server);
            keys["unsigned"] = json!({});
            (device.clone(), keys)
        })
        .collect();
    Value::Object(told)
}

pub fn query(house: &dyn House, me: &Session, ask: &Ask) -> Answered<Value> {
    let (body, server) = (ask.json()?, house.server());
    let empty = Map::new();
    let asked = body["device_keys"].as_object().unwrap_or(&empty);
    if asked.len() > MOST {
        return Err(too_many());
    }
    let people: Vec<String> = asked
        .keys()
        .filter_map(|user| names::person_of(user, &server).ok())
        .map(str::to_owned)
        .collect();
    let mut told = json!({ "device_keys": {}, "master_keys": {}, "self_signing_keys": {}, "user_signing_keys": {}, "failures": {} });
    for person in &people {
        told["device_keys"][names::user(person, &server)] = json!({});
    }
    for ring in house.rings(&people)? {
        let user = names::user(&ring.person, &server);
        told["device_keys"][&user] = devices(&ring, &asked[&user], &server);
        for (kind, key) in &ring.crossing {
            if kind != "user_signing" || ring.person == me.person.id {
                let id = id_of(key);
                told[format!("{kind}_keys")][&user] = signed(key.clone(), &id, &ring, &server);
            }
        }
    }
    Ok(told)
}

pub fn claim(house: &dyn House, ask: &Ask) -> Answered<Value> {
    let (body, server) = (ask.json()?, house.server());
    let mut told = json!({});
    let mut count = 0;
    for (user, devices) in body["one_time_keys"].as_object().into_iter().flatten() {
        let Ok(person) = names::person_of(user, &server) else {
            continue;
        };
        for (device, algorithm) in devices.as_object().into_iter().flatten() {
            count += 1;
            if count > MOST {
                return Err(too_many());
            }
            let algorithm = algorithm.as_str().unwrap_or_default();
            if let Some(key) = house.claim(person, device, algorithm)? {
                told[user][device][format!("{algorithm}:{}", key.id)] = key.value;
            }
        }
    }
    Ok(json!({ "one_time_keys": told, "failures": {} }))
}

pub fn changes(house: &dyn House, ask: &Ask) -> Answered<Value> {
    let asked = ask.asked();
    let from = asked.get("from").ok_or_else(|| Refusal::absent("from"))?;
    let known: Option<Marks> = remembered(house, "", from)?;
    let before = known.ok_or_else(|| Refusal::invalid("Unknown sync position"))?;
    Ok(moved(&before.people, &house.near()?, &house.server()))
}

pub fn moved(before: &BTreeMap<String, i64>, now: &BTreeMap<String, i64>, server: &str) -> Value {
    let named = |person: &String| names::user(person, server);
    let changed: Vec<String> = now
        .iter()
        .filter(|(person, revision)| before.get(*person) != Some(revision))
        .map(|(person, _)| named(person))
        .collect();
    let left: Vec<String> = before
        .keys()
        .filter(|person| !now.contains_key(*person))
        .map(named)
        .collect();
    json!({ "changed": changed, "left": left })
}

fn challenge(message: Option<&str>) -> Reply {
    let mut body = json!({ "flows": [{ "stages": [PASSWORD] }], "params": {}, "session": "keys" });
    if let Some(message) = message {
        body["errcode"] = json!("M_FORBIDDEN");
        body["error"] = json!(message);
    }
    Reply::with(401, &body)
}

fn crossing(body: &Value, own: &str) -> Answered<Vec<(&'static str, Value)>> {
    let mut found = Vec::new();
    for kind in ["master", "self_signing", "user_signing"] {
        let Some(key) = body.get(format!("{kind}_key")).filter(|key| !key.is_null()) else {
            continue;
        };
        let usage = key["usage"].as_array();
        if key["user_id"] != own || !usage.is_some_and(|all| all.iter().any(|one| one == kind)) {
            return Err(malformed("The key must name your user and its usage"));
        }
        found.push((kind, key.clone()));
    }
    Ok(found)
}

pub fn set_crossing(house: &dyn House, me: &Session, ask: &Ask) -> Answered {
    let body = ask.json()?;
    let found = crossing(&body, &names::user(&me.person.id, &house.server()))?;
    let rings = house.rings(std::slice::from_ref(&me.person.id))?;
    let known = rings.first().map(|ring| ring.crossing.clone());
    let known = known.unwrap_or_default();
    let is_other = |(kind, key): &(&str, Value)| {
        known
            .get(*kind)
            .is_some_and(|before| before["keys"] != key["keys"])
    };
    if found.iter().any(is_other) {
        let Some(password) = text(&body, "/auth/password") else {
            return Ok(challenge(None));
        };
        if !house.confirm(password)? {
            return Ok(challenge(Some("Invalid password")));
        }
    }
    for (kind, key) in &found {
        house.set_crossing(kind, key)?;
    }
    Ok(json!({}).into())
}

fn signatures(objects: &Value, person: &str, own: &str, me: &str) -> Answered<Vec<Signature>> {
    let mut found = Vec::new();
    for (target, object) in objects.as_object().into_iter().flatten() {
        for (signer, all) in object["signatures"].as_object().into_iter().flatten() {
            if signer != own {
                return Err(Refusal::forbidden("You can only bring your own signatures"));
            }
            for (key, value) in all.as_object().into_iter().flatten() {
                found.push(Signature {
                    person: person.to_owned(),
                    target: target.clone(),
                    signer: me.to_owned(),
                    key: key.clone(),
                    value: value.as_str().unwrap_or_default().to_owned(),
                });
            }
        }
    }
    Ok(found)
}

pub fn sign(house: &dyn House, me: &Session, ask: &Ask) -> Answered<Value> {
    let (body, server) = (ask.json()?, house.server());
    let own = names::user(&me.person.id, &server);
    let mut found = Vec::new();
    for (user, objects) in body.as_object().into_iter().flatten() {
        let person = names::person_of(user, &server)?;
        found.extend(signatures(objects, person, &own, &me.person.id)?);
    }
    if found.len() > MOST {
        return Err(too_many());
    }
    house.sign(&found)?;
    Ok(json!({ "failures": {} }))
}

pub fn post(house: &dyn House, kind: &str, ask: &Ask) -> Answered<Value> {
    let (body, server) = (ask.json()?, house.server());
    let mut posted = Vec::new();
    for (user, devices) in body["messages"].as_object().into_iter().flatten() {
        let Ok(person) = names::person_of(user, &server) else {
            continue;
        };
        for (device, content) in devices.as_object().into_iter().flatten() {
            posted.push(Posted {
                person: person.to_owned(),
                device: device.clone(),
                content: content.clone(),
            });
        }
    }
    if posted.len() > MOST {
        return Err(too_many());
    }
    house.post(kind, &posted)?;
    Ok(json!({}))
}

pub struct Locks {
    pub lists: Value,
    pub spare: Vec<String>,
}

pub fn locks(house: &dyn House, since: Option<&Marks>, marks: &mut Marks) -> Answered<Locks> {
    marks.people = house.near()?;
    let (counts, spare) = house.key_counts()?;
    marks.keys = counts;
    let lists = since.map_or_else(
        || json!({ "changed": [], "left": [] }),
        |before| moved(&before.people, &marks.people, &house.server()),
    );
    Ok(Locks { lists, spare })
}

pub fn mail(house: &dyn House, taken: i64) -> Answered<(Vec<Value>, i64)> {
    if taken > 0 {
        house.taken(taken)?;
    }
    let (server, waiting) = (house.server(), house.waiting()?);
    let last = waiting.last().map_or(taken, |one| one.number);
    let told = waiting.into_iter().map(|one| {
        json!({ "type": one.kind, "sender": names::user(&one.sender, &server), "content": one.content })
    });
    Ok((told.collect(), last))
}

pub fn news(house: &dyn House, (taken, before): (i64, &BTreeMap<String, i64>)) -> Answered<Value> {
    let (post, last) = mail(house, taken)?;
    let people = house.near()?;
    let (counts, unused) = house.key_counts()?;
    let mut told = moved(before, &people, &house.server());
    told["toDevice"] = json!(post);
    told["taken"] = json!(last);
    told["rings"] = json!(people);
    told["counts"] = json!(counts);
    told["unused"] = json!(unused);
    Ok(told)
}
