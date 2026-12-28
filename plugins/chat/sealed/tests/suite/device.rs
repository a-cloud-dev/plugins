use std::error::Error;
use std::sync::Arc;

use chat_sealed::{Engine, EngineError, policy};
use matrix_sdk_crypto::types::requests::{AnyIncomingResponse, AnyOutgoingRequest};
use matrix_sdk_crypto::{CollectStrategy, EncryptionSettings, EncryptionSyncChanges};
use matrix_sdk_test::ruma_response_from_json;
use ruma::api::client::keys::{claim_keys, get_keys, upload_keys};
use ruma::api::client::to_device::send_event_to_device;
use ruma::serde::Raw;
use ruma::{OwnedDeviceId, OwnedUserId, RoomId, TransactionId, UserId, room_id, user_id};
use serde_json::{Value, json};

use crate::post::Post;
use crate::shelves::Board;

pub type Done<T = ()> = Result<T, Box<dyn Error>>;

const TRIES: usize = 3;

fn room() -> &'static RoomId {
    room_id!("!harbour:x")
}

fn people() -> [&'static UserId; 2] {
    [user_id!("@ada:x"), user_id!("@ben:x")]
}

pub struct Device {
    pub who: OwnedUserId,
    device: OwnedDeviceId,
    pub shelf: Arc<Board>,
    pub shares: CollectStrategy,
}

impl Device {
    pub fn new(who: &str, device: &str) -> Self {
        Self {
            who: who.try_into().unwrap(),
            device: device.into(),
            shelf: Arc::default(),
            shares: policy::writing().sharing_strategy,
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

    async fn vouches(&self, post: &Post) {
        let mut last = String::new();
        for _ in 0..TRIES {
            match self.vouched(post).await {
                Ok(()) => return,
                Err(error) => last = error.to_string(),
            }
        }
        panic!("{} cannot vouch: {last}", self.who);
    }

    async fn vouched(&self, post: &Post) -> Done {
        let engine = self.engine().await?;
        let asked = engine
            .step(async |machine| {
                let asked = machine.bootstrap_cross_signing(false).await;
                asked.map_err(EngineError::of)
            })
            .await?;
        let (keys, signed) = (asked.upload_signing_keys_req, asked.upload_signatures_req);
        post.sign(&self.who, keys, &signed);
        Ok(())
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
                    sharing_strategy: self.shares.clone(),
                    ..policy::writing()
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
        post.say(&self.who, room(), json!(sealed.content));
        Ok(())
    }

    pub async fn hears(&self, post: &Post) {
        let mut last = String::new();
        for _ in 0..TRIES {
            match self.heard(post).await {
                Ok(()) => {
                    post.delivered(&self.who, self.device.as_str());
                    return;
                }
                Err(error) => last = error.to_string(),
            }
        }
        panic!("{} cannot hear: {last}", self.who);
    }

    async fn heard(&self, post: &Post) -> Done {
        let engine = self.engine().await?;
        let letters = post.letters_to(&self.who, self.device.as_str());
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
                let heard = machine
                    .receive_sync_changes(changes, &policy::reading())
                    .await;
                heard.map_err(EngineError::of)
            })
            .await?;
        self.asks(&engine, post).await
    }

    pub async fn reads(&self, post: &Post) -> String {
        self.reads_all(post).await.pop().unwrap()
    }

    pub async fn reads_all(&self, post: &Post) -> Vec<String> {
        let read = self.reads_with_trust(post).await;
        read.into_iter().map(|(text, _)| text).collect()
    }

    pub async fn cannot_read(&self, post: &Post) -> bool {
        let engine = self.engine().await.unwrap();
        let settings = policy::reading();
        for one in post.said() {
            let event = Raw::new(&one).unwrap().cast_unchecked();
            let opened = engine
                .step(async |machine| {
                    let opened = machine.decrypt_room_event(&event, room(), &settings);
                    opened.await.map_err(EngineError::of)
                })
                .await;
            if opened.is_ok() {
                return false;
            }
        }
        true
    }

    pub async fn reads_with_trust(&self, post: &Post) -> Vec<(String, policy::Trust)> {
        let engine = self.engine().await.unwrap();
        let said = post.said();
        let settings = policy::reading();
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
            let text = event["content"]["body"].as_str().unwrap().to_owned();
            texts.push((text, policy::trust(&opened.encryption_info)));
        }
        texts
    }
}

pub async fn sent<'a>(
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

pub async fn greet(post: &Post, ada: &Device, ben: &Device) {
    for device in [ada, ben] {
        device.greets(post).await;
        device.vouches(post).await;
    }
    for device in [ada, ben] {
        device.greets(post).await;
    }
}
