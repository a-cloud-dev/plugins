use acloud_core::Error;
use acloud_core::calendar::Scope;
use sqlx::PgPool;

use crate::calendar_bridge::{patch, series, setup, stored, update};

#[sqlx::test]
async fn one_occurrence_can_be_moved_and_another_deleted(db: PgPool) {
    let setup = setup(db, &series("")).await;
    let moved = patch(serde_json::json!({ "start": "2026-03-16T14:00:00", "title": "Verschoben" }));
    setup
        .world
        .cloud
        .calendars
        .update(
            setup.alice,
            "personal",
            "series-1",
            update(Scope::This, Some("2026-03-16T09:00:00"), &moved, 0),
        )
        .await
        .unwrap();
    let text = stored(&setup, "series-1.ics").await;
    assert!(text.contains("RECURRENCE-ID;TZID=Europe/Berlin:20260316T090000"));
    assert!(text.contains("DTSTART;TZID=Europe/Berlin:20260316T140000"));
    assert!(text.contains("X-CUSTOM-FLAG:keep-me"));
    let removed = setup
        .world
        .cloud
        .calendars
        .delete(
            setup.alice,
            "personal",
            "series-1",
            Scope::This,
            Some("2026-03-23T09:00:00"),
            Some(1),
        )
        .await
        .unwrap()
        .changes;
    let event = removed[0].after.as_ref().unwrap();
    assert_eq!(
        event.recurrence_overrides["2026-03-23T09:00:00"].excluded,
        Some(true)
    );
    assert_eq!(
        event.recurrence_overrides["2026-03-16T09:00:00"]
            .patch
            .title
            .as_deref(),
        Some("Verschoben")
    );
    assert_eq!(
        event.recurrence_overrides["2026-03-16T09:00:00"]
            .patch
            .start
            .as_deref(),
        Some("2026-03-16T14:00:00")
    );
    assert!(
        stored(&setup, "series-1.ics")
            .await
            .contains("EXDATE;TZID=Europe/Berlin:20260323T090000")
    );
    let range = setup
        .world
        .cloud
        .calendars
        .range(setup.alice, 1_772_000_000_000, 1_775_000_000_000, None)
        .await
        .unwrap();
    let starts: Vec<i64> = range
        .occurrences
        .iter()
        .map(|found| found.start_ms / 1000)
        .collect();
    assert!(starts.contains(&1_773_666_000), "16 March 14:00 CET");
    assert!(!starts.contains(&(1_773_648_000)), "16 March 09:00 is gone");
    assert!(!starts.contains(&1_774_252_800), "23 March is deleted");
}

#[sqlx::test]
async fn a_series_splits_at_following_across_a_daylight_saving_change(db: PgPool) {
    let setup = setup(db, &series("")).await;
    let edit = patch(serde_json::json!({ "title": "Ab jetzt anders" }));
    let changes = setup
        .world
        .cloud
        .calendars
        .update(
            setup.alice,
            "personal",
            "series-1",
            update(Scope::Following, Some("2026-04-06T09:00:00"), &edit, 0),
        )
        .await
        .unwrap()
        .changes;
    assert_eq!(changes.len(), 2);
    let head = stored(&setup, "series-1.ics").await;
    assert!(
        head.contains("UNTIL=20260406T065959Z"),
        "8:59:59 local summer time is 6:59:59 UTC: {head}"
    );
    assert!(!head.contains("COUNT=10"));
    let tail = changes[1].after.as_ref().unwrap();
    assert_eq!(tail.fields.start, "2026-04-06T09:00:00");
    assert_eq!(tail.fields.title, "Ab jetzt anders");
    assert_eq!(
        tail.recurrence_rules[0].count,
        Some(5),
        "ten occurrences, five before the split"
    );
    assert_ne!(tail.uid, "series-1");
    let tail_text = stored(&setup, &format!("{}.ics", tail.uid)).await;
    assert!(
        tail_text.contains("TZID:Europe/Berlin") && tail_text.contains("BEGIN:VTIMEZONE"),
        "the zone definition travels along"
    );
    assert!(tail_text.contains("X-CUSTOM-FLAG:keep-me"));
    let range = setup
        .world
        .cloud
        .calendars
        .range(setup.alice, 1_772_000_000_000, 1_790_000_000_000, None)
        .await
        .unwrap();
    assert_eq!(range.occurrences.len(), 10, "no occurrence lost or doubled");
    let april_6 = range
        .occurrences
        .iter()
        .find(|found| found.start_ms / 1000 == 1_775_458_800)
        .unwrap();
    assert_eq!(
        april_6.recurrence_id.as_deref(),
        Some("2026-04-06T09:00:00")
    );
}

#[sqlx::test]
async fn deleting_following_cuts_the_series_and_all_removes_it(db: PgPool) {
    let setup = setup(db, &series("")).await;
    let cut = setup
        .world
        .cloud
        .calendars
        .delete(
            setup.alice,
            "personal",
            "series-1",
            Scope::Following,
            Some("2026-03-16T09:00:00"),
            None,
        )
        .await
        .unwrap()
        .changes;
    assert_eq!(
        cut[0].after.as_ref().unwrap().recurrence_rules[0]
            .until
            .as_deref(),
        Some("2026-03-16T08:59:59")
    );
    let range = setup
        .world
        .cloud
        .calendars
        .range(setup.alice, 1_772_000_000_000, 1_790_000_000_000, None)
        .await
        .unwrap();
    assert_eq!(range.occurrences.len(), 2);
    let gone = setup
        .world
        .cloud
        .calendars
        .delete(setup.alice, "personal", "series-1", Scope::All, None, None)
        .await
        .unwrap()
        .changes;
    assert!(gone[0].after.is_none());
    assert!(matches!(
        setup
            .world
            .cloud
            .calendars
            .event(setup.alice, "personal", "series-1")
            .await,
        Err(Error::NotFound)
    ));
}

fn plain_event(uid: &str, start: &str, extra: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//t//EN\r\nBEGIN:VEVENT\r\nUID:{uid}\r\nDTSTAMP:20260101T000000Z\r\nDTSTART:{start}\r\nDTEND:{start}\r\nSUMMARY:{uid}\r\n{extra}END:VEVENT\r\nEND:VCALENDAR\r\n"
    )
}

#[sqlx::test]
async fn one_hostile_event_cannot_hide_the_others_in_a_range(db: PgPool) {
    let setup = setup(db, &series("")).await;
    let collections = &setup.world.cloud.collections;
    collections
        .put(
            setup.alice,
            acloud_core::collections::Kind::Calendar,
            "personal",
            "hostile.ics",
            &plain_event("hostile", "20260310T090000Z", "RRULE:FREQ=SECONDLY\r\n"),
            acloud_core::files::Condition::None,
        )
        .await
        .unwrap();
    for number in 0..30 {
        let uid = format!("normal-{number}");
        let data = plain_event(&uid, "20260311T090000Z", "RRULE:FREQ=WEEKLY;COUNT=4\r\n");
        collections
            .put(
                setup.alice,
                acloud_core::collections::Kind::Calendar,
                "personal",
                &format!("{uid}.ics"),
                &data,
                acloud_core::files::Condition::None,
            )
            .await
            .unwrap();
    }
    let range = setup
        .world
        .cloud
        .calendars
        .range(setup.alice, 1_772_323_200_000, 1_790_000_000_000, None)
        .await
        .unwrap();
    let titles: Vec<&str> = range
        .events
        .iter()
        .map(|event| event.fields.title.as_str())
        .collect();
    assert!(
        titles.contains(&"hostile")
            && titles.contains(
                &"series-1"
                    .replace("series-1", "Teambesprechung M\u{fc}nchen")
                    .as_str()
            )
    );
    assert_eq!(
        (0..30)
            .filter(|number| titles.contains(&format!("normal-{number}").as_str()))
            .count(),
        30,
        "every normal event is in the answer"
    );
    let hostile = range
        .occurrences
        .iter()
        .filter(|found| found.event_id.ends_with("/hostile"))
        .count();
    assert_eq!(hostile, 1_000, "capped per event");
    assert_eq!(range.truncated_events, vec!["personal/hostile".to_owned()]);
    assert!(!range.is_truncated, "the answer as a whole is complete");
    let normal = range
        .occurrences
        .iter()
        .filter(|found| found.event_id.contains("/normal-"))
        .count();
    assert_eq!(normal, 30 * 4);
}
