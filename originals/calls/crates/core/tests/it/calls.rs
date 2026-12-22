use acloud_core::Error;
use acloud_core::calls::{AdmissionStatus, NewRoom, is_code};
use sqlx::PgPool;

use crate::common::*;

fn room(title: &str, lobby: bool) -> NewRoom {
    NewRoom {
        title: title.to_owned(),
        event_uid: None,
        lobby,
    }
}

#[sqlx::test]
async fn rooms_get_unique_codes_in_the_meet_shape(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;

    let first = w
        .cloud
        .calls
        .create_room(ann, room(" Weekly ", true))
        .await
        .unwrap();
    let second = w
        .cloud
        .calls
        .create_room(ann, room("", false))
        .await
        .unwrap();

    assert!(is_code(&first.code) && is_code(&second.code));
    assert_ne!(first.code, second.code);
    assert_eq!(first.title, "Weekly");
    assert_eq!(w.cloud.calls.room(&first.code).await.unwrap(), first);
    assert!(matches!(
        w.cloud.calls.room("abc-defg-hij").await,
        Err(Error::NotFound)
    ));
    assert!(matches!(
        w.cloud.calls.room("x'; --").await,
        Err(Error::NotFound)
    ));
    assert_eq!(w.cloud.calls.rooms_of(ann).await.unwrap().len(), 2);
}

#[sqlx::test]
async fn only_the_owner_decides_about_a_guest(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let bob = user(&w, "bob").await;
    let room = w
        .cloud
        .calls
        .create_room(ann, room("Standup", true))
        .await
        .unwrap();

    let waiting = w
        .cloud
        .calls
        .request_admission(&room, "  Gina   Guest ")
        .await
        .unwrap();
    assert_eq!(waiting.status, AdmissionStatus::Pending);
    assert_eq!(waiting.name, "Gina Guest");
    assert!(
        w.cloud
            .calls
            .pending(bob, room.id)
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(w.cloud.calls.pending(ann, room.id).await.unwrap().len(), 1);
    assert!(matches!(
        w.cloud.calls.decide(bob, room.id, waiting.id, true).await,
        Err(Error::NotFound)
    ));

    let admitted = w
        .cloud
        .calls
        .decide(ann, room.id, waiting.id, true)
        .await
        .unwrap();
    assert_eq!(admitted.status, AdmissionStatus::Admitted);
    assert!(matches!(
        w.cloud.calls.decide(ann, room.id, waiting.id, false).await,
        Err(Error::NotFound)
    ));
    assert_eq!(
        w.cloud
            .calls
            .admission(room.id, waiting.id)
            .await
            .unwrap()
            .status,
        AdmissionStatus::Admitted
    );
}

#[sqlx::test]
async fn a_room_without_lobby_admits_at_once_and_a_denied_guest_stays_out(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let open = w
        .cloud
        .calls
        .create_room(ann, room("Open", false))
        .await
        .unwrap();
    let closed = w
        .cloud
        .calls
        .create_room(ann, room("Closed", true))
        .await
        .unwrap();

    let walked_in = w
        .cloud
        .calls
        .request_admission(&open, "Gina")
        .await
        .unwrap();
    assert_eq!(walked_in.status, AdmissionStatus::Admitted);

    let knocked = w
        .cloud
        .calls
        .request_admission(&closed, "Gus")
        .await
        .unwrap();
    let denied = w
        .cloud
        .calls
        .decide(ann, closed.id, knocked.id, false)
        .await
        .unwrap();
    assert_eq!(denied.status, AdmissionStatus::Denied);
    assert!(
        w.cloud
            .calls
            .pending(ann, closed.id)
            .await
            .unwrap()
            .is_empty()
    );
}

#[sqlx::test]
async fn requests_expire_and_names_are_checked(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let room = w
        .cloud
        .calls
        .create_room(ann, room("Late", true))
        .await
        .unwrap();

    assert!(matches!(
        w.cloud.calls.request_admission(&room, "   ").await,
        Err(Error::Invalid { field: "name", .. })
    ));
    let waiting = w
        .cloud
        .calls
        .request_admission(&room, "Gina")
        .await
        .unwrap();
    sqlx::query("UPDATE call_admissions SET expires_at = 1")
        .execute(&w.db)
        .await
        .unwrap();
    assert_eq!(
        w.cloud
            .calls
            .admission(room.id, waiting.id)
            .await
            .unwrap()
            .status,
        AdmissionStatus::Expired
    );
    assert!(
        w.cloud
            .calls
            .pending(ann, room.id)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(matches!(
        w.cloud.calls.decide(ann, room.id, waiting.id, true).await,
        Err(Error::NotFound)
    ));
    assert_eq!(w.cloud.calls.sweep_admissions().await.unwrap(), 1);
}

#[sqlx::test]
async fn deleting_the_owner_removes_the_rooms(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let made = w
        .cloud
        .calls
        .create_room(ann, room("Gone", true))
        .await
        .unwrap();
    sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(ann)
        .execute(&w.db)
        .await
        .unwrap();

    assert!(matches!(
        w.cloud.calls.room(&made.code).await,
        Err(Error::NotFound)
    ));
}

#[sqlx::test]
async fn stale_pending_requests_are_removed_and_decided_ones_stay(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let room = w
        .cloud
        .calls
        .create_room(ann, room("Tick", true))
        .await
        .unwrap();
    let stale = w.cloud.calls.request_admission(&room, "Old").await.unwrap();
    let fresh = w.cloud.calls.request_admission(&room, "New").await.unwrap();
    sqlx::query("UPDATE call_admissions SET expires_at = 1 WHERE id = $1")
        .bind(stale.id)
        .execute(&w.db)
        .await
        .unwrap();

    assert_eq!(w.cloud.calls.expire_pending().await.unwrap(), 1);
    assert!(w.cloud.calls.admission(room.id, fresh.id).await.is_ok());
    assert!(matches!(
        w.cloud.calls.admission(room.id, stale.id).await,
        Err(Error::NotFound)
    ));
}
