use crate::common::*;
use crate::visibility_story::story;
use acloud_core::Error;
use acloud_core::chat::{Direction, Membership, View};
use sqlx::PgPool;

#[sqlx::test]
async fn a_member_sees_only_the_spans_in_which_they_were_joined(db: PgPool) {
    let st = story(db).await;
    assert_eq!(
        st.all(st.bob).await,
        vec![
            "@bob:chat.example:join",
            "m3 bob first stay",
            "m4 bob first stay",
            "@bob:chat.example:leave",
            "@bob:chat.example:join",
            "m7 bob second stay",
            "@bob:chat.example:ban",
        ]
    );
    let ann_view = st.all(st.ann).await;
    assert!(ann_view.contains(&"m1 before everyone".to_owned()));
    assert!(ann_view.contains(&"m8 after the ban".to_owned()));
    assert!(ann_view.contains(&"m6 bob away".to_owned()));
}

#[sqlx::test]
async fn people_who_never_joined_get_nothing(db: PgPool) {
    let st = story(db).await;
    for outsider in [st.carol, st.dave, st.erin] {
        assert!(st.all(outsider).await.is_empty());
        let backwards =
            st.s.cloud
                .chat
                .timeline(&st.room, outsider, Direction::Backward, None, None, 500)
                .await
                .unwrap();
        assert!(backwards.events.is_empty());
        assert!(matches!(
            st.s.cloud.chat.state(&st.room, outsider).await,
            Err(Error::Forbidden)
        ));
        assert!(matches!(
            st.s.cloud.chat.members(&st.room, outsider, None).await,
            Err(Error::Forbidden)
        ));
        assert!(matches!(
            st.s.cloud
                .chat
                .state_event_for(&st.room, outsider, "m.room.topic", "")
                .await,
            Err(Error::Forbidden)
        ));
    }
    assert_eq!(
        st.s.cloud.chat.view(&st.room, st.carol).await.unwrap(),
        View::Outside
    );
    assert_eq!(
        st.s.cloud.chat.view(&st.room, st.dave).await.unwrap(),
        View::Invited
    );
    assert_eq!(
        st.s.cloud.chat.view(&st.room, st.erin).await.unwrap(),
        View::Outside
    );
    assert!(matches!(
        st.s.cloud.chat.view(&st.room, st.bob).await.unwrap(),
        View::Left { .. }
    ));
    assert_eq!(
        st.s.cloud.chat.view(&st.room, st.ann).await.unwrap(),
        View::Joined
    );
}

#[sqlx::test]
async fn single_events_respect_the_spans(db: PgPool) {
    let st = story(db).await;
    let ids: Vec<(String, i64)> =
        sqlx::query_as("SELECT event_id, stream_pos FROM chat_events WHERE event_type = 'm.room.message' ORDER BY stream_pos")
            .fetch_all(&st.s.db)
            .await
            .unwrap();
    let (m1, _) = &ids[0];
    let (m3, _) = &ids[2];
    let (m8, _) = &ids[7];
    let chat = &st.s.cloud.chat;
    assert!(matches!(
        chat.event(&st.room, st.bob, m1).await,
        Err(Error::NotFound)
    ));
    assert!(matches!(
        chat.event(&st.room, st.bob, m8).await,
        Err(Error::NotFound)
    ));
    assert!(chat.event(&st.room, st.bob, m3).await.is_ok());
    assert!(matches!(
        chat.event(&st.room, st.carol, m3).await,
        Err(Error::NotFound)
    ));
}

#[sqlx::test]
async fn state_for_a_leaver_is_frozen_at_their_last_event(db: PgPool) {
    let st = story(db).await;
    let chat = &st.s.cloud.chat;
    let topic = chat
        .state_event_for(&st.room, st.bob, "m.room.topic", "")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(topic.content["topic"], "while away");
    let state = chat.state(&st.room, st.bob).await.unwrap();
    let bob_member = state
        .iter()
        .find(|event| event.state_key.as_deref() == Some("@bob:chat.example"))
        .unwrap();
    assert_eq!(bob_member.content["membership"], "ban");
    assert!(state.iter().all(|event| event.stream_pos <= st.pos("ban")));
    let erin_member = state
        .iter()
        .find(|event| event.state_key.as_deref() == Some("@erin:chat.example"));
    assert!(erin_member.is_none());

    let current = chat.state(&st.room, st.ann).await.unwrap();
    let topic = current
        .iter()
        .find(|event| event.event_type == "m.room.topic")
        .unwrap();
    assert_eq!(topic.content["topic"], "after ban");
}

#[sqlx::test]
async fn members_follow_the_viewers_span(db: PgPool) {
    let st = story(db).await;
    let chat = &st.s.cloud.chat;
    let joined = chat
        .members(&st.room, st.ann, Some(Membership::Join))
        .await
        .unwrap();
    assert_eq!(bodies(&joined), vec!["@ann:chat.example:join"]);
    let banned = chat
        .members(&st.room, st.ann, Some(Membership::Ban))
        .await
        .unwrap();
    assert_eq!(banned.len(), 2);
    let invited = chat
        .members(&st.room, st.ann, Some(Membership::Invite))
        .await
        .unwrap();
    assert_eq!(bodies(&invited), vec!["@dave:chat.example:invite"]);
    let as_bob = chat.members(&st.room, st.bob, None).await.unwrap();
    let names: Vec<String> = bodies(&as_bob);
    assert!(names.contains(&"@bob:chat.example:ban".to_owned()));
    assert!(names.contains(&"@ann:chat.example:join".to_owned()));
    assert!(names.iter().all(|name| !name.contains("erin")));
}
