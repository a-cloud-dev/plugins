use acloud_core::Error;
use acloud_core::calendar::{EventFields, EventPatch, Scope, Update};
use acloud_core::collections::{Kind, Role, home_uri};
use acloud_core::files::Condition;
use sqlx::PgPool;

use crate::common::{World, user, world};

pub(crate) fn plain(uid: &str, summary: &str, extra: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//t//EN\r\nBEGIN:VEVENT\r\nUID:{uid}\r\nDTSTAMP:20260101T000000Z\r\nDTSTART:20260310T090000Z\r\nDTEND:20260310T100000Z\r\nSUMMARY:{summary}\r\n{extra}END:VEVENT\r\nEND:VCALENDAR\r\n"
    )
}

pub(crate) struct Setup {
    pub(crate) world: World,
    pub(crate) alice: i64,
    pub(crate) bob: i64,
    pub(crate) shared: String,
}

pub(crate) async fn setup(db: PgPool, role: Role) -> Setup {
    let world = world(db);
    let alice = user(&world, "alice").await;
    let bob = user(&world, "bob").await;
    let collections = &world.cloud.collections;
    for (uid, summary, extra) in [
        ("open", "Teamsitzung", ""),
        ("secret", "Arzttermin", "CLASS:CONFIDENTIAL\r\n"),
        ("hidden", "Geheim", "CLASS:PRIVATE\r\n"),
    ] {
        collections
            .put(
                alice,
                Kind::Calendar,
                "personal",
                &format!("{uid}.ics"),
                &plain(uid, summary, extra),
                Condition::None,
            )
            .await
            .unwrap();
    }
    collections
        .share_with_user(alice, Kind::Calendar, "personal", bob, role)
        .await
        .unwrap();
    Setup {
        world,
        alice,
        bob,
        shared: home_uri("personal", "alice"),
    }
}

pub(crate) async fn titles(setup: &Setup, user: i64) -> Vec<String> {
    let range = setup
        .world
        .cloud
        .calendars
        .range(user, 1_772_323_200_000, 1_790_000_000_000, None)
        .await
        .unwrap();
    let mut titles: Vec<String> = range
        .events
        .iter()
        .map(|event| event.fields.title.clone())
        .collect();
    titles.sort();
    titles
}

#[sqlx::test]
async fn a_viewer_sees_details_masked_confidential_events_and_no_private_ones(db: PgPool) {
    let setup = setup(db, Role::View).await;
    let calendars = &setup.world.cloud.calendars;
    let listed = calendars.calendars(setup.bob).await.unwrap();
    assert!(listed.iter().any(|entry| entry.home_uri == setup.shared
        && entry.role == Role::View
        && entry.owner_name.as_deref() == Some("alice")));
    assert_eq!(
        titles(&setup, setup.bob).await,
        vec!["Busy", "Teamsitzung"],
        "private hidden, confidential masked"
    );
    assert_eq!(
        titles(&setup, setup.alice).await,
        vec!["Arzttermin", "Geheim", "Teamsitzung"]
    );
    assert_eq!(
        calendars
            .event(setup.bob, &setup.shared, "open")
            .await
            .unwrap()
            .fields
            .title,
        "Teamsitzung"
    );
    assert_eq!(
        calendars
            .event(setup.bob, &setup.shared, "secret")
            .await
            .unwrap()
            .fields
            .title,
        "Busy"
    );
    assert!(matches!(
        calendars.event(setup.bob, &setup.shared, "hidden").await,
        Err(Error::NotFound)
    ));
    let edit = EventPatch {
        title: Some("x".into()),
        ..EventPatch::default()
    };
    let update = Update {
        scope: Scope::All,
        recurrence_id: None,
        patch: &edit,
        rules: None,
        move_to: None,
        expected_sequence: 0,
    };
    assert!(matches!(
        calendars
            .update(setup.bob, &setup.shared, "open", update)
            .await,
        Err(Error::Forbidden)
    ));
    assert!(matches!(
        calendars
            .delete(setup.bob, &setup.shared, "open", Scope::All, None, None)
            .await,
        Err(Error::Forbidden)
    ));
    assert!(matches!(
        calendars
            .create(
                setup.bob,
                &setup.shared,
                &EventFields::blank("2026-06-01T10:00:00"),
                &[]
            )
            .await,
        Err(Error::Forbidden)
    ));
}

#[sqlx::test]
async fn busy_only_shows_nothing_but_busy_blocks(db: PgPool) {
    let setup = setup(db, Role::Busy).await;
    assert_eq!(
        titles(&setup, setup.bob).await,
        vec!["Busy", "Busy", "Busy"]
    );
    let range = setup
        .world
        .cloud
        .calendars
        .range(setup.bob, 1_772_323_200_000, 1_790_000_000_000, None)
        .await
        .unwrap();
    assert!(
        range
            .events
            .iter()
            .all(|event| event.fields.location.is_empty()
                && event.fields.description.is_empty()
                && event.fields.participants.is_empty())
    );
    assert!(matches!(
        setup
            .world
            .cloud
            .calendars
            .update(
                setup.bob,
                &setup.shared,
                "open",
                Update {
                    scope: Scope::All,
                    recurrence_id: None,
                    patch: &EventPatch::default(),
                    rules: None,
                    move_to: None,
                    expected_sequence: 0
                }
            )
            .await,
        Err(Error::Forbidden)
    ));
}

#[sqlx::test]
async fn an_editor_changes_the_owners_calendar_and_only_the_editor_can_undo(db: PgPool) {
    let setup = setup(db, Role::Edit).await;
    let calendars = &setup.world.cloud.calendars;
    let created = calendars
        .create(
            setup.bob,
            &setup.shared,
            &EventFields::blank("2026-06-01T10:00:00"),
            &[],
        )
        .await
        .unwrap();
    let event = created.changes[0].after.as_ref().unwrap();
    assert!(
        event.id.starts_with("personal_shared_by_alice/"),
        "the sharee sees the shared name: {}",
        event.id
    );
    assert!(
        calendars
            .event(setup.alice, "personal", &event.uid)
            .await
            .is_ok(),
        "it lives in the owner's calendar"
    );
    assert!(
        matches!(
            calendars.undo(setup.alice, &created.change_id).await,
            Err(Error::NotFound)
        ),
        "the owner cannot undo the editor's change"
    );
    let edit = EventPatch {
        title: Some("Neu".into()),
        ..EventPatch::default()
    };
    let update = Update {
        scope: Scope::All,
        recurrence_id: None,
        patch: &edit,
        rules: None,
        move_to: None,
        expected_sequence: 0,
    };
    calendars
        .update(setup.bob, &setup.shared, &event.uid, update)
        .await
        .unwrap();
    assert!(
        matches!(calendars.event(setup.bob, &setup.shared, "secret").await.map(|found| found.fields.title), Ok(title) if title == "Busy")
    );
    let secret = EventPatch {
        title: Some("x".into()),
        ..EventPatch::default()
    };
    let update = Update {
        scope: Scope::All,
        recurrence_id: None,
        patch: &secret,
        rules: None,
        move_to: None,
        expected_sequence: 0,
    };
    assert!(
        matches!(
            calendars
                .update(setup.bob, &setup.shared, "secret", update)
                .await,
            Err(Error::Forbidden)
        ),
        "no editing what is masked"
    );
    let removed = calendars
        .delete(setup.bob, &setup.shared, &event.uid, Scope::All, None, None)
        .await
        .unwrap();
    calendars.undo(setup.bob, &removed.change_id).await.unwrap();
    setup
        .world
        .cloud
        .collections
        .unshare(
            setup.alice,
            setup
                .world
                .cloud
                .collections
                .shares_of(setup.alice, Kind::Calendar, "personal")
                .await
                .unwrap()[0]
                .id,
        )
        .await
        .unwrap();
    assert!(matches!(
        calendars.undo(setup.bob, &created.change_id).await,
        Err(Error::NotFound)
    ));
    assert!(
        matches!(
            calendars.event(setup.bob, &setup.shared, "open").await,
            Err(Error::NotFound)
        ),
        "access ends with the share"
    );
}
