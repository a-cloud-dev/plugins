use std::collections::BTreeMap;
use std::sync::Arc;

use matrix_sdk_crypto::store::types::BackupDecryptionKey;
use matrix_sdk_crypto::types::RoomKeyBackupInfo;
use matrix_sdk_crypto::{EncryptionSyncChanges, MegolmError, OlmMachine};
use ruma::api::client::sync::sync_events::DeviceLists;
use ruma::serde::Raw;
use ruma::{OneTimeKeyAlgorithm, OwnedUserId, RoomId, UInt, UserId};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::Mutex;

use crate::engine::{Engine, EngineError};
use crate::letters::{self, Kind, Letter};
use crate::pairing::Watched;
use crate::policy;
use crate::recovery::{self, BackedUpKeys, Made, Notes, Opened};
use crate::shelf::Shelf;
use crate::standing;
use crate::turn;

#[derive(Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[derive(Default)]
struct News {
    to_device: Vec<Raw<ruma::events::AnyToDeviceEvent>>,
    device_lists: DeviceLists,
    counts: BTreeMap<OneTimeKeyAlgorithm, UInt>,
    unused: Option<Vec<OneTimeKeyAlgorithm>>,
}

#[derive(Deserialize)]
struct Rooms {
    rooms: BTreeMap<ruma::OwnedRoomId, ruma::api::client::backup::RoomKeyBackup>,
}

pub struct Desk {
    engine: Engine,
    made: Mutex<Option<Made>>,
    opened: Mutex<Option<Opened>>,
    pub(crate) watched: Watched,
}

fn room(id: &str) -> Result<&RoomId, EngineError> {
    <&RoomId>::try_from(id).map_err(EngineError::of)
}

pub(crate) fn people(ids: &[String]) -> Result<Vec<OwnedUserId>, EngineError> {
    let ids = ids.iter().map(|id| UserId::parse(id.as_str()));
    ids.collect::<Result<_, _>>().map_err(EngineError::of)
}

fn read<T: serde::de::DeserializeOwned>(value: Value) -> Result<T, EngineError> {
    serde_json::from_value(value).map_err(EngineError::of)
}

async fn next_for(
    machine: &OlmMachine,
    room: &RoomId,
    people: &[OwnedUserId],
) -> Result<Vec<Letter>, EngineError> {
    standing::all_ready(machine, people).await?;
    let all = || people.iter().map(AsRef::as_ref);
    let missing = machine.get_missing_sessions(all()).await;
    if let Some((id, asked)) = missing.map_err(EngineError::of)? {
        return Ok(vec![Letter::claim(id.as_str(), &asked)]);
    }
    let shares = machine.share_room_key(room, all(), policy::writing()).await;
    let shares = shares.map_err(EngineError::of)?;
    Ok(shares.iter().map(|one| Letter::device(one)).collect())
}

impl Desk {
    pub async fn open(
        shelf: Arc<dyn Shelf>,
        person: &str,
        device: &str,
    ) -> Result<Self, EngineError> {
        let person = UserId::parse(person).map_err(EngineError::of)?;
        Ok(Self {
            engine: Engine::open(shelf, &person, device.into()).await?,
            made: Mutex::new(None),
            opened: Mutex::new(None),
            watched: Watched::default(),
        })
    }

    pub(crate) fn engine(&self) -> &Engine {
        &self.engine
    }

    pub(crate) async fn opened_with(&self, opens: BackupDecryptionKey) {
        let signed = Vec::new();
        *self.opened.lock().await = Some(Opened { signed, opens });
    }

    pub async fn letters(&self) -> Result<Vec<Letter>, EngineError> {
        let asked = self
            .engine
            .step(async |machine| machine.outgoing_requests().await.map_err(EngineError::of))
            .await?;
        Ok(asked.iter().filter_map(Letter::of).collect())
    }

    pub async fn told(&self, id: &str, kind: Kind, answer: &Value) -> Result<(), EngineError> {
        self.engine
            .step(async |machine| letters::told(machine, (id, kind), answer).await)
            .await
    }

    pub async fn knows(&self, ids: &[String]) -> Result<(), EngineError> {
        let ids = people(ids)?;
        self.engine
            .step(async |machine| {
                let known = machine.update_tracked_users(ids.iter().map(AsRef::as_ref));
                known.await.map_err(EngineError::of)
            })
            .await
    }

    pub async fn prepares(&self, id: &str, ids: &[String]) -> Result<Vec<Letter>, EngineError> {
        let (id, ids) = (room(id)?, people(ids)?);
        self.engine
            .step(async |machine| next_for(machine, id, &ids).await)
            .await
    }

    pub async fn seals(
        &self,
        (id, ids): (&str, &[String]),
        kind: &str,
        content: &Value,
    ) -> Result<Value, EngineError> {
        let (id, ids) = (room(id)?, people(ids)?);
        let content = Raw::new(content).map_err(EngineError::of)?.cast_unchecked();
        let sealed = self
            .engine
            .step(async |machine| {
                if !next_for(machine, id, &ids).await?.is_empty() {
                    return Err(EngineError::NotReady);
                }
                let sealed = machine.encrypt_room_event_raw(id, kind, &content);
                sealed.await.map_err(EngineError::of)
            })
            .await?;
        serde_json::to_value(sealed.content).map_err(EngineError::of)
    }

    pub async fn opens(&self, id: &str, sent: &Value) -> Result<Value, EngineError> {
        let id = room(id)?;
        let event = Raw::new(sent).map_err(EngineError::of)?.cast_unchecked();
        let opened = self
            .engine
            .step(async |machine| {
                let settings = policy::reading();
                let opened = machine.decrypt_room_event(&event, id, &settings);
                opened.await.map_err(|error| match error {
                    MegolmError::MissingRoomKey(_) => EngineError::NoKey,
                    other => EngineError::of(other),
                })
            })
            .await?;
        let plain = opened.event.deserialize_as_unchecked::<Value>();
        let plain = plain.map_err(EngineError::of)?;
        let trust = policy::trust(&opened.encryption_info);
        let turn = turn::of(&opened.encryption_info, sent);
        let turn = turn.ok_or_else(|| EngineError::Library("no message index".to_owned()))?;
        let [kind, content] = [&plain["type"], &plain["content"]];
        Ok(json!({ "type": kind, "content": content, "trust": trust, "turn": turn }))
    }

    pub async fn hears(&self, news: Value) -> Result<Value, EngineError> {
        let news: News = read(news)?;
        let changes = EncryptionSyncChanges {
            to_device_events: news.to_device,
            changed_devices: &news.device_lists,
            one_time_keys_counts: &news.counts,
            unused_fallback_keys: news.unused.as_deref(),
            next_batch_token: None,
        };
        let (_, keys) = self
            .engine
            .step(async |machine| {
                let settings = policy::reading();
                let heard = machine.receive_sync_changes(changes, &settings);
                heard.await.map_err(EngineError::of)
            })
            .await?;
        self.watched.look(self.engine.machine());
        let keys = keys.iter();
        let keys = keys.map(|key| json!({ "room": key.room_id, "session": key.session_id }));
        Ok(keys.collect())
    }

    pub async fn is_signed(&self) -> bool {
        let status = self.engine.machine().cross_signing_status().await;
        status.has_master && status.has_self_signing && status.has_user_signing
    }

    pub async fn signs(&self) -> Result<Vec<Letter>, EngineError> {
        let asked = self
            .engine
            .step(async |machine| {
                let asked = machine.bootstrap_cross_signing(false).await;
                asked.map_err(EngineError::of)
            })
            .await?;
        let first = asked.upload_keys_req.as_ref().and_then(Letter::of);
        Ok(first
            .into_iter()
            .chain([
                Letter::identity(&asked.upload_signing_keys_req),
                Letter::signatures("", &asked.upload_signatures_req),
            ])
            .collect())
    }

    pub async fn makes_recovery(&self) -> Result<Value, EngineError> {
        let made = self.engine.step(recovery::make).await?;
        let told = json!({
            "key": *made.recovery_key, "notes": made.notes, "backup": made.backup,
        });
        *self.made.lock().await = Some(made);
        Ok(told)
    }

    pub async fn begins_backup(&self, version: &str) -> Result<(), EngineError> {
        let made = self.made.lock().await.take();
        let made = made.ok_or_else(|| EngineError::of("no recovery key was made"))?;
        self.engine
            .step(async |machine| made.begins(machine, version).await)
            .await
    }

    pub async fn backs_up(&self) -> Result<Option<Letter>, EngineError> {
        let asked = self
            .engine
            .step(async |machine| {
                let asked = machine.backup_machine().backup().await;
                asked.map_err(EngineError::of)
            })
            .await?;
        Ok(asked.map(|(id, keys)| Letter::backup(id.as_str(), &keys)))
    }

    pub async fn comes_back(&self, typed: &str, notes: Value) -> Result<Vec<Letter>, EngineError> {
        let notes: Notes = read(notes)?;
        let opened = self
            .engine
            .step(async |machine| recovery::open(machine, typed, &notes).await)
            .await?;
        let signed = opened.signed.iter();
        let signed = signed.map(|one| Letter::signatures("", one)).collect();
        *self.opened.lock().await = Some(opened);
        Ok(signed)
    }

    pub async fn takes_back(
        &self,
        version: &str,
        about: Value,
        kept: Value,
    ) -> Result<usize, EngineError> {
        let about: RoomKeyBackupInfo = read(about)?;
        let kept: Rooms = read(kept)?;
        let opened = self.opened.lock().await.take();
        let opened = opened.ok_or(EngineError::WrongKey)?;
        let mut keys = BackedUpKeys::new();
        for (room, sessions) in kept.rooms {
            for (session, key) in sessions.sessions {
                let key = key.deserialize().map_err(EngineError::of)?;
                keys.entry(room.clone()).or_default().insert(session, key);
            }
        }
        self.engine
            .step(async |machine| opened.takes_back(machine, (version, &about), keys).await)
            .await
    }
}
