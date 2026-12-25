use std::fmt::Write;

use crate::common::*;
use acloud::db;
use acloud::http::Method;
use acloud::pages::{Answer, FileSource};
use acloud::serde_json::{Value, json};

const MARCH: i64 = 1_803_859_200;
const APRIL: i64 = 1_806_537_600;
const NINE: i64 = 1_803_978_000;
const HOUR: i64 = 3_600;
const MANY: usize = 450;

fn made(w: &mut World, name: &str) -> String {
    let wanted = json!({"name": name, "color": "#33691e"});
    let made = w.call(Method::Post, "/calendars", &wanted);
    made["id"].as_str().unwrap().to_owned()
}

fn names(w: &mut World) -> Vec<String> {
    let all = w.read("/calendars");
    let names = all.as_array().unwrap().iter();
    names
        .map(|one| one["name"].as_str().unwrap().to_owned())
        .collect()
}

fn moving(event: &Value, calendar: &str) -> Value {
    json!({
        "calendarId": event["calendarId"], "uid": event["uid"], "scope": "all",
        "recurrenceId": null, "patch": {}, "recurrenceRules": null, "moveTo": calendar,
        "expectedSequence": event["sequence"]
    })
}

fn gone(event: &Value) -> Value {
    json!({
        "calendarId": event["calendarId"], "uid": event["uid"], "scope": "all",
        "recurrenceId": null, "expectedSequence": event["sequence"]
    })
}

fn many() -> String {
    let mut text = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\n".to_owned();
    for number in 0..MANY {
        let (day, hour) = (1 + number % 28, number % 24);
        write!(text, "BEGIN:VEVENT\r\nUID:n{number}\r\nDTSTAMP:20270101T000000Z\r\nDTSTART:202703{day:02}T{hour:02}0000Z\r\nDTEND:202703{day:02}T{hour:02}3000Z\r\nSUMMARY:Number {number}\r\nEND:VEVENT\r\n").unwrap();
    }
    text.push_str("END:VCALENDAR\r\n");
    text
}

fn exported(w: &mut World, calendar: &str) -> String {
    let address = format!("/calendars/{calendar}/export");
    let Answer::Page(screen) = w.visit(Method::Get, &address, &json!({})) else {
        panic!("not a page");
    };
    let FileSource::Blob(id) = &screen.files[0].source else {
        panic!("not a blob");
    };
    let stand_ins = w.app.stand_ins();
    let (bytes, _) = stand_ins.blob(id).unwrap();
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn everybody_has_a_calendar_from_the_start() {
    let mut w = World::new();
    let own = w.own();
    w.act(BEN);
    assert_ne!(w.own(), own);
}

#[test]
fn a_calendar_is_made_named_anew_and_deleted_with_its_events() {
    let mut w = World::new();
    let club = made(&mut w, "Club");
    w.create(&club, fields("Match", "2027-03-02T09:00:00"), json!([]));
    let address = format!("/calendars/{club}");

    let wanted = json!({"name": "Football", "color": "#33691e"});
    w.call(Method::Put, &address, &wanted);
    assert!(names(&mut w).contains(&"Football".to_owned()));

    w.call(Method::Delete, &address, &json!({}));
    assert_eq!(names(&mut w).len(), 1);
    assert!(w.events(MARCH, APRIL).is_empty());
}

#[test]
fn a_full_month_is_read_and_exported_whole() {
    let mut w = World::new();
    let own = w.own();
    let import = format!("/calendars/{own}/import");
    let done = w.call(Method::Post, &import, &json!({"text": many()}));
    assert_eq!(done["added"], MANY);

    let mut seen = Vec::new();
    let mut address = format!("/events?from={MARCH}&to={APRIL}");
    loop {
        let page = w.read(&address);
        let events = page["events"].as_array().unwrap().iter();
        seen.extend(events.map(|one| one["uid"].as_str().unwrap().to_owned()));
        let Some(next) = page["next"].as_str() else {
            break;
        };
        address = format!("/events?from={MARCH}&to={APRIL}&after={next}");
    }
    seen.sort();
    seen.dedup();

    assert_eq!(seen.len(), MANY);
    let text = exported(&mut w, &own);
    assert_eq!(text.matches("BEGIN:VEVENT").count(), MANY);
}

#[test]
fn only_events_that_touch_the_span_are_read() {
    let mut w = World::new();
    let own = w.own();
    let mut meeting = fields("Review", "2027-03-02T09:00:00");
    meeting["timeZone"] = json!("UTC");
    w.create(&own, meeting, json!([]));

    assert_eq!(w.events(NINE + HOUR / 2, NINE + 2 * HOUR).len(), 1);
    assert!(w.events(NINE + HOUR, NINE + 2 * HOUR).is_empty());
    assert!(w.events(NINE - HOUR, NINE).is_empty());
}

#[test]
fn two_people_who_change_one_event_do_not_lose_the_first_change() {
    let mut w = World::new();
    let own = w.own();
    let plan = w.create(&own, fields("Plan", "2027-03-02T09:00:00"), json!([]));
    w.share(&own, "edit");
    w.act(BEN);
    w.change(&plan, "all", None, json!({"title": "Plan of Ben"}));
    w.act(ANNA);

    let late = w.change(&plan, "all", None, json!({"title": "Plan of Anna"}));
    let deleted = w.call(Method::Post, "/events/delete", &gone(&plan));

    assert_eq!(
        (&late["status"], &deleted["status"]),
        (&json!("stale"), &json!("stale"))
    );
    assert_eq!(w.events(MARCH, APRIL)[0]["title"], "Plan of Ben");
}

#[test]
fn an_event_moves_only_into_a_calendar_one_may_change() {
    let mut w = World::new();
    let club = made(&mut w, "Club");
    w.share(&club, "view");
    w.act(BEN);
    let home = w.own();
    let trip = w.create(&home, fields("Trip", "2027-03-02T09:00:00"), json!([]));

    let mut wanted = moving(&trip, &club);
    wanted["patch"] = json!({"title": "Journey"});
    assert!(w.refused(Method::Put, "/events", &wanted));
    let kept = w.events(MARCH, APRIL)[0].clone();
    assert_eq!(
        (&kept["calendarId"], &kept["title"]),
        (&json!(home), &json!("Trip"))
    );

    w.act(ANNA);
    w.share(&club, "edit");
    w.act(BEN);
    let moved = w.call(Method::Put, "/events", &wanted);
    assert_eq!(w.events(MARCH, APRIL).len(), 1);
    w.act(ANNA);
    assert_eq!(w.events(MARCH, APRIL)[0]["title"], "Journey");

    w.act(BEN);
    assert!(matches!(w.undo(&moved), Answer::Data(_)));
    assert_eq!(w.events(MARCH, APRIL)[0]["calendarId"], home);
    w.act(ANNA);
    assert!(w.events(MARCH, APRIL).is_empty());
}

#[test]
fn whoever_leaves_a_shared_calendar_takes_nothing_from_its_owner() {
    let mut w = World::new();
    let own = w.own();
    w.create(&own, fields("Plan", "2027-03-02T09:00:00"), json!([]));
    w.share(&own, "edit");
    w.act(BEN);
    assert_eq!(w.events(MARCH, APRIL).len(), 1);

    w.call(Method::Post, &format!("/calendars/{own}/leave"), &json!({}));

    assert!(w.events(MARCH, APRIL).is_empty());
    assert_eq!(names(&mut w).len(), 1);
    w.act(ANNA);
    assert_eq!(w.events(MARCH, APRIL).len(), 1);
}

#[test]
fn titles_are_found_in_every_calendar_one_may_read() {
    let mut w = World::new();
    let own = w.own();
    let club = made(&mut w, "Club");
    w.create(&own, fields("Dentist", "2027-03-02T09:00:00"), json!([]));
    w.create(
        &club,
        fields("Dental team", "2027-03-03T09:00:00"),
        json!([]),
    );
    w.share(&club, "view");
    assert_eq!(w.read("/search?q=dent").as_array().unwrap().len(), 2);

    w.act(BEN);
    let found = w.read("/search?q=dent");

    assert_eq!(found.as_array().unwrap().len(), 1);
    assert_eq!(found[0]["title"], "Dental team");
}

fn found(w: &mut World, words: &str) -> Vec<String> {
    let address = format!("/search?q={}", words.replace(' ', "%20"));
    let hits = w.read(&address);
    let hits = hits.as_array().unwrap().iter();
    let mut titles: Vec<String> = hits
        .map(|one| one["title"].as_str().unwrap().to_owned())
        .collect();
    titles.sort_unstable();
    titles
}

#[test]
fn events_are_found_by_place_text_guest_and_one_changed_date() {
    let mut w = World::new();
    let own = w.own();
    let mut told = with_guests(&mut w, "Planning", &["cara@outside.example"]);
    told["location"] = json!("Caf\u{e9} Harbour");
    told["description"] = json!("Bring the drawings\nof the lamps");
    w.create(&own, told, json!([]));
    let series = w.create(&own, fields("Standup", "2027-03-01T09:00:00"), daily(5));
    let demo = json!({"title": "Demo", "location": "Attic"});
    w.change(&series, "this", Some("2027-03-03T09:00:00"), demo);

    for words in [
        "cafe",
        "lamps",
        "harbour plan",
        "CARA@outside",
        "drawings cafe",
    ] {
        assert_eq!(found(&mut w, words), ["Planning"], "{words}");
    }
    assert_eq!(found(&mut w, "attic"), ["Standup"]);
    for words in ["cafe demo", "mailto", "needs-action", "2027"] {
        assert!(found(&mut w, words).is_empty(), "{words}");
    }
}

#[test]
fn events_from_before_are_read_once_more_for_the_search() {
    let mut w = World::new();
    let own = w.own();
    let mut told = fields("Planning", "2027-03-02T09:00:00");
    told["location"] = json!("Harbour");
    let made = w.create(&own, told, json!([]));
    w.app
        .run(|| db::statement(r#"UPDATE "event" SET "words" = '', "reading" = 0"#).execute())
        .unwrap();
    assert_eq!(found(&mut w, "planning"), ["Planning"]);
    assert!(found(&mut w, "harbour").is_empty());

    w.app.run_job("read_again", "").unwrap();
    assert_eq!(found(&mut w, "harbour"), ["Planning"]);
    assert_eq!(w.events(MARCH, APRIL)[0]["updated"], made["updated"]);
}

#[test]
fn the_free_times_of_somebody_tell_when_and_not_what() {
    let mut w = World::new();
    w.taken(BEN.0, NINE, NINE + HOUR);
    w.act(BEN);
    let theirs = w.own();
    w.share_with(ANNA.0, &theirs, "busy");
    w.act(ANNA);

    let asked = format!("/busy?people=ben&from={MARCH}&to={APRIL}");
    let found = w.read(&asked)[0].clone();

    assert_eq!(
        (&found["id"], &found["visible"]),
        (&json!("ben"), &json!(true))
    );
    let span = &found["intervals"][0];
    assert_eq!(span["startMs"], NINE * 1000);
    assert_eq!(span["endMs"], (NINE + HOUR) * 1000);
    assert_eq!(span.as_object().unwrap().len(), 3);
}
