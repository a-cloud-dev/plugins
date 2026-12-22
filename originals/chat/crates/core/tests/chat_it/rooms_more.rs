use std::collections::HashSet;
use std::time::Duration;

use crate::common::*;
use acloud_core::Error;
use acloud_core::chat::{Membership, Notice, Txn, Wake};
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn racing_retries_of_one_transaction_store_one_event(db: PgPool) {
    let s = std::sync::Arc::new(setup(db).await);
    let ann = user(&s, "ann").await;
    let room_id = create_room(&s, "r", ("ann", ann)).await;
    let mut tasks = Vec::new();
    for _ in 0..6 {
        let (s, room_id) = (s.clone(), room_id.clone());
        tasks.push(tokio::spawn(async move {
            append(&s, &room_id, |head| {
                let mut new = event(
                    head,
                    "m.room.message",
                    None,
                    &mxid("ann"),
                    json!({"body": "once"}),
                );
                new.txn = Some(Txn {
                    user_id: ann,
                    device_id: "D".to_owned(),
                    txn_id: "same".to_owned(),
                });
                new
            })
            .await
        }));
    }
    let mut ids = HashSet::new();
    for task in tasks {
        ids.insert(task.await.unwrap().event_id);
    }
    assert_eq!(ids.len(), 1);
}

#[sqlx::test]
async fn events_over_64_kib_are_refused(db: PgPool) {
    let s = setup(db).await;
    let ann = user(&s, "ann").await;
    let room_id = create_room(&s, "r", ("ann", ann)).await;
    let mut tx = s.cloud.chat.lock_room(&room_id).await.unwrap();
    let mut big = event(
        tx.head(),
        "m.room.message",
        None,
        &mxid("ann"),
        json!({"body": "x"}),
    );
    big.canonical = "x".repeat(64 * 1024 + 1);
    assert!(matches!(
        tx.insert(big).await,
        Err(Error::Invalid { field: "event", .. })
    ));
    let mut edge = event(
        tx.head(),
        "m.room.message",
        None,
        &mxid("ann"),
        json!({"body": "x"}),
    );
    edge.canonical = "x".repeat(64 * 1024);
    tx.insert(edge).await.unwrap();
    tx.commit().await.unwrap();
}

#[sqlx::test]
async fn state_events_update_current_state_and_memberships(db: PgPool) {
    let s = setup(db).await;
    let ann = user(&s, "ann").await;
    let bob = user(&s, "bob").await;
    let room_id = create_room(&s, "r", ("ann", ann)).await;
    set_state(&s, &room_id, "ann", "m.room.name", json!({"name": "One"})).await;
    set_state(&s, &room_id, "ann", "m.room.name", json!({"name": "Two"})).await;
    change_member(&s, &room_id, "ann", ("bob", bob), Membership::Invite).await;
    let mut tx = s.cloud.chat.lock_room(&room_id).await.unwrap();
    let name = tx.state_event("m.room.name", "").await.unwrap().unwrap();
    assert_eq!(name.content["name"], "Two");
    assert!(tx.state_event("m.room.topic", "").await.unwrap().is_none());
    let member = tx.member_event(&mxid("bob")).await.unwrap().unwrap();
    assert_eq!(member.content["membership"], "invite");
    let auth = tx.auth_state().await.unwrap();
    assert_eq!(auth.len(), 1);
    drop(tx);
    let invited = s
        .cloud
        .chat
        .member_user_ids(&room_id, Membership::Invite)
        .await
        .unwrap();
    assert_eq!(invited, vec![bob]);
}

#[sqlx::test]
async fn a_redaction_replaces_the_content_of_its_target(db: PgPool) {
    let s = setup(db).await;
    let ann = user(&s, "ann").await;
    let room_id = create_room(&s, "r", ("ann", ann)).await;
    let secret = say(&s, &room_id, "ann", "private words").await;
    let redaction = append(&s, &room_id, |head| {
        let mut new = event(
            head,
            "m.room.redaction",
            None,
            &mxid("ann"),
            json!({"redacts": secret.event_id}),
        );
        new.redaction = Some(acloud_core::chat::Redaction {
            target_event_id: secret.event_id.clone(),
            pruned_canonical: "{}".to_owned(),
            pruned_content: json!({}),
        });
        new
    })
    .await;
    let stored = s
        .cloud
        .chat
        .event(&room_id, ann, &secret.event_id)
        .await
        .unwrap();
    assert_eq!(stored.content, json!({}));
    assert_eq!(stored.canonical, "{}");
    assert_eq!(stored.redacted_by, Some(redaction.event_id));
    let mut tx = s.cloud.chat.lock_room(&room_id).await.unwrap();
    let mut missing = event(tx.head(), "m.room.redaction", None, &mxid("ann"), json!({}));
    missing.redaction = Some(acloud_core::chat::Redaction {
        target_event_id: "$nowhere".to_owned(),
        pruned_canonical: "{}".to_owned(),
        pruned_content: json!({}),
    });
    assert!(matches!(tx.insert(missing).await, Err(Error::NotFound)));
}

#[sqlx::test]
async fn a_committed_event_wakes_listeners_and_a_rolled_back_one_does_not(db: PgPool) {
    let s = setup(db).await;
    let ann = user(&s, "ann").await;
    let room_id = create_room(&s, "r", ("ann", ann)).await;
    let mut listener = s.cloud.chat.listen().await.unwrap();

    let mut tx = s.cloud.chat.lock_room(&room_id).await.unwrap();
    let new = event(
        tx.head(),
        "m.room.message",
        None,
        &mxid("ann"),
        json!({"body": "ghost"}),
    );
    tx.insert(new).await.unwrap();
    tx.rollback().await.unwrap();
    let quiet = tokio::time::timeout(Duration::from_millis(300), listener.next()).await;
    assert!(quiet.is_err());

    let sent = say(&s, &room_id, "ann", "real").await;
    let wake = tokio::time::timeout(Duration::from_secs(5), listener.next())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        wake,
        Wake::Notice(Notice::Event {
            room_id: room_id.clone(),
            stream_pos: sent.stream_pos
        })
    );
    assert_eq!(
        Notice::parse(
            &Notice::Event {
                room_id,
                stream_pos: 7
            }
            .payload()
        ),
        Some(Notice::Event {
            room_id: format!("!r:{SERVER}"),
            stream_pos: 7
        })
    );
    for notice in [
        Notice::Receipt {
            room_id: "!a:b".to_owned(),
            stream_pos: 3,
        },
        Notice::ToDevice { user_id: 4 },
        Notice::DeviceList { user_id: 5 },
        Notice::AccountData { user_id: 6 },
    ] {
        assert_eq!(Notice::parse(&notice.payload()), Some(notice));
    }
}
