use crate::common::*;
use crate::visibility_story::story;
use acloud_core::Error;
use acloud_core::chat::{Direction, Membership, View};
use sqlx::PgPool;

#[sqlx::test]
async fn an_invited_user_gets_stripped_state_only(db: PgPool) {
    let st = story(db).await;
    let chat = &st.s.cloud.chat;
    let stripped = chat.stripped_state(&st.room, st.dave).await.unwrap();
    let kinds: Vec<&str> = stripped
        .iter()
        .map(|event| event.event_type.as_str())
        .collect();
    assert!(kinds.contains(&"m.room.create"));
    assert!(kinds.contains(&"m.room.topic"));
    assert!(kinds.contains(&"m.room.member"));
    assert!(
        stripped
            .iter()
            .all(|event| event.event_type != "m.room.message")
    );
    let members: Vec<&str> = stripped
        .iter()
        .filter(|event| event.event_type == "m.room.member")
        .filter_map(|event| event.state_key.as_deref())
        .collect();
    assert_eq!(members.len(), 2);
    assert!(members.contains(&"@dave:chat.example") && members.contains(&"@ann:chat.example"));
    assert!(matches!(
        chat.stripped_state(&st.room, st.carol).await,
        Err(Error::Forbidden)
    ));
    assert!(matches!(
        chat.stripped_state(&st.room, st.bob).await,
        Err(Error::Forbidden)
    ));
    assert!(matches!(
        chat.stripped_state(&st.room, st.ann).await,
        Err(Error::Forbidden)
    ));
}

#[sqlx::test]
async fn paging_forward_and_backward_never_leaves_the_span(db: PgPool) {
    let st = story(db).await;
    let chat = &st.s.cloud.chat;
    let first = chat
        .timeline(&st.room, st.bob, Direction::Forward, None, None, 3)
        .await
        .unwrap();
    assert_eq!(first.events.len(), 3);
    assert!(first.has_more);
    let last = first.events.last().unwrap().stream_pos;
    let rest = chat
        .timeline(&st.room, st.bob, Direction::Forward, Some(last), None, 100)
        .await
        .unwrap();
    assert_eq!(rest.events.len(), 4);
    assert!(!rest.has_more);
    let back = chat
        .timeline(&st.room, st.bob, Direction::Backward, None, None, 100)
        .await
        .unwrap();
    let mut forward: Vec<_> = first
        .events
        .iter()
        .chain(rest.events.iter())
        .map(|event| event.event_id.clone())
        .collect();
    forward.reverse();
    assert_eq!(
        back.events
            .iter()
            .map(|event| event.event_id.clone())
            .collect::<Vec<_>>(),
        forward
    );
    let bounded = chat
        .timeline(
            &st.room,
            st.bob,
            Direction::Backward,
            Some(st.pos("join2")),
            Some(st.pos("join1")),
            100,
        )
        .await
        .unwrap();
    assert_eq!(bodies(&bounded.events).len(), 3);
}

#[sqlx::test]
async fn room_lists_and_changes_respect_membership(db: PgPool) {
    let st = story(db).await;
    let chat = &st.s.cloud.chat;
    let other = create_room(&st.s, "second", ("ann", st.ann)).await;
    let latest = say(&st.s, &other, "ann", "newest").await.stream_pos;

    let ann_rooms = chat.rooms_of_user(st.ann, None, 50, 0).await.unwrap();
    assert_eq!(
        ann_rooms
            .iter()
            .map(|item| item.room_id.as_str())
            .collect::<Vec<_>>(),
        vec![other.as_str(), st.room.as_str()]
    );
    assert_eq!(ann_rooms[0].latest_pos, latest);

    let bob_rooms = chat.rooms_of_user(st.bob, None, 50, 0).await.unwrap();
    assert_eq!(bob_rooms.len(), 1);
    assert_eq!(bob_rooms[0].membership, "ban");
    assert_eq!(bob_rooms[0].latest_pos, st.pos("ban"));

    let dave_rooms = chat
        .rooms_of_user(st.dave, Some(Membership::Invite), 50, 0)
        .await
        .unwrap();
    assert_eq!(dave_rooms.len(), 1);
    assert!(
        chat.rooms_of_user(st.carol, None, 50, 0)
            .await
            .unwrap()
            .is_empty()
    );

    assert_eq!(chat.rooms_changed_since(st.bob, 0).await.unwrap().len(), 1);
    assert!(
        chat.rooms_changed_since(st.bob, st.pos("ban"))
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        chat.rooms_changed_since(st.carol, 0)
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(chat.rooms_changed_since(st.dave, 0).await.unwrap().len(), 1);
    let ann_changes = chat
        .rooms_changed_since(st.ann, st.pos("ban"))
        .await
        .unwrap();
    assert_eq!(ann_changes.len(), 2);
    let none = chat.rooms_changed_since(st.ann, latest).await.unwrap();
    assert!(none.is_empty());
    say(&st.s, &other, "ann", "again").await;
    let one = chat.rooms_changed_since(st.ann, latest).await.unwrap();
    assert_eq!(one.len(), 1);
    assert_eq!(one[0].room_id, other);
    assert_eq!(chat.max_stream_pos().await.unwrap(), one[0].latest_pos);
}

#[sqlx::test]
async fn an_invite_that_is_declined_never_opens_a_span(db: PgPool) {
    let st = story(db).await;
    change_member(
        &st.s,
        &st.room,
        "dave",
        ("dave", st.dave),
        Membership::Leave,
    )
    .await;
    let chat = &st.s.cloud.chat;
    assert_eq!(chat.view(&st.room, st.dave).await.unwrap(), View::Outside);
    assert!(st.all(st.dave).await.is_empty());
    assert!(matches!(
        chat.state(&st.room, st.dave).await,
        Err(Error::Forbidden)
    ));
    let spans: i64 =
        sqlx::query_scalar("SELECT count(*) FROM chat_visibility_spans WHERE user_id = $1")
            .bind(st.dave)
            .fetch_one(&st.s.db)
            .await
            .unwrap();
    assert_eq!(spans, 0);
}

#[sqlx::test]
async fn shared_rooms_need_both_to_be_joined(db: PgPool) {
    let st = story(db).await;
    let chat = &st.s.cloud.chat;
    assert!(!chat.shares_room(st.ann, st.bob).await.unwrap());
    assert!(!chat.shares_room(st.ann, st.dave).await.unwrap());
    change_member(
        &st.s,
        &st.room,
        "carol",
        ("carol", st.carol),
        Membership::Join,
    )
    .await;
    assert!(chat.shares_room(st.ann, st.carol).await.unwrap());
    assert!(chat.shares_room(st.carol, st.ann).await.unwrap());
}
