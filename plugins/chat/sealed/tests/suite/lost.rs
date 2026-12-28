use chat_sealed::EngineError;
use chat_sealed::policy::Trust;
use chat_sealed::recovery::{self, BackedUpKeys, Notes};
use matrix_sdk_crypto::types::RoomKeyBackupInfo;
use matrix_sdk_test::ruma_response_from_json;
use ruma::api::client::backup::add_backup_keys::v3::Response;
use serde_json::{from_value, json, to_value};

use crate::device::{Device, Done, greet, sent};
use crate::post::Post;
use crate::shelves::Fault;

struct Vault {
    typed: String,
    notes: Notes,
    backup: RoomKeyBackupInfo,
    keys: BackedUpKeys,
}

async fn saves(ada: &Device) -> Vault {
    let engine = ada.engine().await.unwrap();
    let made = engine.step(recovery::make).await.unwrap();
    let begun = engine.step(async |machine| made.begins(machine, "1").await);
    begun.await.unwrap();
    let mut keys = BackedUpKeys::new();
    loop {
        let asked = engine.step(async |machine| {
            let asked = machine.backup_machine().backup().await;
            asked.map_err(EngineError::of)
        });
        let Some((id, asked)) = asked.await.unwrap() else {
            break;
        };
        for (room, sessions) in asked.rooms {
            for (session, key) in sessions.sessions {
                let key = from_value(to_value(key).unwrap()).unwrap();
                keys.entry(room.clone()).or_default().insert(session, key);
            }
        }
        let told: Response = ruma_response_from_json(&json!({ "etag": "1", "count": 1 }));
        sent(&engine, &id, &told).await.unwrap();
    }
    Vault {
        typed: made.recovery_key.to_string(),
        notes: made.notes,
        backup: made.backup,
        keys,
    }
}

async fn comes_back(device: &Device, post: &Post, vault: &Vault) -> Done<usize> {
    let engine = device.engine().await?;
    let opened = engine
        .step(async |machine| recovery::open(machine, &vault.typed, &vault.notes).await)
        .await?;
    for signed in &opened.signed {
        post.sign_devices(&device.who, signed);
    }
    let about = ("1", &vault.backup);
    let taken = engine
        .step(async |machine| opened.takes_back(machine, about, vault.keys.clone()).await)
        .await?;
    Ok(taken)
}

async fn talked() -> (Post, Device, Vault) {
    let post = Post::default();
    let ada = Device::new("@ada:x", "A");
    let ben = Device::new("@ben:x", "B");
    greet(&post, &ada, &ben).await;
    ada.says(&post, "The rope is in the boat").await;
    ben.hears(&post).await;
    ben.says(&post, "I will get it").await;
    ada.hears(&post).await;
    let vault = saves(&ada).await;
    (post, ben, vault)
}

const BEFORE: [&str; 2] = ["The rope is in the boat", "I will get it"];

async fn goes_on(post: &Post, new: &Device, ben: &Device) {
    ben.says(post, "Got it").await;
    new.hears(post).await;
    new.says(post, "Good").await;
    ben.hears(post).await;
    let read = new.reads_with_trust(post).await;
    assert_eq!(read[2], ("Got it".to_owned(), Trust::Vouched));
    let read = ben.reads_with_trust(post).await;
    assert_eq!(read[3], ("Good".to_owned(), Trust::Vouched));
}

async fn tries(new: &Device, post: &Post, vault: &Vault) {
    let mut taken = comes_back(new, post, vault).await;
    if taken.is_err() {
        *new.shelf.fault.lock().unwrap() = None;
        taken = comes_back(new, post, vault).await;
    }
    assert!(taken.is_ok(), "{taken:?}");
}

async fn returns(fault: Option<(usize, Fault)>) -> usize {
    let (post, ben, vault) = talked().await;
    let new = Device::new("@ada:x", "NEW");
    *new.shelf.fault.lock().unwrap() = fault;
    new.greets(&post).await;
    tries(&new, &post, &vault).await;
    new.greets(&post).await;
    ben.greets(&post).await;

    let read = new.reads_with_trust(&post).await;
    let restored = BEFORE.map(|text| (text.to_owned(), Trust::Restored));
    assert_eq!(read, restored, "{fault:?}");

    goes_on(&post, &new, &ben).await;
    *new.shelf.changes.lock().unwrap()
}

#[tokio::test]
async fn after_a_lost_device_the_recovery_key_brings_everything_back() {
    returns(None).await;
}

#[tokio::test]
async fn coming_back_survives_a_break_at_every_single_change() {
    let changes = returns(None).await;
    for at in 1..=changes {
        for fault in [Fault::Refused, Fault::KeptButNotTold] {
            returns(Some((at, fault))).await;
        }
    }
}

#[tokio::test]
async fn without_the_recovery_key_a_new_device_reads_nothing_old() {
    let (post, ben, _vault) = talked().await;
    let new = Device::new("@ada:x", "NEW");
    new.greets(&post).await;
    assert!(new.cannot_read(&post).await);
    ben.greets(&post).await;
    ben.says(&post, "Who are you?").await;
    new.hears(&post).await;
    assert!(new.cannot_read(&post).await);
}

#[tokio::test]
async fn a_wrong_recovery_key_is_said_and_changes_nothing() {
    let (post, _ben, mut vault) = talked().await;
    let other = talked().await.2;
    let new = Device::new("@ada:x", "NEW");
    new.greets(&post).await;
    let kept = new.shelf.kept.lock().unwrap().clone();
    vault.typed = other.typed;
    let refused = comes_back(&new, &post, &vault).await.unwrap_err();
    assert_eq!(refused.to_string(), "this is not the recovery key");
    assert_eq!(*new.shelf.kept.lock().unwrap(), kept);
}

#[tokio::test]
async fn a_backup_the_server_exchanged_is_not_taken() {
    let (post, _ben, mut vault) = talked().await;
    vault.backup = talked().await.2.backup;
    let new = Device::new("@ada:x", "NEW");
    new.greets(&post).await;
    let refused = comes_back(&new, &post, &vault).await.unwrap_err();
    assert_eq!(refused.to_string(), "this is not the recovery key");
}

#[tokio::test]
async fn what_the_server_keeps_for_the_way_back_holds_no_readable_secret() {
    let (_post, _ben, vault) = talked().await;
    let kept = format!("{:?}{:?}", vault.notes, to_value(&vault.backup).unwrap());
    let typed: String = vault.typed.split_whitespace().collect();
    assert!(typed.len() > 40 && !kept.contains(&typed));
    assert!(!kept.contains(vault.typed.trim()));
    assert_eq!(vault.notes.len(), 6);
}
