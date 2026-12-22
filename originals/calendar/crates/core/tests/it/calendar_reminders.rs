use acloud_core::calendar::{AlertOffset, EventFields};
use sqlx::PgPool;

use crate::common::{user, world};

fn soon(minutes: i64, title: &str, alert: u32) -> EventFields {
    let start = chrono::Utc::now() + chrono::Duration::minutes(minutes);
    let mut fields = EventFields::blank(&start.format("%Y-%m-%dT%H:%M:%S").to_string());
    fields.title = title.to_owned();
    fields.time_zone = Some("UTC".to_owned());
    fields.alerts = vec![AlertOffset {
        minutes_before: alert,
    }];
    fields
}

async fn reminders(w: &crate::common::World, who: i64) -> Vec<String> {
    w.cloud
        .notifications
        .list(who, 50)
        .await
        .unwrap()
        .into_iter()
        .filter(|item| item.app == "calendar" && item.kind == "reminder")
        .map(|item| item.details.0.get("title").cloned().unwrap_or_default())
        .collect()
}

#[sqlx::test]
async fn a_due_alert_reaches_the_owner_once_and_nobody_else(db: PgPool) {
    let w = world(db);
    let (alice, bob) = (user(&w, "alice").await, user(&w, "bob").await);
    let calendars = &w.cloud.calendars;
    calendars
        .create(alice, "personal", &soon(10, "Bald", 15), &[])
        .await
        .unwrap();
    calendars
        .create(alice, "personal", &soon(120, "Spaeter", 15), &[])
        .await
        .unwrap();
    calendars
        .create(alice, "personal", &soon(10, "Ohne", 0), &[])
        .await
        .unwrap();

    assert_eq!(calendars.remind_due().await.unwrap(), 1);
    assert_eq!(reminders(&w, alice).await, ["Bald"]);
    let linked = w.cloud.notifications.list(alice, 10).await.unwrap();
    let href = linked[0].href.clone().unwrap();
    assert!(
        href.starts_with("/calendar?event=") && href.contains("&day="),
        "{href}"
    );
    assert!(reminders(&w, bob).await.is_empty());
    assert_eq!(
        calendars.remind_due().await.unwrap(),
        0,
        "each reminder is sent once"
    );
    assert_eq!(reminders(&w, alice).await.len(), 1);
}
