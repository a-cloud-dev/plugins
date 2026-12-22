use crate::common::*;
use acloud_core::chat::{Direction, Membership};
use serde_json::json;
use sqlx::PgPool;

pub(crate) struct Story {
    pub(crate) s: Setup,
    pub(crate) room: String,
    pub(crate) ann: i64,
    pub(crate) bob: i64,
    pub(crate) carol: i64,
    pub(crate) dave: i64,
    pub(crate) erin: i64,
    pub(crate) marks: Marks,
}

pub(crate) type Marks = Vec<(&'static str, i64)>;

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

pub(crate) async fn story(db: PgPool) -> Story {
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
    pub(crate) fn pos(&self, name: &str) -> i64 {
        self.marks
            .iter()
            .find(|(found, _)| *found == name)
            .unwrap()
            .1
    }

    pub(crate) async fn all(&self, user: i64) -> Vec<String> {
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
