use crate::common::*;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

const RICH: &str = "<b>Agenda</b><ul><li>Budget; plans, dates</li></ul>";

fn written(w: &mut World) -> Value {
    let own = w.own();
    let mut event = fields("Team meeting", "2027-03-02T09:00:00");
    event["description"] = json!("Agenda\n• Budget; plans, dates");
    event["richDescription"] = json!(RICH);
    event["alerts"] = json!([{"minutesBefore": 10}]);
    w.create(&own, event, json!([]))
}

#[test]
fn a_formatted_text_is_kept_until_the_plain_one_is_rewritten() {
    let mut w = World::new();
    let made = written(&mut w);
    assert_eq!(made["richDescription"], RICH);

    let moved = w.change(&made, "all", None, json!({"title": "Planning"}));
    let moved = &moved["changes"][0]["after"];
    assert_eq!(moved["richDescription"], RICH);

    let plain = w.change(moved, "all", None, json!({"description": "Nothing"}));
    let plain = &plain["changes"][0]["after"];
    assert_eq!(plain["description"], "Nothing");
    assert_eq!(plain["richDescription"], Value::Null);
}

#[test]
fn an_all_day_event_reminds_in_the_morning_of_its_day() {
    let mut w = World::new();
    let own = w.own();
    let mut event = fields("Holiday", "2027-03-02T00:00:00");
    event["showWithoutTime"] = json!(true);
    event["timeZone"] = Value::Null;
    event["duration"] = json!("P1D");
    event["alerts"] = json!([{"minutesBefore": -540}, {"minutesBefore": 900}]);
    let made = w.create(&own, event, json!([]));
    assert_eq!(
        made["alerts"],
        json!([{"minutesBefore": -540}, {"minutesBefore": 900}])
    );
}

#[test]
fn settings_are_kept_and_wrong_ones_refused() {
    let mut w = World::new();
    let own = w.own();
    let held = w.page("/")["settings"].clone();
    let mut wanted = held.clone();
    wanted["reminders"] = json!({own.as_str(): {"timed": [10, 60], "allDay": [-540]}});
    wanted["work"] = json!([
        {"day": 1, "start": 480, "end": 720}, {"day": 1, "start": 780, "end": 1020}
    ]);
    wanted["clocks"] = json!(["Asia/Tokyo"]);
    wanted["eventMinutes"] = json!(30);
    wanted["clock"] = json!("24");
    assert_eq!(w.call(Method::Put, "/settings", &wanted), wanted);
    assert_eq!(w.page("/")["settings"], wanted);

    for (key, value) in [
        ("clocks", json!(["Mars/Base"])),
        ("eventMinutes", json!(7)),
        ("clock", json!("13")),
        ("defaultReminder", json!(-2000)),
        (
            "work",
            json!([{"day": 1, "start": 480, "end": 800}, {"day": 1, "start": 780, "end": 900}]),
        ),
        ("work", json!([{"day": 8, "start": 480, "end": 800}])),
    ] {
        let mut wrong = held.clone();
        wrong[key] = value;
        let answer = w.visit(Method::Put, "/settings", &wrong);
        assert!(matches!(answer, Answer::Invalid(_)), "{key}: {answer:?}");
    }
}
