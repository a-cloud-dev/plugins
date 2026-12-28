use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use chat_sealed::{Desk, Letter};
use serde_json::{Value, json};

use crate::shelves::Board;

#[derive(Default)]
struct Kept {
    devices: BTreeMap<(String, String), Value>,
    spare: BTreeMap<(String, String), BTreeMap<String, Value>>,
    identities: BTreeMap<String, Value>,
    letters: BTreeMap<(String, String), Vec<Value>>,
}

#[derive(Default)]
pub struct Home(Mutex<Kept>);

pub struct Seat {
    pub desk: Desk,
    who: String,
    device: String,
}

fn fields(value: &Value) -> impl Iterator<Item = (&String, &Value)> {
    value.as_object().into_iter().flatten()
}

fn add(into: &mut Value, more: &Value) {
    for (signer, keys) in fields(&more["signatures"]) {
        for (key, value) in fields(keys) {
            into["signatures"][signer][key] = value.clone();
        }
    }
}

impl Home {
    fn upload(&self, seat: &Seat, body: &Value) -> Value {
        let mut kept = self.0.lock().unwrap();
        let place = (seat.who.clone(), seat.device.clone());
        if body["device_keys"].is_object() {
            let keys = body["device_keys"].clone();
            kept.devices.insert(place.clone(), keys);
        }
        let mine = kept.spare.entry(place).or_default();
        for (id, key) in fields(&body["one_time_keys"]) {
            mine.insert(id.clone(), key.clone());
        }
        json!({ "one_time_key_counts": { "signed_curve25519": mine.len() } })
    }

    fn query(&self, body: &Value) -> Value {
        let kept = self.0.lock().unwrap();
        let mut found = json!({ "device_keys": {} });
        for (who, _) in fields(&body["device_keys"]) {
            found["device_keys"][who] = json!({});
            for ((_, device), keys) in kept.devices.iter().filter(|((one, _), _)| one == who) {
                found["device_keys"][who][device] = keys.clone();
            }
            for (kind, key) in kept.identities.get(who).into_iter().flat_map(fields) {
                found[format!("{kind}s")][who] = key.clone();
            }
        }
        found
    }

    fn claim(&self, body: &Value) -> Value {
        let mut kept = self.0.lock().unwrap();
        let mut found = json!({ "one_time_keys": {} });
        for (who, devices) in fields(&body["one_time_keys"]) {
            for (device, _) in fields(devices) {
                let keys = kept.spare.get_mut(&(who.clone(), device.clone()));
                if let Some((id, key)) = keys.and_then(BTreeMap::pop_first) {
                    found["one_time_keys"][who][device] = json!({ id: key });
                }
            }
        }
        found
    }

    fn sign(&self, body: &Value) -> Value {
        let mut kept = self.0.lock().unwrap();
        for (who, targets) in fields(body) {
            for (target, signed) in fields(targets) {
                if let Some(keys) = kept.devices.get_mut(&(who.clone(), target.clone())) {
                    add(keys, signed);
                } else if let Some(all) = kept.identities.get_mut(who) {
                    add(&mut all["master_key"], signed);
                }
            }
        }
        json!({ "failures": {} })
    }

    fn carry(&self, seat: &Seat, kind: &str, body: &Value) -> Value {
        let mut kept = self.0.lock().unwrap();
        for (who, devices) in fields(&body["messages"]) {
            for (device, content) in fields(devices) {
                let all = kept.devices.keys().filter(|(one, _)| one == who);
                let all: Vec<_> = all
                    .filter(|(_, one)| device == "*" || one == device)
                    .cloned()
                    .collect();
                for place in all {
                    let letter = json!({ "sender": seat.who, "type": kind, "content": content });
                    kept.letters.entry(place).or_default().push(letter);
                }
            }
        }
        json!({})
    }

    pub async fn takes(&self, seat: &Seat, letters: Vec<Letter>) {
        for Letter {
            id,
            kind,
            path,
            body,
            ..
        } in letters
        {
            let answer = match path.split('/').collect::<Vec<_>>().as_slice() {
                ["keys", "upload"] => self.upload(seat, &body),
                ["keys", "query"] => self.query(&body),
                ["keys", "claim"] => self.claim(&body),
                ["keys", "signatures", "upload"] => self.sign(&body),
                ["keys", "device_signing", "upload"] => {
                    let mut kept = self.0.lock().unwrap();
                    kept.identities.insert(seat.who.clone(), body);
                    json!({})
                }
                ["sendToDevice", kind, _] => self.carry(seat, kind, &body),
                other => panic!("nobody answers {other:?}"),
            };
            seat.desk.told(&id, kind, &answer).await.unwrap();
        }
    }

    pub async fn turn(&self, seats: &[&Seat]) {
        for _ in 0..6 {
            for seat in seats {
                let place = (seat.who.clone(), seat.device.clone());
                let news = self.0.lock().unwrap().letters.remove(&place);
                let news = json!({ "toDevice": news.unwrap_or_default() });
                seat.desk.hears(news).await.unwrap();
                self.takes(seat, seat.desk.goes_on().await.unwrap()).await;
                self.takes(seat, seat.desk.letters().await.unwrap()).await;
            }
        }
    }

    pub async fn enter(&self, who: &str, device: &str) -> Seat {
        let shelf = Arc::new(Board::default());
        let desk = Desk::open(shelf, who, device).await.unwrap();
        let (who, device) = (who.to_owned(), device.to_owned());
        let seat = Seat { desk, who, device };
        self.takes(&seat, seat.desk.letters().await.unwrap()).await;
        seat
    }

    pub async fn looks(&self, seat: &Seat, people: &[&str]) {
        let people: Vec<Value> = people.iter().map(|one| json!(one)).collect();
        let news = json!({ "deviceLists": { "changed": people } });
        let ids: Vec<String> = people
            .iter()
            .map(|one| one.as_str().unwrap().to_owned())
            .collect();
        seat.desk.knows(&ids).await.unwrap();
        seat.desk.hears(news).await.unwrap();
        self.takes(seat, seat.desk.letters().await.unwrap()).await;
    }
}
