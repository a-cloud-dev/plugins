use std::collections::BTreeMap;

use acloud_core::Error;
use acloud_core::calendar::{
    EventFields, EventPatch, Participant, ParticipantKind, ParticipantRole, ParticipationStatus,
    Scope, Update,
};
use acloud_core::collections::Kind;
use sqlx::PgPool;

use crate::common::{World, user, world};

pub(crate) struct Setup {
    pub(crate) world: World,
    pub(crate) alice: i64,
    pub(crate) bob: i64,
    pub(crate) mallory: i64,
}

pub(crate) async fn email(world: &World, id: i64, address: &str) {
    sqlx::query("UPDATE users SET email = $2 WHERE id = $1")
        .bind(id)
        .bind(address)
        .execute(&world.db)
        .await
        .unwrap();
}

pub(crate) async fn setup(db: PgPool) -> Setup {
    let world = world(db);
    let (alice, bob, mallory) = (
        user(&world, "alice").await,
        user(&world, "bob").await,
        user(&world, "mallory").await,
    );
    email(&world, alice, "alice@example.org").await;
    email(&world, bob, "bob@example.org").await;
    email(&world, mallory, "mallory@example.org").await;
    Setup {
        world,
        alice,
        bob,
        mallory,
    }
}

pub(crate) fn days_ahead(days: i64) -> String {
    (chrono::Utc::now() + chrono::Duration::days(days))
        .format("%Y-%m-%dT10:00:00")
        .to_string()
}

pub(crate) fn person(address: &str, owner: bool) -> (String, Participant) {
    let roles = if owner {
        vec![ParticipantRole::Owner]
    } else {
        vec![ParticipantRole::Attendee]
    };
    (
        address.to_owned(),
        Participant {
            name: String::new(),
            email: address.to_owned(),
            roles,
            participation_status: ParticipationStatus::NeedsAction,
            kind: ParticipantKind::Individual,
        },
    )
}

pub(crate) fn invitation(guests: &[&str]) -> EventFields {
    let mut fields = EventFields::blank("2026-06-01T10:00:00");
    fields.title = "Planung".to_owned();
    fields.time_zone = Some("Europe/Berlin".to_owned());
    fields.participants = BTreeMap::from_iter(
        std::iter::once(person("alice@example.org", true))
            .chain(guests.iter().map(|guest| person(guest, false))),
    );
    fields
}

pub(crate) async fn stored(setup: &Setup, owner: i64, uid: &str) -> String {
    let found = setup
        .world
        .cloud
        .collections
        .object_by_uid(owner, Kind::Calendar, "personal", uid)
        .await
        .unwrap();
    found.data
}

#[sqlx::test]
async fn an_invitation_reaches_people_of_the_installation_and_says_who_was_not_notified(
    db: PgPool,
) {
    let setup = setup(db).await;
    let calendars = &setup.world.cloud.calendars;
    let created = calendars
        .create(
            setup.alice,
            "personal",
            &invitation(&["bob@example.org", "eve@outside.example"]),
            &[],
        )
        .await
        .unwrap();
    assert_eq!(
        created.not_notified,
        vec!["eve@outside.example"],
        "outsiders are named, nobody pretends mail was sent"
    );
    let uid = created.changes[0].after.as_ref().unwrap().uid.clone();
    let mine = stored(&setup, setup.alice, &uid).await.replace("\r\n ", "");
    assert!(
        mine.contains("SCHEDULE-STATUS=1.2")
            && mine.contains("SCHEDULE-STATUS=5.1;X-ACLOUD-NOT-NOTIFIED=TRUE"),
        "{mine}"
    );
    let copy = calendars.event(setup.bob, "personal", &uid).await.unwrap();
    assert_eq!(
        copy.fields.participants["bob@example.org"].participation_status,
        ParticipationStatus::NeedsAction
    );
    assert!(copy.fields.title == "Planung");
    let inbox = calendars.inbox(setup.bob).await.unwrap();
    assert_eq!((inbox.len(), inbox[0].method.as_str()), (1, "REQUEST"));
    assert!(inbox[0].data.contains("METHOD:REQUEST") && inbox[0].data.contains("BEGIN:VEVENT"));
    assert!(
        calendars.inbox(setup.alice).await.unwrap().is_empty(),
        "the organiser gets no mail from himself"
    );
}

#[sqlx::test]
async fn answering_is_written_to_the_organisers_event_and_nothing_loops(db: PgPool) {
    let setup = setup(db).await;
    let calendars = &setup.world.cloud.calendars;
    let created = calendars
        .create(
            setup.alice,
            "personal",
            &invitation(&["bob@example.org"]),
            &[],
        )
        .await
        .unwrap();
    let uid = created.changes[0].after.as_ref().unwrap().uid.clone();
    let answered = calendars
        .rsvp(setup.bob, "personal", &uid, ParticipationStatus::Accepted)
        .await
        .unwrap();
    assert!(answered.not_notified.is_empty());
    let boss = calendars
        .event(setup.alice, "personal", &uid)
        .await
        .unwrap();
    assert_eq!(
        boss.fields.participants["bob@example.org"].participation_status,
        ParticipationStatus::Accepted
    );
    assert_eq!(
        boss.sequence, 0,
        "an answer does not rewrite the organiser's event"
    );
    let replies: Vec<_> = calendars
        .inbox(setup.alice)
        .await
        .unwrap()
        .into_iter()
        .map(|message| message.method)
        .collect();
    assert_eq!(replies, vec!["REPLY"]);
    assert_eq!(
        calendars.inbox(setup.bob).await.unwrap().len(),
        1,
        "no second request came back"
    );
    calendars
        .rsvp(setup.bob, "personal", &uid, ParticipationStatus::Declined)
        .await
        .unwrap();
    assert_eq!(
        calendars
            .event(setup.alice, "personal", &uid)
            .await
            .unwrap()
            .fields
            .participants["bob@example.org"]
            .participation_status,
        ParticipationStatus::Declined
    );
    assert!(matches!(
        calendars
            .rsvp(
                setup.bob,
                "personal",
                &uid,
                ParticipationStatus::NeedsAction
            )
            .await,
        Err(Error::Invalid { .. })
    ));
    assert!(matches!(
        calendars
            .rsvp(
                setup.mallory,
                "personal",
                &uid,
                ParticipationStatus::Accepted
            )
            .await,
        Err(Error::NotFound)
    ));
}

#[sqlx::test]
async fn changes_and_cancellations_reach_participants_and_a_participant_may_only_answer(
    db: PgPool,
) {
    let setup = setup(db).await;
    let calendars = &setup.world.cloud.calendars;
    let created = calendars
        .create(
            setup.alice,
            "personal",
            &invitation(&["bob@example.org"]),
            &[],
        )
        .await
        .unwrap();
    let uid = created.changes[0].after.as_ref().unwrap().uid.clone();
    calendars
        .rsvp(setup.bob, "personal", &uid, ParticipationStatus::Accepted)
        .await
        .unwrap();
    let own = EventPatch {
        alerts: Some(vec![acloud_core::calendar::AlertOffset {
            minutes_before: 5,
        }]),
        ..EventPatch::default()
    };
    let bobs = calendars.event(setup.bob, "personal", &uid).await.unwrap();
    calendars
        .update(
            setup.bob,
            "personal",
            &uid,
            Update {
                scope: Scope::All,
                recurrence_id: None,
                patch: &own,
                rules: None,
                move_to: None,
                expected_sequence: bobs.sequence,
            },
        )
        .await
        .unwrap();
    let rename = EventPatch {
        title: Some("Meins".into()),
        ..EventPatch::default()
    };
    let bobs = calendars.event(setup.bob, "personal", &uid).await.unwrap();
    assert!(matches!(
        calendars
            .update(
                setup.bob,
                "personal",
                &uid,
                Update {
                    scope: Scope::All,
                    recurrence_id: None,
                    patch: &rename,
                    rules: None,
                    move_to: None,
                    expected_sequence: bobs.sequence
                }
            )
            .await,
        Err(Error::Forbidden)
    ));
    let mut sneaky = bobs.fields.participants.clone();
    sneaky.insert(
        "eve@outside.example".to_owned(),
        person("eve@outside.example", false).1,
    );
    let more = EventPatch {
        participants: Some(sneaky),
        ..EventPatch::default()
    };
    assert!(
        matches!(
            calendars
                .update(
                    setup.bob,
                    "personal",
                    &uid,
                    Update {
                        scope: Scope::All,
                        recurrence_id: None,
                        patch: &more,
                        rules: None,
                        move_to: None,
                        expected_sequence: bobs.sequence
                    }
                )
                .await,
            Err(Error::Forbidden)
        ),
        "a guest cannot invite others"
    );
    let moved = EventPatch {
        start: Some("2026-06-02T11:00:00".into()),
        title: Some("Verschoben".into()),
        ..EventPatch::default()
    };
    let before = calendars
        .event(setup.alice, "personal", &uid)
        .await
        .unwrap();
    calendars
        .update(
            setup.alice,
            "personal",
            &uid,
            Update {
                scope: Scope::All,
                recurrence_id: None,
                patch: &moved,
                rules: None,
                move_to: None,
                expected_sequence: before.sequence,
            },
        )
        .await
        .unwrap();
    let copy = calendars.event(setup.bob, "personal", &uid).await.unwrap();
    assert_eq!(
        (copy.fields.title.as_str(), copy.fields.start.as_str()),
        ("Verschoben", "2026-06-02T11:00:00")
    );
    assert_eq!(
        copy.fields.participants["bob@example.org"].participation_status,
        ParticipationStatus::NeedsAction,
        "a new time asks again"
    );
    assert_eq!(copy.fields.alerts.len(), 1, "his own alarm stays");
    let methods: Vec<_> = calendars
        .inbox(setup.bob)
        .await
        .unwrap()
        .into_iter()
        .map(|message| message.method)
        .collect();
    assert_eq!(methods, vec!["REQUEST", "REQUEST"]);
    let current = calendars
        .event(setup.alice, "personal", &uid)
        .await
        .unwrap();
    calendars
        .delete(
            setup.alice,
            "personal",
            &uid,
            Scope::All,
            None,
            Some(current.sequence),
        )
        .await
        .unwrap();
    assert!(
        stored(&setup, setup.bob, &uid)
            .await
            .contains("STATUS:CANCELLED")
    );
    assert_eq!(
        calendars.inbox(setup.bob).await.unwrap()[0].method,
        "CANCEL"
    );
}
