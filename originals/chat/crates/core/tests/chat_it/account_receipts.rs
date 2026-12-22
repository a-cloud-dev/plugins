use crate::common::*;
use acloud_core::Error;
use acloud_core::chat::{Membership, Notification};
use serde_json::json;
use sqlx::PgPool;

fn notify(user_id: i64, highlight: bool) -> Notification {
    Notification {
        user_id,
        highlight,
        thread_id: String::new(),
    }
}

#[sqlx::test]
async fn unread_counts_follow_receipts_and_membership(db: PgPool) {
    let s = setup(db).await;
    let ann = user(&s, "ann").await;
    let bob = user(&s, "bob").await;
    let carol = user(&s, "carol").await;
    let room = create_room(&s, "r", ("ann", ann)).await;
    change_member(&s, &room, "bob", ("bob", bob), Membership::Join).await;
    let chat = &s.cloud.chat;
    let send = |text: &'static str, highlight: bool| {
        let (s, room) = (&s, room.clone());
        async move {
            append(s, &room, |head| {
                let mut new = event(
                    head,
                    "m.room.message",
                    None,
                    &mxid("ann"),
                    json!({"body": text}),
                );
                new.notifications = vec![notify(bob, highlight), notify(carol, false)];
                new
            })
            .await
        }
    };
    let first = send("one", false).await;
    let second = send("two", true).await;
    send("three", false).await;

    let counts = chat.unread_in_room(bob, &room).await.unwrap();
    assert_eq!((counts.notification_count, counts.highlight_count), (3, 1));
    assert_eq!(chat.unread_total(bob).await.unwrap(), 3);
    assert_eq!(chat.unread_total(carol).await.unwrap(), 0);
    assert_eq!(chat.unread_total(ann).await.unwrap(), 0);

    assert!(
        chat.set_receipt(&room, bob, "m.read", None, &second.event_id, 10)
            .await
            .unwrap()
    );
    let counts = chat.unread_in_room(bob, &room).await.unwrap();
    assert_eq!((counts.notification_count, counts.highlight_count), (1, 0));
    assert!(
        !chat
            .set_receipt(&room, bob, "m.read", None, &first.event_id, 11)
            .await
            .unwrap()
    );
    assert_eq!(chat.unread_counts(bob).await.unwrap().len(), 1);

    let listed = chat.notifications(bob, None, false, 10).await.unwrap();
    assert_eq!(
        listed.iter().map(|row| row.is_read).collect::<Vec<_>>(),
        vec![false, true, true]
    );
    assert_eq!(
        chat.notifications(bob, None, true, 10).await.unwrap().len(),
        1
    );

    chat.set_read_markers(
        &room,
        bob,
        Some(&first.event_id),
        None,
        Some(&listed[0].event_id),
        12,
    )
    .await
    .unwrap();
    assert_eq!(chat.unread_total(bob).await.unwrap(), 0);
    let fully = chat
        .account_data(bob, Some(&room), "m.fully_read")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(fully["event_id"], first.event_id);

    change_member(&s, &room, "bob", ("bob", bob), Membership::Leave).await;
    send("while bob is gone", false).await;
    assert_eq!(chat.unread_total(bob).await.unwrap(), 0);
    assert_eq!(chat.prune_notifications(i64::MAX).await.unwrap(), 3);
}

#[sqlx::test]
async fn receipts_are_scoped_to_members_and_private_ones_stay_private(db: PgPool) {
    let s = setup(db).await;
    let ann = user(&s, "ann").await;
    let bob = user(&s, "bob").await;
    let carol = user(&s, "carol").await;
    let room = create_room(&s, "r", ("ann", ann)).await;
    let before = say(&s, &room, "ann", "before bob").await;
    change_member(&s, &room, "bob", ("bob", bob), Membership::Join).await;
    let after = say(&s, &room, "ann", "after bob").await;
    let chat = &s.cloud.chat;
    let start = chat.max_ephemeral_pos().await.unwrap();

    assert!(matches!(
        chat.set_receipt(&room, carol, "m.read", None, &after.event_id, 1)
            .await,
        Err(Error::Forbidden)
    ));
    assert!(matches!(
        chat.set_receipt(&room, bob, "m.read", None, &before.event_id, 1)
            .await,
        Err(Error::NotFound)
    ));
    chat.set_receipt(&room, bob, "m.read", None, &after.event_id, 1)
        .await
        .unwrap();
    chat.set_receipt(&room, bob, "m.read.private", None, &after.event_id, 1)
        .await
        .unwrap();
    chat.set_receipt(&room, ann, "m.read", Some("main"), &after.event_id, 1)
        .await
        .unwrap();

    let ann_sees = chat.receipts_since(ann, start).await.unwrap();
    assert_eq!(ann_sees.len(), 2);
    assert!(
        ann_sees
            .iter()
            .all(|receipt| receipt.receipt_type == "m.read")
    );
    let bob_sees = chat.receipts_since(bob, start).await.unwrap();
    assert_eq!(bob_sees.len(), 3);
    assert!(chat.receipts_since(carol, start).await.unwrap().is_empty());
    assert!(
        chat.receipts_since(ann, chat.max_ephemeral_pos().await.unwrap())
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(chat.room_receipts(&room, ann).await.unwrap().len(), 2);
    assert!(matches!(
        chat.room_receipts(&room, carol).await,
        Err(Error::Forbidden)
    ));
}

#[sqlx::test]
async fn account_data_is_per_user_and_per_room(db: PgPool) {
    let s = setup(db).await;
    let ann = user(&s, "ann").await;
    let bob = user(&s, "bob").await;
    let room = create_room(&s, "r", ("ann", ann)).await;
    let chat = &s.cloud.chat;
    let start = chat.max_ephemeral_pos().await.unwrap();
    chat.set_account_data(ann, None, "m.direct", &json!({"@x:y": [room]}))
        .await
        .unwrap();
    chat.set_account_data(
        ann,
        Some(&room),
        "m.tag",
        &json!({"tags": {"m.favourite": {}}}),
    )
    .await
    .unwrap();
    assert!(matches!(
        chat.set_account_data(bob, Some(&room), "m.tag", &json!({}))
            .await,
        Err(Error::Forbidden)
    ));
    chat.set_account_data(bob, None, "m.direct", &json!({}))
        .await
        .unwrap();

    assert_eq!(
        chat.account_data(ann, None, "m.direct")
            .await
            .unwrap()
            .unwrap()["@x:y"][0],
        room
    );
    assert!(
        chat.account_data(ann, None, "m.tag")
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        chat.account_data(bob, Some(&room), "m.tag")
            .await
            .unwrap()
            .is_none()
    );
    let changes = chat.account_data_since(ann, start).await.unwrap();
    assert_eq!(changes.len(), 2);
    assert_eq!(
        changes.iter().filter(|item| item.room_id.is_some()).count(),
        1
    );
    let latest = changes.iter().map(|item| item.stream_pos).max().unwrap();
    assert!(
        chat.account_data_since(ann, latest)
            .await
            .unwrap()
            .is_empty()
    );
    chat.set_account_data(ann, None, "m.direct", &json!({"new": true}))
        .await
        .unwrap();
    assert_eq!(chat.account_data_since(ann, latest).await.unwrap().len(), 1);
    assert!(
        chat.set_account_data(ann, None, "", &json!({}))
            .await
            .is_err()
    );
}
