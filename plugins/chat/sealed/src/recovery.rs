use std::collections::BTreeMap;

use matrix_sdk_crypto::olm::ExportedRoomKey;
use matrix_sdk_crypto::secret_storage::{AesHmacSha2EncryptedData, SecretStorageKey};
use matrix_sdk_crypto::store::types::{BackupDecryptionKey, CrossSigningKeyExport};
use matrix_sdk_crypto::types::RoomKeyBackupInfo;
use matrix_sdk_crypto::{OlmMachine, UserIdentity};
use ruma::OwnedRoomId;
use ruma::api::client::backup::KeyBackupData;
use ruma::api::client::keys::upload_signatures::v3::Request as Signed;
use ruma::events::GlobalAccountDataEvent;
use ruma::events::secret::request::SecretName;
use ruma::events::secret_storage::key::SecretStorageKeyEventContent;
use serde_json::{Value, json};
use zeroize::Zeroizing;

use crate::engine::EngineError;

pub type Notes = BTreeMap<String, Value>;
pub type BackedUpKeys = BTreeMap<OwnedRoomId, BTreeMap<String, KeyBackupData>>;

const DEFAULT: &str = "m.secret_storage.default_key";
const KEY: &str = "m.secret_storage.key.";

pub struct Made {
    pub recovery_key: Zeroizing<String>,
    pub notes: Notes,
    pub backup: RoomKeyBackupInfo,
    opens: BackupDecryptionKey,
}

pub struct Opened {
    pub signed: Vec<Signed>,
    pub(crate) opens: BackupDecryptionKey,
}

fn missing(what: &str) -> EngineError {
    EngineError::Library(format!("{what} is not there"))
}

pub async fn make(machine: &OlmMachine) -> Result<Made, EngineError> {
    let all = machine.export_cross_signing_keys().await;
    let all = all.map_err(EngineError::of)?;
    let all = all.ok_or_else(|| missing("the identity"))?;
    let key = SecretStorageKey::new();
    let opens = BackupDecryptionKey::new();
    let secrets = [
        (SecretName::CrossSigningMasterKey, all.master_key.clone()),
        (
            SecretName::CrossSigningSelfSigningKey,
            all.self_signing_key.clone(),
        ),
        (
            SecretName::CrossSigningUserSigningKey,
            all.user_signing_key.clone(),
        ),
        (SecretName::RecoveryKey, Some(opens.to_base64())),
    ];
    let mut notes = Notes::new();
    for (name, secret) in secrets {
        let secret = secret.ok_or_else(|| missing(name.as_str()))?;
        let sealed = key.encrypt(secret.into_bytes(), &name);
        let note = json!({ "encrypted": { key.key_id(): sealed } });
        notes.insert(name.to_string(), note);
    }
    let about = serde_json::to_value(key.event_content()).map_err(EngineError::of)?;
    notes.insert(key.event_type().to_string(), about);
    notes.insert(DEFAULT.to_owned(), json!({ "key": key.key_id() }));
    let mut backup = opens.to_backup_info();
    let signed = machine.backup_machine().sign_backup(&mut backup).await;
    signed.map_err(EngineError::of)?;
    Ok(Made {
        recovery_key: Zeroizing::new(key.to_base58()),
        notes,
        backup,
        opens,
    })
}

async fn begins(
    machine: &OlmMachine,
    opens: &BackupDecryptionKey,
    version: &str,
) -> Result<(), EngineError> {
    let backup = machine.backup_machine();
    let kept = backup.save_decryption_key(Some(opens.clone()), Some(version.to_owned()));
    kept.await.map_err(EngineError::of)?;
    let key = opens.megolm_v1_public_key();
    key.set_version(version.to_owned());
    backup.enable_backup_v1(key).await.map_err(EngineError::of)
}

impl Made {
    pub async fn begins(&self, machine: &OlmMachine, version: &str) -> Result<(), EngineError> {
        begins(machine, &self.opens, version).await
    }
}

struct Chest {
    id: String,
    key: SecretStorageKey,
}

impl Chest {
    fn unlocked(typed: &str, notes: &Notes) -> Result<Self, EngineError> {
        let id = notes.get(DEFAULT).and_then(|note| note["key"].as_str());
        let id = id.ok_or_else(|| missing(DEFAULT))?.to_owned();
        let name = format!("{KEY}{id}");
        let about = notes.get(&name).ok_or_else(|| missing(&name))?;
        let event = json!({ "type": name, "content": about });
        let event: GlobalAccountDataEvent<SecretStorageKeyEventContent> =
            serde_json::from_value(event).map_err(EngineError::of)?;
        let key = SecretStorageKey::from_account_data(typed, event.content);
        let key = key.map_err(|_| EngineError::WrongKey)?;
        Ok(Self { id, key })
    }

    fn secret(&self, notes: &Notes, name: &SecretName) -> Result<String, EngineError> {
        let note = notes.get(name.as_str());
        let sealed = note.and_then(|note| note["encrypted"].get(&self.id));
        let sealed = sealed.ok_or_else(|| missing(name.as_str()))?;
        let sealed: AesHmacSha2EncryptedData =
            serde_json::from_value(sealed.clone()).map_err(EngineError::of)?;
        let secret = self.key.decrypt(&sealed, name).map_err(EngineError::of)?;
        String::from_utf8(secret).map_err(EngineError::of)
    }
}

pub async fn open(machine: &OlmMachine, typed: &str, notes: &Notes) -> Result<Opened, EngineError> {
    let chest = Chest::unlocked(typed, notes)?;
    let secret = |name| chest.secret(notes, &name);
    let all = CrossSigningKeyExport {
        master_key: Some(secret(SecretName::CrossSigningMasterKey)?),
        self_signing_key: Some(secret(SecretName::CrossSigningSelfSigningKey)?),
        user_signing_key: Some(secret(SecretName::CrossSigningUserSigningKey)?),
    };
    let opens = Zeroizing::new(secret(SecretName::RecoveryKey)?);
    let opens = BackupDecryptionKey::from_base64(&opens).map_err(EngineError::of)?;
    let taken = machine.import_cross_signing_keys(all).await;
    taken.map_err(EngineError::of)?;
    Ok(Opened {
        signed: vouched(machine).await?,
        opens,
    })
}

async fn vouched(machine: &OlmMachine) -> Result<Vec<Signed>, EngineError> {
    let me = machine.get_identity(machine.user_id(), None).await;
    let Some(UserIdentity::Own(me)) = me.map_err(EngineError::of)? else {
        return Err(missing("the identity"));
    };
    let device = machine.get_device(machine.user_id(), machine.device_id(), None);
    let device = device.await.map_err(EngineError::of)?;
    let device = device.ok_or_else(|| missing("this device"))?;
    Ok(vec![
        me.verify().await.map_err(EngineError::of)?,
        device.verify().await.map_err(EngineError::of)?,
    ])
}

impl Opened {
    pub async fn takes_back(
        &self,
        machine: &OlmMachine,
        (version, about): (&str, &RoomKeyBackupInfo),
        kept: BackedUpKeys,
    ) -> Result<usize, EngineError> {
        if !self.opens.backup_key_matches(about) {
            return Err(EngineError::WrongKey);
        }
        let mut keys = Vec::new();
        for (room, sessions) in kept {
            for (session, key) in sessions {
                if let Ok(key) = self.opens.decrypt_session_data(key.session_data) {
                    let key = ExportedRoomKey::from_backed_up_room_key(room.clone(), session, key);
                    keys.push(key);
                }
            }
        }
        begins(machine, &self.opens, version).await?;
        let taken = machine
            .store()
            .import_room_keys(keys, Some(version), |_, _| {});
        Ok(taken.await.map_err(EngineError::of)?.imported_count)
    }
}
