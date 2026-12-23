#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use acloud::http::Method;
use acloud::serde_json::{Value, json};
use common::*;

fn standup(w: &mut World) -> Value {
    let own = w.own();
    w.create(&own, fields("Standup", "2027-03-01T09:00:00"), daily(10))
}

fn with_exceptions(w: &mut World) -> Value {
    let made = standup(w);
    let moved = w.change(
        &made,
        "this",
        Some("2027-03-03T09:00:00"),
        json!({"start": "2027-03-03T15:00:00"}),
    );
    let named = w.change(
        &moved["changes"][0]["after"],
        "this",
        Some("2027-03-04T09:00:00"),
        json!({"title": "Demo"}),
    );
    let series = &named["changes"][0]["after"];
    let gone = w.call(
        Method::Post,
        "/events/delete",
        &json!({
            "calendarId": series["calendarId"], "uid": series["uid"], "scope": "this",
            "recurrenceId": "2027-03-05T09:00:00", "expectedSequence": series["sequence"]
        }),
    );
    gone["changes"][0]["after"].clone()
}

#[test]
fn exceptions_follow_a_series_that_moves() {
    let mut w = World::new();
    let series = with_exceptions(&mut w);

    let saved = w.change(
        &series,
        "all",
        Some("2027-03-02T09:00:00"),
        json!({"start": "2027-03-02T10:30:00", "title": "Round"}),
    );

    let after = &saved["changes"][0]["after"];
    assert_eq!(after["start"], "2027-03-01T10:30:00");
    assert_eq!(after["title"], "Round");
    assert_eq!(
        after["recurrenceOverrides"],
        json!({
            "2027-03-03T10:30:00": {"start": "2027-03-03T15:00:00"},
            "2027-03-04T10:30:00": {"title": "Demo"},
            "2027-03-05T10:30:00": {"excluded": true}
        })
    );
}

#[test]
fn the_rest_of_a_series_takes_its_exceptions_along() {
    let mut w = World::new();
    let series = with_exceptions(&mut w);

    let saved = w.change(
        &series,
        "following",
        Some("2027-03-04T09:00:00"),
        json!({"start": "2027-03-04T11:00:00"}),
    );

    let changes = saved["changes"].as_array().unwrap();
    let head = &changes[0]["after"];
    let tail = &changes[1]["after"];
    assert_eq!(
        head["recurrenceOverrides"],
        json!({"2027-03-03T09:00:00": {"start": "2027-03-03T15:00:00"}})
    );
    assert_eq!(
        tail["recurrenceOverrides"],
        json!({"2027-03-04T11:00:00": {"title": "Demo"}, "2027-03-05T11:00:00": {"excluded": true}})
    );
    assert_eq!(tail["recurrenceRules"][0]["count"], 7);
}

#[test]
fn a_new_rule_counts_from_where_it_starts_and_clears_exceptions() {
    let mut w = World::new();
    let series = with_exceptions(&mut w);
    let rule = json!([{"frequency": "weekly", "byDay": [{"day": "th"}], "count": 4}]);

    let saved = w.repeat(
        &series,
        "following",
        "2027-03-04T09:00:00",
        (json!({"start": "2027-03-04T09:00:00"}), rule),
    );

    let tail = &saved["changes"][1]["after"];
    assert_eq!(tail["recurrenceRules"][0]["count"], 4);
    assert_eq!(tail["recurrenceRules"][0]["byDay"], json!([{"day": "th"}]));
    assert_eq!(tail["recurrenceOverrides"], json!({}));
}

#[test]
fn a_series_becomes_a_single_event_again() {
    let mut w = World::new();
    let series = with_exceptions(&mut w);

    let saved = w.repeat(
        &series,
        "all",
        "2027-03-03T09:00:00",
        (json!({}), json!([])),
    );

    let after = &saved["changes"][0]["after"];
    assert_eq!(after["start"], "2027-03-01T09:00:00");
    assert_eq!(after["recurrenceRules"], json!([]));
    assert_eq!(after["recurrenceOverrides"], json!({}));
}

#[test]
fn a_series_changes_its_zone_with_its_exceptions() {
    let mut w = World::new();
    let series = with_exceptions(&mut w);

    let saved = w.change(
        &series,
        "all",
        Some("2027-03-02T09:00:00"),
        json!({"start": "2027-03-02T09:00:00", "timeZone": "America/New_York", "duration": "PT1H", "showWithoutTime": false}),
    );

    let after = &saved["changes"][0]["after"];
    assert_eq!(after["timeZone"], "America/New_York");
    let overrides = after["recurrenceOverrides"].as_object().unwrap();
    assert_eq!(overrides["2027-03-04T09:00:00"], json!({"title": "Demo"}));
    assert_eq!(overrides["2027-03-05T09:00:00"], json!({"excluded": true}));
}
