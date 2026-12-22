use acloud_core::Error;
use acloud_core::collections::{Kind, Role};
use acloud_core::files::Condition;
use sqlx::PgPool;

use crate::calendar_sharing::{Setup, setup};

const NOW: i64 = 1_780_315_200;
const MONDAY_NINE_MS: i64 = 1_780_304_400_000;

fn event(uid: &str, summary: &str, start: &str, extra: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//t//EN\r\nBEGIN:VEVENT\r\nUID:{uid}\r\nDTSTAMP:20260101T000000Z\r\nDTSTART:{start}\r\nDURATION:PT1H\r\nSUMMARY:{summary}\r\n{extra}END:VEVENT\r\nEND:VCALENDAR\r\n"
    )
}

async fn put(setup: &Setup, uid: &str, text: &str) {
    setup
        .world
        .cloud
        .collections
        .put(
            setup.alice,
            Kind::Calendar,
            "personal",
            &format!("{uid}.ics"),
            text,
            Condition::None,
        )
        .await
        .unwrap();
}

async fn fill(setup: &Setup) {
    put(
        setup,
        "past",
        &event(
            "past",
            "Planung Quartal",
            "20260310T090000Z",
            "LOCATION:Berlin\r\nDESCRIPTION:Zahlen\\, Ziele\r\nATTENDEE;CN=Bea Bauer:mailto:bea@example.org\r\n",
        ),
    )
    .await;
    put(
        setup,
        "future",
        &event("future", "Planung Zukunft", "20260901T090000Z", ""),
    )
    .await;
    put(
        setup,
        "weekly",
        &event(
            "weekly",
            "Standup",
            "20260105T090000Z",
            "RRULE:FREQ=WEEKLY\r\n",
        ),
    )
    .await;
    put(
        setup,
        "doc",
        &event(
            "doc",
            "Arzttermin Planung",
            "20260915T090000Z",
            "CLASS:CONFIDENTIAL\r\n",
        ),
    )
    .await;
    put(
        setup,
        "hid",
        &event(
            "hid",
            "Geheim Planung",
            "20260916T090000Z",
            "CLASS:PRIVATE\r\n",
        ),
    )
    .await;
}

async fn found(setup: &Setup, user: i64, query: &str) -> Vec<String> {
    setup
        .world
        .cloud
        .calendars
        .search(user, query, 50, NOW)
        .await
        .unwrap()
        .iter()
        .map(|hit| hit.event.uid.clone())
        .collect()
}

#[sqlx::test]
async fn the_owner_finds_title_place_description_and_participants_nearest_first(db: PgPool) {
    let setup = setup(db, Role::View).await;
    fill(&setup).await;
    assert_eq!(
        found(&setup, setup.alice, "PLANUNG").await,
        vec!["past", "future", "doc", "hid"],
        "nearest to today first, the owner sees all of their own"
    );
    for (query, uid) in [
        ("berlin", "past"),
        ("ziele", "past"),
        ("bea@example", "past"),
        ("bauer", "past"),
        ("standup", "weekly"),
    ] {
        assert!(
            found(&setup, setup.alice, query)
                .await
                .contains(&uid.to_owned()),
            "{query}"
        );
    }
    assert!(found(&setup, setup.alice, "nothing here").await.is_empty());
    assert!(found(&setup, setup.alice, "   ").await.is_empty());
}

#[sqlx::test]
async fn a_series_answers_with_the_occurrence_nearest_to_today(db: PgPool) {
    let setup = setup(db, Role::View).await;
    fill(&setup).await;
    let hits = setup
        .world
        .cloud
        .calendars
        .search(setup.alice, "standup", 10, NOW)
        .await
        .unwrap();
    assert_eq!(hits.len(), 1, "one hit per event");
    assert_eq!(hits[0].occurrence.start_ms, MONDAY_NINE_MS);
    assert!(hits[0].is_past);
    assert!(hits[0].occurrence.recurrence_id.is_some());
    let past = setup
        .world
        .cloud
        .calendars
        .search(setup.alice, "quartal", 10, NOW)
        .await
        .unwrap();
    assert!(past[0].is_past);
    let future = setup
        .world
        .cloud
        .calendars
        .search(setup.alice, "zukunft", 10, NOW)
        .await
        .unwrap();
    assert!(!future[0].is_past);
}

#[sqlx::test]
async fn shared_calendars_are_searched_by_their_rights_and_masked_events_are_never_found(
    db: PgPool,
) {
    let setup = setup(db, Role::View).await;
    fill(&setup).await;
    assert_eq!(
        found(&setup, setup.bob, "planung").await,
        vec!["past", "future"],
        "private is hidden, confidential is masked and so not found"
    );
    assert!(found(&setup, setup.bob, "busy").await.is_empty());
    assert!(found(&setup, setup.bob, "arzttermin").await.is_empty());
    assert_eq!(found(&setup, setup.bob, "bea@example").await, vec!["past"]);
    let hit = setup
        .world
        .cloud
        .calendars
        .search(setup.bob, "zukunft", 5, NOW)
        .await
        .unwrap();
    assert_eq!(
        hit[0].event.calendar_id, setup.shared,
        "named as bob sees it"
    );
}

#[sqlx::test]
async fn the_busy_role_and_strangers_find_nothing_and_limits_hold(db: PgPool) {
    let setup = setup(db, Role::Busy).await;
    fill(&setup).await;
    assert!(found(&setup, setup.bob, "planung").await.is_empty());
    assert!(found(&setup, setup.bob, "standup").await.is_empty());
    let limited = setup
        .world
        .cloud
        .calendars
        .search(setup.alice, "planung", 2, NOW)
        .await
        .unwrap();
    assert_eq!(limited.len(), 2);
    let long = "x".repeat(201);
    assert!(matches!(
        setup
            .world
            .cloud
            .calendars
            .search(setup.alice, &long, 5, NOW)
            .await,
        Err(Error::Invalid { .. })
    ));
}
