use crate::common::*;
use acloud::Subject;
use acloud::Timestamp;
use acloud::collections::Key;
use acloud::events::platform;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::json;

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

    w.app.deliver(platform::COLLECTION_CHANGED, &own).unwrap();

    assert_eq!(w.app.stand_ins().changes, [about]);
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
    let made = w.create(&own, fields("Review", "2027-03-02T09:00:00"), json!([]));

    w.app
        .ring(&Key::new(&own, made["uid"].as_str().unwrap()))
        .unwrap();

    let stand_ins = w.app.stand_ins();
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
