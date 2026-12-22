use acloud_core::Error;
use acloud_core::calendar::Scope;
use acloud_core::collections::Kind;
use acloud_core::files::Condition;
use sqlx::PgPool;

use crate::calendar_bridge::{Setup, patch, series, setup, stored, update};
use crate::common::user;

async fn rich_series(db: PgPool) -> Setup {
    let extra = "ATTENDEE;CN=Cara;PARTSTAT=TENTATIVE;X-SPECIAL=yes:mailto:cara@example.org\r\nCATEGORIES:Arbeit,Team\r\n";
    setup(db, &series(extra)).await
}

#[sqlx::test]
async fn undoing_delete_following_restores_the_text_byte_for_byte_and_redo_repeats_it(db: PgPool) {
    let setup = rich_series(db).await;
    let calendars = &setup.world.cloud.calendars;
    let original = stored(&setup, "series-1.ics").await;
    let deleted = calendars
        .delete(
            setup.alice,
            "personal",
            "series-1",
            Scope::Following,
            Some("2026-03-16T09:00:00"),
            None,
        )
        .await
        .unwrap();
    let cut = stored(&setup, "series-1.ics").await;
    assert_ne!(cut, original);
    let undone = calendars
        .undo(setup.alice, &deleted.change_id)
        .await
        .unwrap();
    assert_eq!(
        stored(&setup, "series-1.ics").await,
        original,
        "byte for byte, alarms, attendees and unknown properties included"
    );
    assert_eq!(
        undone.changes[0].after.as_ref().unwrap().recurrence_rules[0].count,
        Some(10)
    );
    assert!(
        matches!(
            calendars.undo(setup.alice, &deleted.change_id).await,
            Err(Error::NotFound)
        ),
        "a change is undone once"
    );
    let redone = calendars
        .undo(setup.alice, &undone.change_id)
        .await
        .unwrap();
    assert_eq!(
        stored(&setup, "series-1.ics").await,
        cut,
        "the same call is redo"
    );
    let again = calendars
        .undo(setup.alice, &redone.change_id)
        .await
        .unwrap();
    assert_eq!(stored(&setup, "series-1.ics").await, original);
    assert_ne!(again.change_id, redone.change_id);
}

#[sqlx::test]
async fn undoing_a_split_removes_the_created_series_and_undoing_a_delete_recreates_it_at_its_address(
    db: PgPool,
) {
    let setup = rich_series(db).await;
    let calendars = &setup.world.cloud.calendars;
    let original = stored(&setup, "series-1.ics").await;
    let edit = patch(serde_json::json!({ "title": "Ab jetzt anders" }));
    let split = calendars
        .update(
            setup.alice,
            "personal",
            "series-1",
            update(Scope::Following, Some("2026-04-06T09:00:00"), &edit, 0),
        )
        .await
        .unwrap();
    let tail_uid = split.changes[1].after.as_ref().unwrap().uid.clone();
    calendars.undo(setup.alice, &split.change_id).await.unwrap();
    assert_eq!(stored(&setup, "series-1.ics").await, original);
    assert!(matches!(
        calendars.event(setup.alice, "personal", &tail_uid).await,
        Err(Error::NotFound)
    ));
    let gone = calendars
        .delete(setup.alice, "personal", "series-1", Scope::All, None, None)
        .await
        .unwrap();
    assert!(
        setup
            .world
            .cloud
            .collections
            .object(setup.alice, Kind::Calendar, "personal", "series-1.ics")
            .await
            .is_err()
    );
    calendars.undo(setup.alice, &gone.change_id).await.unwrap();
    assert_eq!(
        stored(&setup, "series-1.ics").await,
        original,
        "same UID, same address, same text"
    );
    let created = calendars
        .create(
            setup.alice,
            "personal",
            &acloud_core::calendar::EventFields::blank("2026-06-01T10:00:00"),
            &[],
        )
        .await
        .unwrap();
    let uid = created.changes[0].after.as_ref().unwrap().uid.clone();
    let removed = calendars
        .undo(setup.alice, &created.change_id)
        .await
        .unwrap();
    assert!(removed.changes[0].after.is_none());
    assert!(matches!(
        calendars.event(setup.alice, "personal", &uid).await,
        Err(Error::NotFound)
    ));
}

#[sqlx::test]
async fn undo_is_refused_after_a_foreign_change_and_for_other_people(db: PgPool) {
    let setup = rich_series(db).await;
    let calendars = &setup.world.cloud.calendars;
    let edit = patch(serde_json::json!({ "title": "Meins" }));
    let mine = calendars
        .update(
            setup.alice,
            "personal",
            "series-1",
            update(Scope::All, None, &edit, 0),
        )
        .await
        .unwrap();
    let data = stored(&setup, "series-1.ics")
        .await
        .replace("SUMMARY:Meins", "SUMMARY:Von einem Handy");
    setup
        .world
        .cloud
        .collections
        .put(
            setup.alice,
            Kind::Calendar,
            "personal",
            "series-1.ics",
            &data,
            Condition::None,
        )
        .await
        .unwrap();
    assert!(matches!(
        calendars.undo(setup.alice, &mine.change_id).await,
        Err(Error::Changed)
    ));
    assert!(
        stored(&setup, "series-1.ics")
            .await
            .contains("Von einem Handy"),
        "nothing was touched"
    );
    let mallory = user(&setup.world, "mallory").await;
    let other = calendars
        .delete(setup.alice, "personal", "series-1", Scope::All, None, None)
        .await
        .unwrap();
    assert!(matches!(
        calendars.undo(mallory, &other.change_id).await,
        Err(Error::NotFound)
    ));
    assert!(matches!(
        calendars.undo(setup.alice, "no-such-change").await,
        Err(Error::NotFound)
    ));
}

#[sqlx::test]
async fn an_undo_is_an_ordinary_change_for_sync_clients_and_old_changes_are_pruned(db: PgPool) {
    let setup = rich_series(db).await;
    let calendars = &setup.world.cloud.calendars;
    let token = setup
        .world
        .cloud
        .collections
        .changes_since(setup.alice, Kind::Calendar, "personal", 0)
        .await
        .unwrap()
        .token;
    let deleted = calendars
        .delete(setup.alice, "personal", "series-1", Scope::All, None, None)
        .await
        .unwrap();
    calendars
        .undo(setup.alice, &deleted.change_id)
        .await
        .unwrap();
    let seen = setup
        .world
        .cloud
        .collections
        .changes_since(setup.alice, Kind::Calendar, "personal", token)
        .await
        .unwrap();
    let kinds: Vec<bool> = seen
        .changed
        .iter()
        .map(|change| change.is_deleted)
        .collect();
    assert_eq!(
        kinds,
        vec![false],
        "the client sees the object as changed again, newest state wins"
    );
    assert!(
        seen.changed
            .iter()
            .all(|change| change.uri == "series-1.ics")
    );
    let fresh = calendars
        .delete(setup.alice, "personal", "series-1", Scope::All, None, None)
        .await
        .unwrap();
    sqlx::query("UPDATE calendar_changes SET created_at = 0 WHERE token = $1")
        .bind(&fresh.change_id)
        .execute(&setup.world.db)
        .await
        .unwrap();
    assert!(setup.world.cloud.collections.prune_changes().await.unwrap() >= 1);
    assert!(matches!(
        calendars.undo(setup.alice, &fresh.change_id).await,
        Err(Error::NotFound)
    ));
}

#[sqlx::test]
async fn only_the_latest_two_hundred_changes_per_person_are_kept(db: PgPool) {
    let setup = setup(db, &series("")).await;
    let calendars = &setup.world.cloud.calendars;
    let first = calendars
        .create(
            setup.alice,
            "personal",
            &acloud_core::calendar::EventFields::blank("2026-06-01T10:00:00"),
            &[],
        )
        .await
        .unwrap();
    for _ in 0..200 {
        calendars
            .create(
                setup.alice,
                "personal",
                &acloud_core::calendar::EventFields::blank("2026-06-02T10:00:00"),
                &[],
            )
            .await
            .unwrap();
    }
    assert!(matches!(
        calendars.undo(setup.alice, &first.change_id).await,
        Err(Error::NotFound)
    ));
}
