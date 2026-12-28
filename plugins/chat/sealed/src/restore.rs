use std::collections::BTreeMap;

use matrix_sdk_crypto::Session;
use matrix_sdk_crypto::olm::{
    Account, InboundGroupSession, OlmMessageHash, OutboundGroupSession,
    PickledOutboundGroupSession, PickledSession, PrivateCrossSigningIdentity, StaticAccountData,
};
use matrix_sdk_crypto::store::types::{Changes, PendingChanges, SecretsInboxItem, TrackedUser};
use matrix_sdk_crypto::store::{CryptoStore, CryptoStoreError, MemoryStore};
use ruma::events::secret::request::SecretName;

use crate::record::{AREA, FORMAT, Record, age_name, name};
use crate::shelf::Shelf;
use crate::store::{BackedUp, StoreError, sure};

pub struct Restored {
    pub memory: MemoryStore,
    pub backed_up: BackedUp,
    pub age: u64,
}

#[derive(Default)]
struct Found {
    age: u64,
    account: Option<Account>,
    changes: Changes,
    sessions: Vec<PickledSession>,
    outbound: Vec<PickledOutboundGroupSession>,
    inbound: BTreeMap<Option<String>, Vec<InboundGroupSession>>,
    tracked: Vec<TrackedUser>,
    custom: Vec<(String, Vec<u8>)>,
}

pub async fn read(shelf: &dyn Shelf) -> Result<Restored, StoreError> {
    let mut names = shelf.names().await?;
    names.retain(|name| name.starts_with(AREA));
    let mut found = Found::default();
    for bytes in shelf.read(&names).await? {
        let bytes = bytes.ok_or(StoreError::Torn)?;
        found.take(serde_json::from_slice(&bytes)?)?;
    }
    let born = name("device", &[""]);
    if found.account.is_none()
        && !names
            .iter()
            .all(|name| name.starts_with(&born) || *name == age_name())
    {
        return Err(StoreError::Torn);
    }
    let age = found.age;
    let (memory, backed_up) = found.placed().await?;
    Ok(Restored {
        memory,
        backed_up,
        age,
    })
}

impl Found {
    fn take(&mut self, record: Record) -> Result<(), StoreError> {
        match record {
            Record::Format(FORMAT) => {}
            Record::Age(age) => self.age = age,
            Record::Format(other) => return Err(StoreError::Format(other)),
            Record::Account(pickle) => {
                self.account = Some(Account::from_pickle(*pickle).map_err(CryptoStoreError::from)?);
            }
            Record::Identity(pickle) => {
                let identity = PrivateCrossSigningIdentity::from_pickle(pickle);
                let identity = identity.map_err(|_| CryptoStoreError::UnpicklingError)?;
                self.changes.private_identity = Some(identity);
            }
            Record::BackupVersion(version) => self.changes.backup_version = Some(version),
            Record::BackupKey(key) => self.changes.backup_decryption_key = Some(key),
            Record::Dehydration(key) => self.changes.dehydrated_device_pickle_key = Some(key),
            Record::Token(token) => self.changes.next_batch_token = Some(token),
            Record::Session(pickle) => self.sessions.push(*pickle),
            Record::Heard { sender_key, hash } => {
                let heard = OlmMessageHash { sender_key, hash };
                self.changes.message_hashes.push(heard);
            }
            Record::Inbound {
                backed_up_to,
                pickle,
            } => {
                let session = InboundGroupSession::from_pickle(*pickle);
                let session = session.map_err(CryptoStoreError::from)?;
                self.inbound.entry(backed_up_to).or_default().push(session);
            }
            Record::Outbound(pickle) => self.outbound.push(*pickle),
            Record::Tracked(person) => self.tracked.push(person),
            Record::Custom { key, value } => self.custom.push((key, value)),
            other => self.take_known(other),
        }
        Ok(())
    }

    fn take_known(&mut self, record: Record) {
        let changes = &mut self.changes;
        match record {
            Record::Request(request) => changes.key_requests.push(*request),
            Record::Person(person) => changes.identities.new.push(person),
            Record::Device(device) => changes.devices.new.push(device),
            Record::Withheld {
                room,
                session,
                entry,
            } => {
                let entries = changes.withheld_session_info.entry(room).or_default();
                entries.insert(session, entry);
            }
            Record::Settings { room, settings } => {
                changes.room_settings.insert(room, settings);
            }
            Record::Secrets { name, secrets } => {
                let items = secrets.into_iter().map(|secret| SecretsInboxItem {
                    secret_name: SecretName::from(name.as_str()),
                    secret: secret.into(),
                });
                changes.secrets.extend(items);
            }
            Record::Bundle(bundle) => changes.received_room_key_bundles.push(bundle),
            Record::Fetched(room) => {
                changes.room_key_backups_fully_downloaded.insert(room);
            }
            Record::Pending { room, details } => {
                changes.rooms_pending_key_bundle.insert(room, Some(details));
            }
            _ => {}
        }
    }

    async fn placed(self) -> Result<(MemoryStore, BackedUp), StoreError> {
        let memory = MemoryStore::new();
        let mut backed_up = BackedUp::default();
        let Some(account) = self.account else {
            return Ok((memory, backed_up));
        };
        let account_of = account.static_data().clone();
        let account = PendingChanges {
            account: Some(account),
        };
        sure(memory.save_pending_changes(account).await);
        sure(memory.load_account().await);
        sure(memory.save_changes(self.changes).await);
        channels(&memory, account_of, self.sessions, self.outbound).await?;
        for (version, sessions) in self.inbound {
            for session in &sessions {
                backed_up.set(session.room_id(), session.session_id(), version.clone());
            }
            let kept = memory.save_inbound_group_sessions(sessions, version.as_deref());
            sure(kept.await);
        }
        for person in self.tracked {
            sure(
                memory
                    .save_tracked_users(&[(&person.user_id, person.dirty)])
                    .await,
            );
        }
        for (key, value) in self.custom {
            sure(memory.set_custom_value(&key, value).await);
        }
        Ok((memory, backed_up))
    }
}

async fn channels(
    memory: &MemoryStore,
    account: StaticAccountData,
    sessions: Vec<PickledSession>,
    outbound: Vec<PickledOutboundGroupSession>,
) -> Result<(), StoreError> {
    let mut changes = Changes {
        private_identity: sure(memory.load_identity().await),
        ..Changes::default()
    };
    for pickle in outbound {
        let (device, keys) = (account.device_id.clone(), account.identity_keys.clone());
        let session = OutboundGroupSession::from_pickle(device, keys, pickle);
        let session = session.map_err(CryptoStoreError::from)?;
        changes.outbound_group_sessions.push(session);
    }
    if !sessions.is_empty() {
        let own = sure(memory.get_own_device().await).as_device_keys().clone();
        for pickle in sessions {
            let session = Session::from_pickle(own.clone(), pickle);
            let session = session.map_err(|_| CryptoStoreError::UnpicklingError)?;
            changes.sessions.push(session);
        }
    }
    sure(memory.save_changes(changes).await);
    Ok(())
}
