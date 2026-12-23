#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use common::*;

const MARCH: i64 = 1_803_859_200;
const APRIL: i64 = 1_806_537_600;

#[test]
fn an_event_is_created_moved_and_put_back() {
    let mut w = World::new();
    let own = w.own();
    let made = w.create(&own, fields("Review", "2027-03-02T09:00:00"), json!([]));
    assert_eq!(made["title"], "Review");
    assert_eq!(made["timeZone"], "Europe/Berlin");

    let moved = w.change(&made, "all", None, json!({"start": "2027-03-03T14:30:00"}));
    assert_eq!(moved["status"], "done");
    assert_eq!(w.events(MARCH, APRIL)[0]["start"], "2027-03-03T14:30:00");

    assert!(matches!(w.undo(&moved), Answer::Data(_)));
    assert_eq!(w.events(MARCH, APRIL)[0]["start"], "2027-03-02T09:00:00");
}

#[test]
fn a_change_of_an_old_state_is_not_saved() {
    let mut w = World::new();
    let own = w.own();
    let made = w.create(&own, fields("Review", "2027-03-02T09:00:00"), json!([]));
    w.change(&made, "all", None, json!({"start": "2027-03-03T09:00:00"}));

    let late = w.change(&made, "all", None, json!({"start": "2027-03-04T09:00:00"}));

    assert_eq!(late["status"], "stale");
    assert_eq!(w.events(MARCH, APRIL)[0]["start"], "2027-03-03T09:00:00");
}

#[test]
fn one_day_of_a_series_is_moved_and_the_rest_is_split_off() {
    let mut w = World::new();
    let own = w.own();
    let made = w.create(&own, fields("Standup", "2027-03-01T09:00:00"), daily(10));

    let one = w.change(
        &made,
        "this",
        Some("2027-03-03T09:00:00"),
        json!({"start": "2027-03-03T11:00:00"}),
    );
    let series = &one["changes"][0]["after"];
    let own_day = &series["recurrenceOverrides"]["2027-03-03T09:00:00"];
    assert_eq!(own_day["start"], "2027-03-03T11:00:00");

    let split = w.change(
        series,
        "following",
        Some("2027-03-06T09:00:00"),
        json!({"title": "Sync"}),
    );
    assert_eq!(split["changes"].as_array().unwrap().len(), 2);
    let mut titles: Vec<String> = w
        .events(MARCH, APRIL)
        .iter()
        .map(|event| event["title"].as_str().unwrap().to_owned())
        .collect();
    titles.sort();
    assert_eq!(titles, ["Standup", "Sync"]);

    assert!(matches!(w.undo(&split), Answer::Data(_)));
    assert_eq!(w.events(MARCH, APRIL).len(), 1);
}

#[test]
fn a_series_gets_another_rule_with_an_end() {
    let mut w = World::new();
    let own = w.own();
    let made = w.create(&own, fields("Standup", "2027-03-01T09:00:00"), daily(10));
    let input = json!({
        "calendarId": own, "uid": made["uid"], "scope": "all",
        "recurrenceId": "2027-03-03T09:00:00", "patch": {"title": "Standup"},
        "recurrenceRules": [{"frequency": "weekly", "byDay": [{"day": "mo"}, {"day": "th"}], "until": "2027-03-12T23:59:59"}],
        "moveTo": null, "expectedSequence": made["sequence"]
    });

    let saved = w.call(Method::Put, "/events", &input);

    let series = &saved["changes"][0]["after"];
    assert_eq!(series["start"], "2027-03-01T09:00:00");
    let rule = &series["recurrenceRules"][0];
    assert_eq!(rule["byDay"], json!([{"day": "mo"}, {"day": "th"}]));
    assert_eq!(rule["until"], "2027-03-12T23:59:59");
    assert!(
        rule.get("count")
            .is_none_or(acloud::serde_json::Value::is_null)
    );
}

#[test]
fn a_deleted_event_comes_back_with_undo() {
    let mut w = World::new();
    let own = w.own();
    let made = w.create(&own, fields("Review", "2027-03-02T09:00:00"), json!([]));
    let gone = json!({
        "calendarId": own, "uid": made["uid"], "scope": "all", "recurrenceId": null,
        "expectedSequence": made["sequence"]
    });

    let deleted = w.call(Method::Post, "/events/delete", &gone);
    assert!(w.events(MARCH, APRIL).is_empty());
    assert!(matches!(w.undo(&deleted), Answer::Data(_)));

    assert_eq!(w.events(MARCH, APRIL)[0]["title"], "Review");
}

#[test]
fn an_event_moves_to_another_calendar() {
    let mut w = World::new();
    let own = w.own();
    let other = w.call(
        Method::Post,
        "/calendars",
        &json!({"name": "Travel", "color": "#33691e"}),
    );
    let made = w.create(&own, fields("Flight", "2027-03-02T09:00:00"), json!([]));

    let input = json!({
        "calendarId": own, "uid": made["uid"], "scope": "all", "recurrenceId": null,
        "patch": {}, "recurrenceRules": null, "moveTo": other["id"],
        "expectedSequence": made["sequence"]
    });
    w.call(Method::Put, "/events", &input);

    let found = w.events(MARCH, APRIL);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["calendarId"], other["id"]);
}

#[test]
fn an_event_found_by_its_title() {
    let mut w = World::new();
    let own = w.own();
    w.create(&own, fields("Dentist", "2027-03-02T09:00:00"), json!([]));
    let found = w.read("/search?q=dent");
    assert_eq!(found[0]["title"], "Dentist");
}

#[test]
fn a_year_is_counted_by_local_day_and_calendar() {
    let mut w = World::new();
    let own = w.own();
    let at = |title, start, change: Value| {
        let mut all = fields(title, start);
        all.as_object_mut()
            .unwrap()
            .extend(change.as_object().unwrap().clone());
        all
    };
    let utc = json!({"timeZone": "UTC"});
    let whole = json!({"timeZone": null, "duration": "P1D", "showWithoutTime": true});
    w.create(
        &own,
        at("Late", "2027-03-02T23:30:00", utc.clone()),
        json!([]),
    );
    w.create(&own, at("Early", "2027-03-03T00:15:00", utc), json!([]));
    w.create(&own, at("Trip", "2027-03-04T00:00:00", whole), json!([]));

    let mut counted = |zone: &str| {
        let found = w.read(&format!("/days?from={MARCH}&to={APRIL}&zone={zone}"));
        found["calendars"][&own].clone()
    };

    assert_eq!(counted("UTC"), json!({"20879": 1, "20880": 2, "20881": 1}));
    assert_eq!(counted("America/New_York"), json!({"20879": 2, "20881": 1}));
}

#[test]
fn an_unknown_zone_or_a_longer_span_is_not_counted() {
    let mut w = World::new();
    for asked in [
        format!("from={MARCH}&to={APRIL}&zone=Mars/Base"),
        format!("from=0&to={APRIL}&zone=UTC"),
    ] {
        let answer = w.visit(Method::Get, &format!("/days?{asked}"), &json!({}));
        assert!(!matches!(answer, Answer::Data(_)), "{answer:?}");
    }
}
