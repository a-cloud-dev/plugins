use crate::common::*;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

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

#[test]
fn a_year_counts_series_single_dates_of_a_series_and_nothing_private() {
    let mut w = World::new();
    let own = w.own();
    let day = |uid: &str, at: &str, more: &str| {
        format!(
            "BEGIN:VEVENT\r\nUID:{uid}\r\nDTSTAMP:20270101T000000Z\r\nDTSTART:{at}T090000Z\r\nDTEND:{at}T100000Z\r\nSUMMARY:{uid}\r\n{more}END:VEVENT\r\n"
        )
    };
    let text = [
        day("weekly", "20270302", "RRULE:FREQ=WEEKLY;COUNT=2\r\n"),
        day("parts", "20270303", "RECURRENCE-ID:20270303T080000Z\r\n"),
        day("parts", "20270305", "RECURRENCE-ID:20270305T080000Z\r\n"),
        day("secret", "20270302", "CLASS:PRIVATE\r\n"),
    ]
    .concat();
    let text = format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n{text}END:VCALENDAR\r\n");
    let import = format!("/calendars/{own}/import");
    assert_eq!(
        w.call(Method::Post, &import, &json!({"text": text}))["added"],
        3
    );
    let asked = format!("/days?from={MARCH}&to={APRIL}&zone=UTC");

    let mine = w.read(&asked)["calendars"][&own].clone();

    assert_eq!(
        mine,
        json!({"20879": 2, "20880": 1, "20882": 1, "20886": 1})
    );
    w.share(&own, "view");
    w.act(BEN);
    let theirs = w.read(&asked)["calendars"][&own].clone();
    assert_eq!(
        theirs,
        json!({"20879": 1, "20880": 1, "20882": 1, "20886": 1})
    );
}

#[test]
fn a_year_with_many_series_comes_in_pages_that_count_everything_once() {
    let mut w = World::new();
    let own = w.own();
    let event = |index: usize| {
        let rule = if index < 230 {
            "RRULE:FREQ=WEEKLY\r\n"
        } else {
            ""
        };
        format!(
            "BEGIN:VEVENT\r\nUID:y{index}\r\nDTSTAMP:20270101T000000Z\r\nDTSTART:20270302T090000Z\r\n{rule}END:VEVENT\r\n"
        )
    };
    let text: String = (0..235).map(event).collect();
    let text = format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n{text}END:VCALENDAR\r\n");
    w.call(
        Method::Post,
        &format!("/calendars/{own}/import"),
        &json!({"text": text}),
    );
    let asked = format!("/days?from={MARCH}&to={APRIL}&zone=UTC");
    let first = w.read(&asked);
    let after = first["next"].as_str().unwrap();
    let second = w.read(&format!("{asked}&after={after}"));
    assert_eq!(second["next"], Value::Null);
    let of = |page: &Value, day: &str| page["calendars"][&own][day].as_u64().unwrap();
    assert_eq!(of(&first, "20879") + of(&second, "20879"), 235);
    assert_eq!(of(&first, "20886") + of(&second, "20886"), 230);
}

#[test]
fn a_series_moves_to_another_calendar_with_a_new_time_for_the_dates_that_are_meant() {
    for scope in ["this", "following", "all"] {
        let mut w = World::new();
        let own = w.own();
        let new = json!({"name": "Travel", "color": "#33691e"});
        let travel = w.call(Method::Post, "/calendars", &new)["id"].clone();
        let made = w.create(&own, fields("Tide", "2027-03-01T09:00:00"), daily(3));
        let input = json!({
            "calendarId": own, "uid": made["uid"], "scope": scope,
            "recurrenceId": "2027-03-02T09:00:00", "patch": {"start": "2027-03-02T10:30:00"},
            "recurrenceRules": null, "moveTo": travel, "expectedSequence": made["sequence"]
        });

        let done = w.call(Method::Put, "/events", &input);

        let found = w.events(MARCH, APRIL);
        assert!(found.iter().all(|one| one["calendarId"] == travel));
        let starts: Vec<&str> = found
            .iter()
            .filter_map(|one| one["start"].as_str())
            .collect();
        let own_day = &found[0]["recurrenceOverrides"]["2027-03-02T09:00:00"]["start"];
        match scope {
            "this" => assert_eq!(*own_day, "2027-03-02T10:30:00"),
            "following" => {
                assert_eq!(starts.len(), 2);
                assert!(starts.contains(&"2027-03-01T09:00:00"));
                assert!(starts.contains(&"2027-03-02T10:30:00"));
            }
            _ => assert_eq!(starts, ["2027-03-01T10:30:00"]),
        }
        assert!(matches!(w.undo(&done), Answer::Data(_)));
        let back = w.events(MARCH, APRIL);
        assert_eq!(
            (back.len(), &back[0]["calendarId"]),
            (1, &made["calendarId"])
        );
        assert_eq!(back[0]["start"], "2027-03-01T09:00:00");
    }
}
