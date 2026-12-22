use crate::common::*;
use acloud_core::Error;
use acloud_core::chat::{Direction, Membership, View};
use serde_json::json;
use sqlx::PgPool;

struct Story {
    s: Setup,
    room: String,
    ann: i64,
    bob: i64,
    carol: i64,
    dave: i64,
    erin: i64,
    marks: Marks,
}

type Marks = Vec<(&'static str, i64)>;

async fn first_stay(s: &Setup, room: &str, (bob, dave): (i64, i64), marks: &mut Marks) {
    marks.push((
        "m1",
        say(s, room, "ann", "m1 before everyone").await.stream_pos,
    ));
    set_state(s, room, "ann", "m.room.topic", json!({"topic": "before"})).await;
    marks.push((
        "invite",
        change_member(s, room, "ann", ("bob", bob), Membership::Invite)
            .await
            .stream_pos,
    ));
    change_member(s, room, "ann", ("dave", dave), Membership::Invite).await;
    marks.push((
        "m2",
        say(s, room, "ann", "m2 while bob is invited")
            .await
            .stream_pos,
    ));
    marks.push((
        "join1",
        change_member(s, room, "bob", ("bob", bob), Membership::Join)
            .await
            .stream_pos,
    ));
    say(s, room, "bob", "m3 bob first stay").await;
    say(s, room, "ann", "m4 bob first stay").await;
    marks.push((
        "leave1",
        change_member(s, room, "bob", ("bob", bob), Membership::Leave)
            .await
            .stream_pos,
    ));
}

async fn away_and_back(s: &Setup, room: &str, (bob, erin): (i64, i64), marks: &mut Marks) {
    say(s, room, "ann", "m5 bob away").await;
    set_state(
        s,
        room,
        "ann",
        "m.room.topic",
        json!({"topic": "while away"}),
    )
    .await;
    say(s, room, "ann", "m6 bob away").await;
    marks.push((
        "join2",
        change_member(s, room, "bob", ("bob", bob), Membership::Join)
            .await
            .stream_pos,
    ));
    say(s, room, "bob", "m7 bob second stay").await;
    marks.push((
        "ban",
        change_member(s, room, "ann", ("bob", bob), Membership::Ban)
            .await
            .stream_pos,
    ));
    say(s, room, "ann", "m8 after the ban").await;
    set_state(
        s,
        room,
        "ann",
        "m.room.topic",
        json!({"topic": "after ban"}),
    )
    .await;
    change_member(s, room, "ann", ("erin", erin), Membership::Ban).await;
}

async fn story(db: PgPool) -> Story {
    let s = setup(db).await;
    let ann = user(&s, "ann").await;
    let bob = user(&s, "bob").await;
    let carol = user(&s, "carol").await;
    let dave = user(&s, "dave").await;
    let erin = user(&s, "erin").await;
    let room = create_room(&s, "story", ("ann", ann)).await;
    let mut marks = Vec::new();
    first_stay(&s, &room, (bob, dave), &mut marks).await;
    away_and_back(&s, &room, (bob, erin), &mut marks).await;
    Story {
        s,
        room,
        ann,
        bob,
        carol,
        dave,
        erin,
        marks,
    }
}

impl Story {
    fn pos(&self, name: &str) -> i64 {
        self.marks
            .iter()
            .find(|(found, _)| *found == name)
            .unwrap()
            .1
    }

    async fn all(&self, user: i64) -> Vec<String> {
        let timeline = self
            .s
            .cloud
            .chat
            .timeline(&self.room, user, Direction::Forward, None, None, 500)
            .await
            .unwrap();
        bodies(&timeline.events)
    }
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
