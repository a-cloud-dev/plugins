use axum::http::StatusCode;
use sqlx::PgPool;

use crate::caldav::{event, put};
use crate::common::Harness;

const FEED: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//test//EN\r\nBEGIN:VEVENT\r\nUID:feed-1\r\nDTSTAMP:20260101T000000Z\r\nDTSTART:20261224T100000Z\r\nSUMMARY:Feed event\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

#[sqlx::test(migrations = "../core/migrations")]
async fn a_subscribed_calendar_refuses_writes_from_dav_clients(pool: PgPool) {
    let harness = Harness::new(pool).await;
    let (collection, due) = harness
        .cloud
        .calendars
        .subscribe(
            harness.user.id,
            "Feiertage",
            "#1a73e8",
            "https://example.com/de.ics",
            None,
        )
        .await
        .unwrap();
    harness
        .cloud
        .calendars
        .apply_feed(&due, FEED)
        .await
        .unwrap();
    let base = format!("/remote.php/dav/calendars/alice/{}/", collection.uri);

    let created = put(
        &harness,
        &format!("{base}mine.ics"),
        &event("mine", "20261225T100000Z", ""),
    )
    .await;
    assert_eq!(created.status, StatusCode::FORBIDDEN);

    let listing = harness.propfind(&base, "1", "").await;
    let name = listing
        .text()
        .split("<d:href>")
        .filter_map(|part| part.split("</d:href>").next())
        .find(|href| href.ends_with(".ics"))
        .unwrap()
        .to_owned();
    assert_eq!(
        harness.get_text(&name).await.matches("Feed event").count(),
        1
    );

    let removed = harness.send("DELETE", &name, &[], String::new()).await;
    assert_eq!(removed.status, StatusCode::FORBIDDEN);
    assert_eq!(
        harness.get_text(&name).await.matches("Feed event").count(),
        1
    );

    let own = put(
        &harness,
        "/remote.php/dav/calendars/alice/personal/own.ics",
        &event("own", "20261225T100000Z", ""),
    )
    .await;
    assert!(own.status.is_success());
}
