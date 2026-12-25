use std::collections::BTreeMap;
use std::error::Error;
use std::sync::{Arc, Mutex};

use chat_sealed::{Engine, EngineError};
use matrix_sdk_crypto::types::requests::{
    AnyIncomingResponse, AnyOutgoingRequest, ToDeviceRequest,
};
use matrix_sdk_crypto::vodozemac::megolm::MegolmMessage;
use matrix_sdk_crypto::{
    DecryptionSettings, EncryptionSettings, EncryptionSyncChanges, TrustRequirement,
};
use matrix_sdk_test::ruma_response_from_json;
use ruma::api::client::keys::{claim_keys, get_keys, upload_keys};
use ruma::api::client::to_device::send_event_to_device;
use ruma::serde::Raw;
use ruma::{OwnedDeviceId, OwnedUserId, RoomId, TransactionId, UserId, room_id, user_id};
use serde_json::{Value, json};

use crate::shelves::Board;

pub type Done<T = ()> = Result<T, Box<dyn Error>>;

const TRIES: usize = 3;

fn room() -> &'static RoomId {
    room_id!("!harbour:x")
}

fn people() -> [&'static UserId; 2] {
    [user_id!("@ada:x"), user_id!("@ben:x")]
}

#[derive(Default)]
struct Kept {
    devices: BTreeMap<(String, String), Value>,
    one_time: BTreeMap<String, BTreeMap<String, Value>>,
    letters: BTreeMap<String, Vec<Value>>,
    said: Vec<Value>,
}

#[derive(Default)]
pub struct Post(Mutex<Kept>);

impl Post {
    fn upload(&self, who: &UserId, device: &str, asked: &upload_keys::v3::Request) -> Value {
        let mut kept = self.0.lock().unwrap();
        if let Some(keys) = &asked.device_keys {
            let keys = keys.deserialize_as_unchecked::<Value>().unwrap();
            kept.devices
                .insert((who.to_string(), device.to_owned()), keys);
        }
        let mine = kept.one_time.entry(who.to_string()).or_default();
        for (id, key) in &asked.one_time_keys {
            let key = key.deserialize_as_unchecked::<Value>().unwrap();
            mine.insert(id.to_string(), key);
        }
        json!({ "one_time_key_counts": { "signed_curve25519": mine.len() } })
    }

    fn query(&self) -> Value {
        let kept = self.0.lock().unwrap();
        let mut found = json!({ "device_keys": { "@ada:x": {}, "@ben:x": {} } });
        for ((who, device), keys) in &kept.devices {
            found["device_keys"][who][device] = keys.clone();
        }
        found
    }

    fn claim(&self, asked: &claim_keys::v3::Request) -> Value {
        let mut kept = self.0.lock().unwrap();
        let mut found = json!({ "one_time_keys": {} });
        for (who, devices) in &asked.one_time_keys {
            for device in devices.keys() {
                let keys = kept.one_time.get_mut(who.as_str()).unwrap();
                let (id, key) = keys.pop_first().unwrap();
                found["one_time_keys"][who.as_str()][device.as_str()] = json!({ id: key });
            }
        }
        found
    }

    fn carry(&self, from: &UserId, asked: &ToDeviceRequest) {
        let mut kept = self.0.lock().unwrap();
        for (who, devices) in &asked.messages {
            for content in devices.values() {
                let content = content.deserialize_as_unchecked::<Value>().unwrap();
                let letter =
                    json!({ "sender": from, "type": asked.event_type, "content": content });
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
}

pub struct Device {
    who: OwnedUserId,
    device: OwnedDeviceId,
    pub shelf: Arc<Board>,
}

impl Device {
    pub fn new(who: &str, device: &str) -> Self {
        Self {
            who: who.try_into().unwrap(),
            device: device.into(),
            shelf: Arc::default(),
        }
    }

    pub async fn engine(&self) -> Done<Engine> {
        let shelf = self.shelf.clone();
        Ok(Engine::open(shelf, &self.who, &self.device).await?)
    }

    async fn asks(&self, engine: &Engine, post: &Post) -> Done {
        let all = engine
            .step(async |machine| machine.outgoing_requests().await.map_err(EngineError::of))
            .await?;
        for asked in all {
            let id = asked.request_id();
            match asked.request() {
                AnyOutgoingRequest::KeysUpload(keys) => {
                    let told = post.upload(&self.who, self.device.as_str(), keys);
                    let told: upload_keys::v3::Response = ruma_response_from_json(&told);
                    sent(engine, id, &told).await?;
                }
                AnyOutgoingRequest::KeysQuery(_) => {
                    let told: get_keys::v3::Response = ruma_response_from_json(&post.query());
                    sent(engine, id, &told).await?;
                }
                AnyOutgoingRequest::ToDeviceRequest(letter) => {
                    post.carry(&self.who, letter);
                    sent(engine, id, &send_event_to_device::v3::Response::new()).await?;
                }
                other => panic!("nobody answers {other:?}"),
            }
        }
        Ok(())
    }

    pub async fn greets(&self, post: &Post) {
        let mut last = String::new();
        for _ in 0..TRIES {
            match self.greeted(post).await {
                Ok(()) => {
                    return;
                }
                Err(error) => last = error.to_string(),
            }
        }
        panic!("{} cannot greet: {last}", self.who);
    }

    async fn greeted(&self, post: &Post) -> Done {
        let engine = self.engine().await?;
        engine
            .step(async |machine| {
                let done = machine.update_tracked_users(people()).await;
                done.map_err(EngineError::of)
            })
            .await?;
        self.asks(&engine, post).await?;
        engine
            .step(async |machine| {
                let done = machine.mark_all_tracked_users_as_dirty().await;
                done.map_err(EngineError::of)
            })
            .await?;
        self.asks(&engine, post).await
    }

    pub async fn says(&self, post: &Post, text: &str) {
        let mut last = String::new();
        for _ in 0..TRIES {
            match self.said(post, text).await {
                Ok(()) => {
                    return;
                }
                Err(error) => last = error.to_string(),
            }
        }
        panic!("{} cannot say {text}: {last}", self.who);
    }

    async fn said(&self, post: &Post, text: &str) -> Done {
        let engine = self.engine().await?;
        self.said_with(&engine, post, text).await
    }

    pub async fn said_with(&self, engine: &Engine, post: &Post, text: &str) -> Done {
        let missing = engine
            .step(async |machine| {
                let missing = machine.get_missing_sessions(people().into_iter()).await;
                missing.map_err(EngineError::of)
            })
            .await?;
        if let Some((id, asked)) = missing {
            let told: claim_keys::v3::Response = ruma_response_from_json(&post.claim(&asked));
            sent(engine, &id, &told).await?;
        }
        let shares = engine
            .step(async |machine| {
                let settings = EncryptionSettings {
                    rotation_period_msgs: 3,
                    ..EncryptionSettings::default()
                };
                let shares = machine.share_room_key(room(), people().into_iter(), settings);
                shares.await.map_err(EngineError::of)
            })
            .await?;
        for letter in shares {
            post.carry(&self.who, &letter);
            let told = send_event_to_device::v3::Response::new();
            sent(engine, &letter.txn_id, &told).await?;
        }
        let words = Raw::new(&json!({ "msgtype": "m.text", "body": text }))?.cast_unchecked();
        let sealed = engine
            .step(async |machine| {
                let sealed = machine.encrypt_room_event_raw(room(), "m.room.message", &words);
                sealed.await.map_err(EngineError::of)
            })
            .await?;
        let mut kept = post.0.lock().unwrap();
        let number = kept.said.len();
        kept.said.push(json!({
            "type": "m.room.encrypted", "event_id": format!("${number}"), "sender": self.who,
            "origin_server_ts": 1, "room_id": room(), "content": sealed.content,
        }));
        Ok(())
    }

    pub async fn hears(&self, post: &Post) {
        let mut last = String::new();
        for _ in 0..TRIES {
            match self.heard(post).await {
                Ok(()) => {
                    post.0.lock().unwrap().letters.remove(self.who.as_str());
                    return;
                }
                Err(error) => last = error.to_string(),
            }
        }
        panic!("{} cannot hear: {last}", self.who);
    }

    async fn heard(&self, post: &Post) -> Done {
        let engine = self.engine().await?;
        let letters = post
            .0
            .lock()
            .unwrap()
            .letters
            .get(self.who.as_str())
            .cloned();
        let letters = letters.unwrap_or_default();
        let to_device_events = letters
            .iter()
            .map(|one| Raw::new(one).unwrap().cast_unchecked());
        let changes = EncryptionSyncChanges {
            to_device_events: to_device_events.collect(),
            changed_devices: &Default::default(),
            one_time_keys_counts: &Default::default(),
            unused_fallback_keys: None,
            next_batch_token: None,
        };
        engine
            .step(async |machine| {
                let heard = machine.receive_sync_changes(changes, &settings()).await;
                heard.map_err(EngineError::of)
            })
            .await?;
        self.asks(&engine, post).await
    }

    pub async fn reads(&self, post: &Post) -> String {
        self.reads_all(post).await.pop().unwrap()
    }

    pub async fn reads_all(&self, post: &Post) -> Vec<String> {
        let engine = self.engine().await.unwrap();
        let said = post.0.lock().unwrap().said.clone();
        let settings = settings();
        let mut texts = Vec::new();
        for one in said {
            let event = Raw::new(&one).unwrap().cast_unchecked();
            let opened = engine
                .step(async |machine| {
                    let opened = machine.decrypt_room_event(&event, room(), &settings);
                    opened.await.map_err(EngineError::of)
                })
                .await;
            let opened = opened.unwrap_or_else(|error| panic!("{}: {error} {one}", self.who));
            let event = opened.event.deserialize_as_unchecked::<Value>().unwrap();
            texts.push(event["content"]["body"].as_str().unwrap().to_owned());
        }
        texts
    }
}

async fn sent<'a>(
    engine: &Engine,
    id: &TransactionId,
    told: impl Into<AnyIncomingResponse<'a>>,
) -> Done {
    let done = engine
        .step(async |machine| {
            let done = machine.mark_request_as_sent(id, told).await;
            done.map_err(EngineError::of)
        })
        .await;
    Ok(done?)
}

fn settings() -> DecryptionSettings {
    DecryptionSettings {
        sender_device_trust_requirement: TrustRequirement::Untrusted,
    }
}
