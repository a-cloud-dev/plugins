use crate::common::*;
use crate::keys::login;
use acloud_core::Error;
use acloud_core::chat::{BackupKey, KeySignature, Membership};
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn device_list_changes_cover_keys_devices_and_cross_signing(db: PgPool) {
    let s = setup(db).await;
    let ann = user(&s, "ann").await;
    let bob = user(&s, "bob").await;
    let carol = user(&s, "carol").await;
    let chat = &s.cloud.chat;
    let room = create_room(&s, "r", ("ann", ann)).await;
    change_member(&s, &room, "bob", ("bob", bob), Membership::Join).await;
    let start = chat.max_device_list_pos().await.unwrap();

    let (bob_device, _) = login(&s, bob, "Phone").await;
    let (carol_device, _) = login(&s, carol, "Phone").await;
    chat.upload_device_keys(bob, &bob_device, &json!({"keys": {"a": 1}}))
        .await
        .unwrap();
    let after_upload = chat.max_device_list_pos().await.unwrap();
    chat.upload_device_keys(bob, &bob_device, &json!({"keys": {"a": 1}}))
        .await
        .unwrap();
    assert_eq!(chat.max_device_list_pos().await.unwrap(), after_upload);
    chat.upload_device_keys(carol, &carol_device, &json!({"keys": {"c": 1}}))
        .await
        .unwrap();

    assert_eq!(
        chat.device_list_changes(start, None).await.unwrap(),
        vec![bob, carol]
    );
    assert_eq!(
        chat.device_list_changes_for(ann, start, None)
            .await
            .unwrap(),
        vec![bob]
    );
    assert_eq!(
        chat.device_list_changes_for(carol, start, None)
            .await
            .unwrap(),
        vec![carol]
    );
    assert!(
        chat.device_list_changes(after_upload + 100, None)
            .await
            .unwrap()
            .is_empty()
    );

    let mark = chat.max_device_list_pos().await.unwrap();
    chat.upload_cross_signing_keys(bob, &[("master".to_owned(), json!({"keys": {"m": 1}}))])
        .await
        .unwrap();
    assert_eq!(
        chat.device_list_changes_for(ann, mark, None).await.unwrap(),
        vec![bob]
    );
    let mark = chat.max_device_list_pos().await.unwrap();
    chat.delete_device(bob, &bob_device).await.unwrap();
    assert_eq!(
        chat.device_list_changes_for(ann, mark, None).await.unwrap(),
        vec![bob]
    );
    assert!(chat.device_keys(bob, None).await.unwrap().is_empty());
}

#[sqlx::test]
async fn device_keys_and_cross_signing_round_trip(db: PgPool) {
    let s = setup(db).await;
    let ann = user(&s, "ann").await;
    let bob = user(&s, "bob").await;
    let (device, _) = login(&s, ann, "Phone").await;
    let chat = &s.cloud.chat;
    chat.upload_device_keys(
        ann,
        &device,
        &json!({"user_id": "@ann:x", "device_id": device}),
    )
    .await
    .unwrap();
    let found = chat
        .device_keys(ann, Some(std::slice::from_ref(&device)))
        .await
        .unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].display_name, "Phone");
    assert!(
        chat.device_keys(ann, Some(&["NOPE".to_owned()]))
            .await
            .unwrap()
            .is_empty()
    );

    chat.upload_cross_signing_keys(
        ann,
        &[
            ("master".to_owned(), json!({"m": 1})),
            ("self_signing".to_owned(), json!({"s": 1})),
        ],
    )
    .await
    .unwrap();
    assert_eq!(chat.cross_signing_keys(ann).await.unwrap().len(), 2);
    assert!(
        chat.upload_cross_signing_keys(ann, &[("other".to_owned(), json!({}))])
            .await
            .is_err()
    );

    let signature = KeySignature {
        target_user_id: ann,
        target_key_id: device.clone(),
        signer_user_id: ann,
        signer_key_id: "ed25519:SELF".to_owned(),
        signature: "sig".to_owned(),
    };
    chat.upload_signatures(ann, std::slice::from_ref(&signature))
        .await
        .unwrap();
    assert_eq!(
        chat.signatures_for(ann).await.unwrap(),
        vec![signature.clone()]
    );
    assert!(matches!(
        chat.upload_signatures(bob, &[signature]).await,
        Err(Error::Forbidden)
    ));
}

#[sqlx::test]
async fn key_backup_keeps_the_better_copy_of_a_session(db: PgPool) {
    let s = setup(db).await;
    let ann = user(&s, "ann").await;
    let bob = user(&s, "bob").await;
    let chat = &s.cloud.chat;
    let version = chat
        .create_backup_version(
            ann,
            "m.megolm_backup.v1.curve25519-aes-sha2",
            &json!({"public_key": "k"}),
        )
        .await
        .unwrap();
    let second = chat
        .create_backup_version(
            ann,
            "m.megolm_backup.v1.curve25519-aes-sha2",
            &json!({"public_key": "k2"}),
        )
        .await
        .unwrap();
    assert!(second > version);
    assert_eq!(
        chat.backup_version(ann, None).await.unwrap().version,
        second
    );
    assert_eq!(
        chat.backup_version(ann, Some(version))
            .await
            .unwrap()
            .auth_data["public_key"],
        "k"
    );
    assert!(matches!(
        chat.backup_version(bob, Some(version)).await,
        Err(Error::NotFound)
    ));

    let key = |index: i64, forwarded: i64, verified: bool, data: &str| BackupKey {
        room_id: "!r:x".to_owned(),
        session_id: "S1".to_owned(),
        first_message_index: index,
        forwarded_count: forwarded,
        is_verified: verified,
        session_data: json!({ "d": data }),
    };
    let put =
        |item: BackupKey| async { chat.put_backup_keys(ann, version, &[item]).await.unwrap() };
    put(key(5, 2, false, "base")).await;
    let current = || async {
        chat.backup_keys(ann, version, Some("!r:x"), Some("S1"))
            .await
            .unwrap()
            .remove(0)
            .session_data["d"]
            .clone()
    };
    put(key(7, 0, false, "worse index")).await;
    assert_eq!(current().await, "base");
    put(key(5, 3, false, "worse forwarded")).await;
    assert_eq!(current().await, "base");
    put(key(5, 1, false, "better forwarded")).await;
    assert_eq!(current().await, "better forwarded");
    put(key(1, 9, false, "better index")).await;
    assert_eq!(current().await, "better index");
    put(key(9, 9, true, "verified")).await;
    assert_eq!(current().await, "verified");
    let status = put(key(0, 0, false, "unverified loses")).await;
    assert_eq!(current().await, "verified");
    assert_eq!(status.count, 1);

    assert!(matches!(
        chat.put_backup_keys(bob, version, &[key(0, 0, true, "x")])
            .await,
        Err(Error::NotFound)
    ));
    let before = chat.backup_version(ann, Some(version)).await.unwrap();
    assert_eq!(before.count, 1);
    assert!(before.etag > 0);
    let cleared = chat
        .delete_backup_keys(ann, version, None, None)
        .await
        .unwrap();
    assert_eq!(cleared.count, 0);
    chat.delete_backup_version(ann, version).await.unwrap();
    assert!(matches!(
        chat.delete_backup_version(ann, version).await,
        Err(Error::NotFound)
    ));
}
