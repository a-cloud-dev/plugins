use std::collections::BTreeMap;
use std::sync::Mutex;

use matrix_sdk_crypto::types::requests::{ToDeviceRequest, UploadSigningKeysRequest};
use matrix_sdk_crypto::vodozemac::megolm::MegolmMessage;
use ruma::api::client::keys::upload_signatures::v3::Request as Signed;
use ruma::api::client::keys::{claim_keys, upload_keys};
use ruma::{RoomId, UserId};
use serde_json::{Value, json};

#[derive(Default)]
struct Kept {
    devices: BTreeMap<(String, String), Value>,
    one_time: BTreeMap<(String, String), BTreeMap<String, Value>>,
    signing: BTreeMap<String, UploadSigningKeysRequest>,
    letters: BTreeMap<String, Vec<Value>>,
    said: Vec<Value>,
}

#[derive(Default)]
pub struct Post(Mutex<Kept>);

impl Post {
    pub fn upload(&self, who: &UserId, device: &str, asked: &upload_keys::v3::Request) -> Value {
        let mut kept = self.0.lock().unwrap();
        if let Some(keys) = &asked.device_keys {
            let keys = keys.deserialize_as_unchecked::<Value>().unwrap();
            kept.devices
                .insert((who.to_string(), device.to_owned()), keys);
        }
        let place = (who.to_string(), device.to_owned());
        let mine = kept.one_time.entry(place).or_default();
        for (id, key) in &asked.one_time_keys {
            let key = key.deserialize_as_unchecked::<Value>().unwrap();
            mine.insert(id.to_string(), key);
        }
        json!({ "one_time_key_counts": { "signed_curve25519": mine.len() } })
    }

    pub fn query(&self) -> Value {
        let kept = self.0.lock().unwrap();
        let mut found = json!({ "device_keys": { "@ada:x": {}, "@ben:x": {} } });
        for ((who, device), keys) in &kept.devices {
            found["device_keys"][who][device] = keys.clone();
        }
        for (who, keys) in &kept.signing {
            found["master_keys"][who] = json!(keys.master_key);
            found["self_signing_keys"][who] = json!(keys.self_signing_key);
            found["user_signing_keys"][who] = json!(keys.user_signing_key);
        }
        found
    }

    pub fn sign(&self, who: &UserId, keys: UploadSigningKeysRequest, asked: &Signed) {
        self.0.lock().unwrap().signing.insert(who.to_string(), keys);
        self.sign_devices(who, asked);
    }

    pub fn sign_devices(&self, who: &UserId, asked: &Signed) {
        let mut kept = self.0.lock().unwrap();
        for (id, signed) in asked.signed_keys.values().flat_map(|all| all.iter()) {
            let signed: Value = serde_json::from_str(signed.get()).unwrap();
            let place = (who.to_string(), id.to_string());
            let Some(device) = kept.devices.get_mut(&place) else {
                continue;
            };
            let theirs = signed["signatures"][who.as_str()].as_object().unwrap();
            for (key, value) in theirs {
                device["signatures"][who.as_str()][key] = value.clone();
            }
        }
    }

    pub fn delivered(&self, who: &UserId, device: &str) {
        let mut kept = self.0.lock().unwrap();
        if let Some(letters) = kept.letters.get_mut(who.as_str()) {
            letters.retain(|one| one["for"] != device);
        }
    }

    pub fn letters_to(&self, who: &UserId, device: &str) -> Vec<Value> {
        let kept = self.0.lock().unwrap();
        let mut letters = kept.letters.get(who.as_str()).cloned().unwrap_or_default();
        letters.retain(|one| one["for"] == device);
        letters
    }

    pub fn claim(&self, asked: &claim_keys::v3::Request) -> Value {
        let mut kept = self.0.lock().unwrap();
        let mut found = json!({ "one_time_keys": {} });
        for (who, devices) in &asked.one_time_keys {
            for device in devices.keys() {
                let place = (who.to_string(), device.to_string());
                let keys = kept.one_time.get_mut(&place).unwrap();
                let (id, key) = keys.pop_first().unwrap();
                found["one_time_keys"][who.as_str()][device.as_str()] = json!({ id: key });
            }
        }
        found
    }

    pub fn carry(&self, from: &UserId, asked: &ToDeviceRequest) {
        let mut kept = self.0.lock().unwrap();
        for (who, devices) in &asked.messages {
            for (device, content) in devices {
                let content = content.deserialize_as_unchecked::<Value>().unwrap();
                let letter = json!({ "sender": from, "type": asked.event_type, "content": content, "for": device });
                kept.letters
                    .entry(who.to_string())
                    .or_default()
                    .push(letter);
            }
        }
    }

    pub fn places(&self) -> Vec<(String, u32)> {
        let kept = self.0.lock().unwrap();
        let place = |said: &Value| {
            let sealed = said["content"]["ciphertext"].as_str().unwrap();
            let message = MegolmMessage::from_base64(sealed).unwrap();
            let session = said["content"]["session_id"].as_str().unwrap();
            (session.to_owned(), message.message_index())
        };
        kept.said.iter().map(place).collect()
    }

    pub fn say(&self, who: &UserId, room: &RoomId, content: Value) {
        let mut kept = self.0.lock().unwrap();
        let number = kept.said.len();
        kept.said.push(json!({
            "type": "m.room.encrypted", "event_id": format!("${number}"), "sender": who,
            "origin_server_ts": 1, "room_id": room, "content": content,
        }));
    }

    pub fn said(&self) -> Vec<Value> {
        self.0.lock().unwrap().said.clone()
    }
}
