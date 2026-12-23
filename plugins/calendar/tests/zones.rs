use crate::common::*;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

const MARCH: i64 = 1_803_859_200;
const APRIL: i64 = 1_806_537_600;

fn flight() -> Value {
    let mut wanted = fields("Flight", "2027-03-02T17:00:00");
    wanted["timeZone"] = json!("Asia/Tokyo");
    wanted["endTimeZone"] = json!("America/Los_Angeles");
    wanted["duration"] = json!("PT10H");
    wanted
}

fn times(event: &Value) -> (&Value, &Value, &Value) {
    (
        &event["timeZone"],
        &event["endTimeZone"],
        &event["duration"],
    )
}

#[test]
fn an_event_ends_in_another_zone_and_keeps_it() {
    let mut w = World::new();
    let own = w.own();
    let made = w.create(&own, flight(), json!([]));
    let both = (json!("Asia/Tokyo"), json!("America/Los_Angeles"));
    let there = (&both.0, &both.1, &json!("PT10H"));
    assert_eq!(times(&made), there);

    w.change(
        &made,
        "all",
        None,
        json!({"start": "2027-03-03T18:00:00", "title": "Later flight"}),
    );
    let held = w.events(MARCH, APRIL)[0].clone();
    assert_eq!(times(&held), there);

    w.change(&held, "all", None, json!({"endTimeZone": null}));
    let plain = w.events(MARCH, APRIL)[0].clone();
    assert_eq!(plain["endTimeZone"], Value::Null);
    assert_eq!(plain["duration"], "PT10H");
}

#[test]
fn a_day_of_a_series_keeps_the_zone_of_its_end() {
    let mut w = World::new();
    let own = w.own();
    let made = w.create(&own, flight(), daily(5));
    let day = "2027-03-04T17:00:00";
    let one = w.change(&made, "this", Some(day), json!({"title": "Full"}));
    let patch = &one["changes"][0]["after"]["recurrenceOverrides"][day];
    assert_eq!(patch["title"], "Full");
    assert!(patch.get("endTimeZone").is_none());
    assert!(patch.get("duration").is_none());
}

#[test]
fn an_unknown_zone_for_the_end_is_refused() {
    let mut w = World::new();
    let own = w.own();
    let mut wanted = flight();
    wanted["endTimeZone"] = json!("Mars/Base");
    let input = json!({"calendarId": own, "fields": wanted, "recurrenceRules": []});
    let answer = w.visit(Method::Post, "/events", &input);
    assert!(matches!(answer, Answer::Invalid(_)), "{answer:?}");
}
