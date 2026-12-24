use crate::common::*;
use crate::dav::event;
use acloud::Subject;
use acloud::Timestamp;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::json;
use chrono::DateTime;
use std::thread::sleep;
use std::time::Duration;

const MARCH_SECOND: i64 = 1_803_945_600;
const DAY: i64 = 86_400;

#[test]
fn an_open_page_hears_of_changes_made_on_a_phone() {
    let mut w = World::new();
    let own = w.own();
    let about = Subject::new("calendar", &own);
    let Answer::Page(screen) = w.visit(Method::Get, "/", &json!({})) else {
        panic!("no page");
    };
    assert!(screen.watch.iter().any(|watch| watch.about == about));

    w.app.stand_ins().changes.clear();
    let written = w.put("one.ics", &event("one", "20270302T090000Z", ""));

    assert_eq!(written.status, 201);
    assert!(w.app.stand_ins().changes.contains(&about));
}

#[test]
fn whoever_gets_or_loses_a_calendar_sees_it_on_the_open_page() {
    let mut w = World::new();
    let own = w.own();
    let theirs = Subject::new("calendars", BEN.0);
    w.act(BEN);
    let Answer::Page(screen) = w.visit(Method::Get, "/", &json!({})) else {
        panic!("no page");
    };
    assert!(screen.watch.iter().any(|watch| watch.about == theirs));
    w.act(ANNA);
    let shares = format!("/calendars/{own}/shares");
    let wanted = json!({"id": BEN.0, "kind": "user", "role": "view"});

    let held = w.call(Method::Put, &shares, &wanted);
    assert_eq!(w.app.stand_ins().changes, std::slice::from_ref(&theirs));

    let share = held[0]["id"].as_str().unwrap();
    w.call(Method::Delete, &format!("{shares}/{share}"), &json!({}));
    assert_eq!(w.app.stand_ins().changes, [theirs.clone(), theirs]);
}

#[test]
fn a_reminder_leads_to_its_event() {
    let mut w = World::new();
    let own = w.own();
    let soon = DateTime::from_timestamp(Timestamp::now().unix_seconds() + 302, 0).unwrap();
    let mut review = fields("Review", &soon.format("%Y-%m-%dT%H:%M:%S").to_string());
    review["timeZone"] = json!("UTC");
    review["alerts"] = json!([{"minutesBefore": 5}]);
    w.create(&own, review, json!([]));

    for _ in 0..50 {
        w.app.run_job("ring", "").unwrap();
        if !w.app.stand_ins().notifications.is_empty() {
            break;
        }
        sleep(Duration::from_millis(100));
    }
    w.app.run_job("ring", "").unwrap();

    let stand_ins = w.app.stand_ins();
    assert_eq!(stand_ins.notifications.len(), 1);
    let (people, told) = &stand_ins.notifications[0];
    assert_eq!(people, &[ANNA.0]);
    assert!(format!("{told:?}").contains("/?event="), "{told:?}");
}

#[test]
fn the_day_ahead_has_no_hidden_calendars() {
    let mut w = World::new();
    let own = w.own();
    w.create(&own, fields("Review", "2027-03-02T09:00:00"), json!([]));
    let at = Timestamp::from_unix_seconds;
    let day = |w: &mut World| {
        w.app
            .agenda(at(MARCH_SECOND), at(MARCH_SECOND + DAY))
            .unwrap()
    };
    assert_eq!(day(&mut w)[0].title, "Review");

    let shown = format!("/calendars/{own}/shown");
    w.call(Method::Put, &shown, &json!({"shown": false}));

    assert!(day(&mut w).is_empty());
}

#[test]
fn the_day_ahead_has_no_cancelled_events() {
    let mut w = World::new();
    let own = w.own();
    let mut off = fields("Review", "2027-03-02T09:00:00");
    off["status"] = json!("cancelled");
    w.create(&own, off, json!([]));
    w.create(&own, fields("Lunch", "2027-03-02T12:00:00"), json!([]));
    let at = Timestamp::from_unix_seconds;

    let day = w
        .app
        .agenda(at(MARCH_SECOND), at(MARCH_SECOND + DAY))
        .unwrap();

    assert_eq!(day.len(), 1);
    assert_eq!(day[0].title, "Lunch");
}
