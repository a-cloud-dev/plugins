use crate::common::*;
use crate::keys::login;
use acloud_core::Error;
use acloud_core::chat::{Notice, ToDeviceDelivery, Wake};
use serde_json::json;
use sqlx::PgPool;
use std::collections::HashSet;
use std::time::Duration;

#[sqlx::test]
async fn to_device_messages_queue_per_device_and_die_on_ack(db: PgPool) {
    let s = setup(db).await;
    let ann = user(&s, "ann").await;
    let bob = user(&s, "bob").await;
    let (phone, _) = login(&s, bob, "Phone").await;
    let (laptop, _) = login(&s, bob, "Laptop").await;
    let chat = &s.cloud.chat;
    let mut listener = chat.listen().await.unwrap();

    let stored = chat
        .send_to_device(
            &mxid("ann"),
            "m.room_key_request",
            &[
                ToDeviceDelivery {
                    user_id: bob,
                    device_id: None,
                    content: json!({"n": 1}),
                },
                ToDeviceDelivery {
                    user_id: bob,
                    device_id: Some(phone.clone()),
                    content: json!({"n": 2}),
                },
                ToDeviceDelivery {
                    user_id: bob,
                    device_id: Some("GHOST".to_owned()),
                    content: json!({"n": 3}),
                },
                ToDeviceDelivery {
                    user_id: ann,
                    device_id: None,
                    content: json!({"n": 4}),
                },
            ],
        )
        .await
        .unwrap();
    assert_eq!(stored, 3);
    let wake = tokio::time::timeout(Duration::from_secs(5), listener.next())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(wake, Wake::Notice(Notice::ToDevice { user_id: bob }));

    let on_phone = chat.to_device_since(bob, &phone, 0, 100).await.unwrap();
    assert_eq!(
        on_phone
            .iter()
            .map(|m| m.content["n"].as_i64().unwrap())
            .collect::<Vec<_>>(),
        vec![1, 2]
    );
    assert_eq!(on_phone[0].sender, mxid("ann"));
    let on_laptop = chat.to_device_since(bob, &laptop, 0, 100).await.unwrap();
    assert_eq!(on_laptop.len(), 1);
    assert!(
        chat.to_device_since(ann, &phone, 0, 100)
            .await
            .unwrap()
            .is_empty()
    );

    let first = on_phone[0].stream_id;
    assert_eq!(
        chat.to_device_since(bob, &phone, first, 100)
            .await
            .unwrap()
            .len(),
        1
    );
    assert_eq!(chat.ack_to_device(bob, &phone, first).await.unwrap(), 1);
    assert_eq!(
        chat.to_device_since(bob, &phone, 0, 100)
            .await
            .unwrap()
            .len(),
        1
    );
    chat.ack_to_device(bob, &phone, on_phone[1].stream_id)
        .await
        .unwrap();
    assert!(
        chat.to_device_since(bob, &phone, 0, 100)
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        chat.to_device_since(bob, &laptop, 0, 100)
            .await
            .unwrap()
            .len(),
        1
    );
    assert!(chat.max_to_device_pos().await.unwrap() >= on_phone[1].stream_id);

    let huge = json!({ "blob": "x".repeat(70_000) });
    let refused = chat
        .send_to_device(
            &mxid("ann"),
            "m.dummy",
            &[ToDeviceDelivery {
                user_id: bob,
                device_id: None,
                content: huge,
            }],
        )
        .await;
    assert!(matches!(refused, Err(Error::Invalid { .. })));
    let many: Vec<ToDeviceDelivery> = (0..1001)
        .map(|_| ToDeviceDelivery {
            user_id: bob,
            device_id: None,
            content: json!({}),
        })
        .collect();
    assert!(
        chat.send_to_device(&mxid("ann"), "m.dummy", &many)
            .await
            .is_err()
    );
}

#[sqlx::test]
async fn to_device_stream_ids_stay_ordered_under_concurrent_senders(db: PgPool) {
    let s = std::sync::Arc::new(setup(db).await);
    let bob = user(&s, "bob").await;
    let (phone, _) = login(&s, bob, "Phone").await;
    let mut tasks = Vec::new();
    for sender in 0..8 {
        let (s, phone) = (s.clone(), phone.clone());
        tasks.push(tokio::spawn(async move {
            for round in 0..5 {
                let delivery = ToDeviceDelivery {
                    user_id: bob,
                    device_id: Some(phone.clone()),
                    content: json!({"n": sender * 10 + round}),
                };
                s.cloud
                    .chat
                    .send_to_device("@x:y", "m.dummy", &[delivery])
                    .await
                    .unwrap();
            }
        }));
    }
    for task in tasks {
        task.await.unwrap();
    }
    let all = s
        .cloud
        .chat
        .to_device_since(bob, &phone, 0, 1000)
        .await
        .unwrap();
    assert_eq!(all.len(), 40);
    let ids: HashSet<i64> = all.iter().map(|m| m.stream_id).collect();
    assert_eq!(ids.len(), 40);
}
