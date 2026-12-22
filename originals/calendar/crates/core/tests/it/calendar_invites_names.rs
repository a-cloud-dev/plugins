use std::collections::BTreeMap;

use acloud_core::calendar::{EventFields, ParticipationStatus};
use sqlx::PgPool;

use crate::calendar_invites::{Setup, person, setup, stored};

async fn invite(setup: &Setup, organizer: &str, guests: &[&str]) -> (String, Vec<String>) {
    let mut fields = EventFields::blank("2026-06-01T10:00:00");
    fields.title = "Planung".to_owned();
    fields.time_zone = Some("Europe/Berlin".to_owned());
    fields.participants = BTreeMap::from_iter(
        std::iter::once(person(organizer, true))
            .chain(guests.iter().map(|guest| person(guest, false))),
    );
    let created = setup
        .world
        .cloud
        .calendars
        .create(setup.alice, "personal", &fields, &[])
        .await
        .unwrap();
    let uid = created.changes[0].after.as_ref().unwrap().uid.clone();
    (uid, created.not_notified)
}

async fn status_at(setup: &Setup, reader: i64, uid: &str, guest: &str) -> ParticipationStatus {
    let calendars = &setup.world.cloud.calendars;
    let event = calendars.event(reader, "personal", uid).await.unwrap();
    event.fields.participants[guest].participation_status
}

#[sqlx::test]
async fn a_guest_chosen_by_user_name_is_invited_and_answers(db: PgPool) {
    let setup = setup(db).await;
    sqlx::query("UPDATE users SET email = NULL WHERE id = $1")
        .bind(setup.mallory)
        .execute(&setup.world.db)
        .await
        .unwrap();
    let guests = ["bob", "mallory"];
    let (uid, not_notified) = invite(&setup, "alice@example.org", &guests).await;
    assert!(not_notified.is_empty(), "{not_notified:?}");
    let data = stored(&setup, setup.alice, &uid).await.replace("\r\n ", "");
    assert!(data.contains(":principal:principals/users/bob"), "{data}");
    assert!(!data.contains("bob@example.org"), "{data}");

    for (id, name) in [(setup.bob, "bob"), (setup.mallory, "mallory")] {
        let waiting = status_at(&setup, id, &uid, name).await;
        assert_eq!(waiting, ParticipationStatus::NeedsAction);
        let calendars = &setup.world.cloud.calendars;
        calendars
            .rsvp(id, "personal", &uid, ParticipationStatus::Accepted)
            .await
            .unwrap();
        let seen = status_at(&setup, setup.alice, &uid, name).await;
        assert_eq!(seen, ParticipationStatus::Accepted, "{name}");
    }
}

#[sqlx::test]
async fn an_organizer_without_an_address_invites_and_unknown_names_are_reported(db: PgPool) {
    let setup = setup(db).await;
    sqlx::query("UPDATE users SET email = NULL")
        .execute(&setup.world.db)
        .await
        .unwrap();
    let (uid, not_notified) = invite(&setup, "alice", &["bob", "nobody"]).await;
    assert_eq!(not_notified, vec!["nobody"]);
    let waiting = status_at(&setup, setup.bob, &uid, "bob").await;
    assert_eq!(waiting, ParticipationStatus::NeedsAction);
}
