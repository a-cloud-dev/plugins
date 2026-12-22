use acloud_core::calendar::{EventPatch, ParticipationStatus, Scope, Update};
use acloud_core::collections::Kind;
use acloud_core::files::Condition;
use sqlx::PgPool;

use crate::calendar_invites::{days_ahead, invitation, setup, stored};

#[sqlx::test]
async fn a_series_split_invites_the_new_series_and_removing_a_guest_cancels(db: PgPool) {
    let setup = setup(db).await;
    let calendars = &setup.world.cloud.calendars;
    let rules: Vec<acloud_core::calendar::RecurrenceRule> =
        serde_json::from_value(serde_json::json!([{ "frequency": "weekly", "count": 6 }])).unwrap();
    let created = calendars
        .create(
            setup.alice,
            "personal",
            &invitation(&["bob@example.org"]),
            &rules,
        )
        .await
        .unwrap();
    let uid = created.changes[0].after.as_ref().unwrap().uid.clone();
    let edit = EventPatch {
        title: Some("Ab jetzt".into()),
        ..EventPatch::default()
    };
    let split = calendars
        .update(
            setup.alice,
            "personal",
            &uid,
            Update {
                scope: Scope::Following,
                recurrence_id: Some("2026-06-15T10:00:00"),
                patch: &edit,
                rules: None,
                move_to: None,
                expected_sequence: 0,
            },
        )
        .await
        .unwrap();
    let tail = split.changes[1].after.as_ref().unwrap().uid.clone();
    assert_eq!(
        calendars
            .event(setup.bob, "personal", &tail)
            .await
            .unwrap()
            .fields
            .title,
        "Ab jetzt"
    );
    assert!(calendars.event(setup.bob, "personal", &uid).await.is_ok());
    let current = calendars
        .event(setup.alice, "personal", &uid)
        .await
        .unwrap();
    let mut people = current.fields.participants.clone();
    people.remove("bob@example.org");
    let patch = EventPatch {
        participants: Some(people),
        ..EventPatch::default()
    };
    calendars
        .update(
            setup.alice,
            "personal",
            &uid,
            Update {
                scope: Scope::All,
                recurrence_id: None,
                patch: &patch,
                rules: None,
                move_to: None,
                expected_sequence: current.sequence,
            },
        )
        .await
        .unwrap();
    assert!(
        stored(&setup, setup.bob, &uid)
            .await
            .contains("STATUS:CANCELLED")
    );
    assert!(
        !stored(&setup, setup.bob, &tail)
            .await
            .contains("STATUS:CANCELLED")
    );
}

#[sqlx::test]
async fn forged_organisers_and_forged_answers_do_nothing(db: PgPool) {
    let setup = setup(db).await;
    let calendars = &setup.world.cloud.calendars;
    let mallory = calendars.user_by_id(setup.mallory).await.unwrap();
    let forged = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//x//EN\r\nBEGIN:VEVENT\r\nUID:forged-1\r\nDTSTAMP:20260101T000000Z\r\nDTSTART:20260601T100000Z\r\nDTEND:20260601T110000Z\r\nSUMMARY:Von Alice\r\nORGANIZER:mailto:alice@example.org\r\nATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:bob@example.org\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    let prepared = calendars
        .prepare(&mallory, None, Some(forged))
        .await
        .unwrap();
    assert!(
        prepared.deliveries.is_empty(),
        "an organiser that is not the writer sends nothing"
    );
    let own = forged.replace("mailto:alice@example.org", "mailto:mallory@example.org");
    let private = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//x//EN\r\nBEGIN:VEVENT\r\nUID:forged-1\r\nDTSTAMP:20260101T000000Z\r\nDTSTART:20260601T100000Z\r\nDTEND:20260601T110000Z\r\nSUMMARY:Bobs Privates\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    setup
        .world
        .cloud
        .collections
        .put(
            setup.bob,
            Kind::Calendar,
            "personal",
            "private.ics",
            private,
            Condition::None,
        )
        .await
        .unwrap();
    let hijack = own.replace("mailto:alice@example.org", "mailto:mallory@example.org");
    let invite = calendars
        .prepare(&mallory, None, Some(&hijack))
        .await
        .unwrap();
    calendars.deliver(&invite).await;
    let kept = setup
        .world
        .cloud
        .collections
        .object_by_uid(setup.bob, Kind::Calendar, "personal", "forged-1")
        .await
        .unwrap();
    assert!(
        kept.data.contains("Bobs Privates") && !kept.data.contains("Von Alice"),
        "an invitation never overwrites an event of someone else: {}",
        kept.data
    );
    let bob = calendars.user_by_id(setup.bob).await.unwrap();
    let carol_copy = forged.replace(
        "mailto:bob@example.org",
        "mailto:bob@example.org\r\nATTENDEE;PARTSTAT=ACCEPTED:mailto:carol@example.org",
    );
    let edited = calendars
        .prepare(&bob, Some(forged), Some(&carol_copy))
        .await
        .unwrap();
    assert!(
        edited.deliveries.is_empty(),
        "a guest cannot answer for somebody else"
    );
    let nobody = forged.replace("mailto:bob@example.org", "mailto:nobody@example.org");
    let stranger = calendars.prepare(&bob, None, Some(&nobody)).await.unwrap();
    assert!(stranger.deliveries.is_empty() && stranger.not_notified.is_empty());
    let boss = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//x//EN\r\nBEGIN:VEVENT\r\nUID:real-1\r\nDTSTAMP:20260101T000000Z\r\nDTSTART:20260601T100000Z\r\nDTEND:20260601T110000Z\r\nSUMMARY:Echt\r\nORGANIZER:mailto:alice@example.org\r\nATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:alice@example.org\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    setup
        .world
        .cloud
        .collections
        .put(
            setup.alice,
            Kind::Calendar,
            "personal",
            "real-1.ics",
            boss,
            Condition::None,
        )
        .await
        .unwrap();
    let fake_reply = calendars
        .prepare(
            &mallory,
            None,
            Some(&boss.replace(
                "ATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:alice@example.org",
                "ATTENDEE;PARTSTAT=ACCEPTED:mailto:mallory@example.org",
            )),
        )
        .await
        .unwrap();
    calendars.deliver(&fake_reply).await;
    assert!(
        !stored(&setup, setup.alice, "real-1")
            .await
            .contains("mallory@example.org"),
        "nobody adds himself to an organiser's event"
    );
}

#[sqlx::test]
async fn open_invitations_list_only_what_still_waits_for_an_answer(db: PgPool) {
    let setup = setup(db).await;
    let calendars = &setup.world.cloud.calendars;
    let mut later = invitation(&["bob@example.org"]);
    later.start = days_ahead(60);
    later.title = "Weit weg".to_owned();
    let mut sooner = invitation(&["bob@example.org"]);
    sooner.start = days_ahead(10);
    sooner.title = "Bald".to_owned();
    let mut past = invitation(&["bob@example.org"]);
    past.start = "2020-01-02T10:00:00".to_owned();
    past.title = "Vorbei".to_owned();
    for fields in [&later, &sooner, &past] {
        calendars
            .create(setup.alice, "personal", fields, &[])
            .await
            .unwrap();
    }
    let waiting = calendars.open_invitations(setup.bob, 10).await.unwrap();
    assert_eq!(
        waiting
            .iter()
            .map(|found| found.title.as_str())
            .collect::<Vec<_>>(),
        vec!["Bald", "Weit weg"],
        "ordered by start, past ones left out"
    );
    assert_eq!(waiting[0].organizer_email, "alice@example.org");
    assert_eq!(
        calendars
            .open_invitations(setup.bob, 1)
            .await
            .unwrap()
            .len(),
        1
    );
    assert!(
        calendars
            .open_invitations(setup.alice, 10)
            .await
            .unwrap()
            .is_empty(),
        "the organiser answers nothing"
    );
    calendars
        .rsvp(
            setup.bob,
            "personal",
            &waiting[0].uid,
            ParticipationStatus::Accepted,
        )
        .await
        .unwrap();
    assert_eq!(
        calendars
            .open_invitations(setup.bob, 10)
            .await
            .unwrap()
            .len(),
        1
    );
}

#[sqlx::test]
async fn free_busy_follows_the_sharing_role_and_skips_free_declined_and_cancelled_events(
    db: PgPool,
) {
    let setup = setup(db).await;
    let calendars = &setup.world.cloud.calendars;
    let day_from = 1_780_272_000_000_i64;
    let day_to = day_from + 7 * 86_400_000;
    let plain = |uid: &str, extra: &str| {
        format!(
            "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//t//EN\r\nBEGIN:VEVENT\r\nUID:{uid}\r\nDTSTAMP:20260101T000000Z\r\nDTSTART:20260602T090000Z\r\nDTEND:20260602T100000Z\r\nSUMMARY:{uid}\r\n{extra}END:VEVENT\r\nEND:VCALENDAR\r\n"
        )
    };
    for (uid, extra) in [
        ("busy", ""),
        ("free", "TRANSP:TRANSPARENT\r\n"),
        ("gone", "STATUS:CANCELLED\r\n"),
        ("maybe", "STATUS:TENTATIVE\r\n"),
    ] {
        setup
            .world
            .cloud
            .collections
            .put(
                setup.alice,
                Kind::Calendar,
                "personal",
                &format!("{uid}.ics"),
                &plain(uid, extra),
                Condition::None,
            )
            .await
            .unwrap();
    }
    let hidden = calendars
        .busy(setup.bob, &[setup.alice], day_from, day_to)
        .await
        .unwrap();
    assert!(
        !hidden[0].is_visible && hidden[0].intervals.is_empty(),
        "nothing is shared, nothing is shown"
    );
    setup
        .world
        .cloud
        .collections
        .share_with_user(
            setup.alice,
            Kind::Calendar,
            "personal",
            setup.bob,
            acloud_core::collections::Role::Busy,
        )
        .await
        .unwrap();
    let shown = calendars
        .busy(setup.bob, &[setup.alice, setup.bob], day_from, day_to)
        .await
        .unwrap();
    assert!(shown[0].is_visible);
    let kinds: Vec<_> = shown[0]
        .intervals
        .iter()
        .map(|interval| {
            (
                interval.start_ms,
                interval.end_ms,
                format!("{:?}", interval.status),
            )
        })
        .collect();
    assert_eq!(
        kinds.len(),
        2,
        "busy and tentative of the same hour stay apart: {kinds:?}"
    );
    assert!(
        shown[1].is_visible && shown[1].intervals.is_empty(),
        "his own empty calendar"
    );
    assert!(
        calendars
            .busy(
                setup.bob,
                &[setup.alice],
                day_from,
                day_from + 500 * 86_400_000
            )
            .await
            .is_err()
    );
}
