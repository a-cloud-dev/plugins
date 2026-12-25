use matrix_sdk_crypto::olm::{InboundGroupSession, PrivateCrossSigningIdentity};
use matrix_sdk_crypto::store::types::Changes;
use matrix_sdk_crypto::store::{CryptoStore, MemoryStore};

use crate::record::{Record, name};
use crate::shelf::Change;
use crate::store::{BackedUp, StoreError, sure};

pub async fn identity(
    change: &mut Change,
    identity: &PrivateCrossSigningIdentity,
) -> Result<(), StoreError> {
    let pickle = identity.pickle().await;
    change.keep(name("identity", &[]), &Record::Identity(pickle))
}

pub async fn inbound(
    change: &mut Change,
    session: &InboundGroupSession,
    backed_up_to: Option<String>,
) -> Result<(), StoreError> {
    let name = name(
        "inbound",
        &[session.room_id().as_str(), session.session_id()],
    );
    let pickle = Box::new(session.pickle().await);
    change.keep(
        name,
        &Record::Inbound {
            backed_up_to,
            pickle,
        },
    )
}

pub async fn all(
    changes: &Changes,
    memory: &MemoryStore,
    backed_up: &BackedUp,
) -> Result<Change, StoreError> {
    let mut change = Change::default();
    sessions(&mut change, changes, backed_up).await?;
    single(&mut change, changes).await?;
    people(&mut change, changes)?;
    requests(&mut change, changes, memory).await?;
    rooms(&mut change, changes)?;
    Ok(change)
}

async fn sessions(
    change: &mut Change,
    changes: &Changes,
    backed_up: &BackedUp,
) -> Result<(), StoreError> {
    for session in &changes.sessions {
        let sender = session.sender_key().to_base64();
        let name = name("session", &[&sender, session.session_id()]);
        change.keep(name, &Record::Session(Box::new(session.pickle().await)))?;
    }
    for session in &changes.inbound_group_sessions {
        inbound(change, session, backed_up.of(session)).await?;
    }
    for session in &changes.outbound_group_sessions {
        let name = name("outbound", &[session.room_id().as_str()]);
        change.keep(name, &Record::Outbound(Box::new(session.pickle().await)))?;
    }
    for heard in &changes.message_hashes {
        let name = name("heard", &[&heard.sender_key, &heard.hash]);
        let record = Record::Heard {
            sender_key: heard.sender_key.clone(),
            hash: heard.hash.clone(),
        };
        change.keep(name, &record)?;
    }
    Ok(())
}

async fn single(change: &mut Change, changes: &Changes) -> Result<(), StoreError> {
    if let Some(found) = &changes.private_identity {
        identity(change, found).await?;
    }
    if let Some(version) = &changes.backup_version {
        let record = Record::BackupVersion(version.clone());
        change.keep(name("backup-version", &[]), &record)?;
    }
    if let Some(key) = &changes.backup_decryption_key {
        change.keep(name("backup-key", &[]), &Record::BackupKey(key.clone()))?;
    }
    if let Some(key) = &changes.dehydrated_device_pickle_key {
        change.keep(name("dehydration", &[]), &Record::Dehydration(key.clone()))?;
    }
    if let Some(token) = &changes.next_batch_token {
        change.keep(name("token", &[]), &Record::Token(token.clone()))?;
    }
    Ok(())
}

fn people(change: &mut Change, changes: &Changes) -> Result<(), StoreError> {
    for person in changes
        .identities
        .new
        .iter()
        .chain(&changes.identities.changed)
    {
        let name = name("person", &[person.user_id().as_str()]);
        change.keep(name, &Record::Person(person.clone()))?;
    }
    for device in changes.devices.new.iter().chain(&changes.devices.changed) {
        let name = name(
            "device",
            &[device.user_id().as_str(), device.device_id().as_str()],
        );
        change.keep(name, &Record::Device(device.clone()))?;
    }
    for device in &changes.devices.deleted {
        let name = name(
            "device",
            &[device.user_id().as_str(), device.device_id().as_str()],
        );
        change.put.remove(&name);
        change.drop.push(name);
    }
    Ok(())
}

async fn requests(
    change: &mut Change,
    changes: &Changes,
    memory: &MemoryStore,
) -> Result<(), StoreError> {
    for (number, request) in changes.key_requests.iter().enumerate() {
        for older in &changes.key_requests[..number] {
            if older.info == request.info {
                change
                    .put
                    .remove(&name("request", &[older.request_id.as_str()]));
            }
        }
        if let Some(old) = sure(memory.get_secret_request_by_info(&request.info).await)
            && old.request_id != request.request_id
        {
            change
                .drop
                .push(name("request", &[old.request_id.as_str()]));
        }
        let name = name("request", &[request.request_id.as_str()]);
        change.keep(name, &Record::Request(Box::new(request.clone())))?;
    }
    let mut names: Vec<_> = changes.secrets.iter().map(|one| &one.secret_name).collect();
    names.dedup();
    for secret in names {
        let before = sure(memory.get_secrets_from_inbox(secret).await);
        let fresh = changes
            .secrets
            .iter()
            .filter(|one| one.secret_name == *secret);
        let record = Record::Secrets {
            name: secret.to_string(),
            secrets: before
                .iter()
                .chain(fresh.map(|one| &one.secret))
                .map(|one| String::clone(one))
                .collect(),
        };
        change.keep(name("secret", &[secret.as_str()]), &record)?;
    }
    Ok(())
}

fn rooms(change: &mut Change, changes: &Changes) -> Result<(), StoreError> {
    for (room, entries) in &changes.withheld_session_info {
        for (session, entry) in entries {
            let record = Record::Withheld {
                room: room.clone(),
                session: session.clone(),
                entry: entry.clone(),
            };
            change.keep(name("withheld", &[room.as_str(), session]), &record)?;
        }
    }
    for (room, settings) in &changes.room_settings {
        let record = Record::Settings {
            room: room.clone(),
            settings: settings.clone(),
        };
        change.keep(name("settings", &[room.as_str()]), &record)?;
    }
    for bundle in &changes.received_room_key_bundles {
        let parts = [
            bundle.bundle_data.room_id.as_str(),
            bundle.sender_user.as_str(),
        ];
        change.keep(name("bundle", &parts), &Record::Bundle(bundle.clone()))?;
    }
    for room in &changes.room_key_backups_fully_downloaded {
        let name = name("fetched", &[room.as_str()]);
        change.keep(name, &Record::Fetched(room.clone()))?;
    }
    for (room, details) in &changes.rooms_pending_key_bundle {
        let name = name("pending", &[room.as_str()]);
        match details {
            None => change.drop.push(name),
            Some(details) => {
                let record = Record::Pending {
                    room: room.clone(),
                    details: details.clone(),
                };
                change.keep(name, &record)?;
            }
        }
    }
    Ok(())
}
