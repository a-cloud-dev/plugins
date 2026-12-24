use crate::kit::{Office, go, refused, room_named, value};
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

fn planned(key: &str) -> Value {
    json!({
        "title": "Crane, tides; and more", "about": "Bring the plan", "people": [{"id": "ben", "name": "ben"}],
        "starts_at": "2027-03-01T08:00:00Z", "ends_at": "2027-03-01T09:00:00Z", "zone": "Europe/Berlin",
        "local_start": "2027-03-01T09:00:00", "local_end": "2027-03-01T10:00:00", "repeat": "",
        "key": key,
    })
}

#[test]
fn a_planned_meeting_stands_in_the_calendar_and_has_a_conversation() {
    let mut office = Office::with_calendar();
    let path = go(office.post("/meetings", planned("plan")));
    assert_eq!(go(office.post("/meetings", planned("plan"))), path);
    let coming = "/meetings?from=2027-02-28T00:00:00Z";
    let line = office.props(coming)["meetings"].clone();
    assert_eq!(line.as_array().map(Vec::len), Some(1));
    assert_eq!(line[0]["title"], "Crane, tides; and more");
    assert_eq!(line[0]["people"], json!(["ada", "ben"]));
    assert_eq!(
        format!("/c/{}", line[0]["room"].as_str().unwrap_or_default()),
        path
    );
    let code = line[0]["code"].as_str().expect("a code").to_owned();
    let props = office.props("/");
    assert_eq!(
        room_named(&props, "Crane, tides; and more")["kind"],
        "meeting"
    );
    office.be("cleo");
    let asked = office.post(
        "/join",
        json!({"code": format!("https://cloud.example/apps/chat/join/{code}")}),
    );
    assert_eq!(value(asked)["note"], "note.waiting");
    assert_eq!(office.status(&path), 404);
    office.be("ada");
    assert_eq!(office.props(&path)["head"]["wishes"][0]["person"], "cleo");
    let room = path.trim_start_matches("/c/").to_owned();
    office.be("ben");
    assert_eq!(office.props(coming)["meetings"][0]["code"], line[0]["code"]);
    assert_ne!(
        refused(&office.post(&format!("/c/{room}/cancel"), json!({}))),
        200
    );
    office.be("ada");
    assert_eq!(
        office.post(&format!("/c/{room}/cancel"), json!({})),
        Answer::Done
    );
    assert_eq!(office.props(coming)["meetings"], json!([]));
}

#[test]
fn a_meeting_is_refused_with_a_wrong_time_or_place() {
    let mut office = Office::with_calendar();
    let before = office.props("/calls")["frame"]["rooms"].clone();
    for (name, wrong) in [
        ("ends_at", "2027-03-01T08:00:00Z"),
        ("zone", "Europe/Berlin\r\nX:1"),
        ("local_start", "tomorrow"),
        ("repeat", "hourly"),
    ] {
        let mut wanted = planned(name);
        wanted[name] = json!(wrong);
        assert_eq!(refused(&office.post("/meetings", wanted)), 422, "{name}");
    }
    assert_eq!(office.props("/calls")["frame"]["rooms"], before);
    assert_eq!(
        refused(&office.post("/join", json!({"code": "abc-defg-hjk"}))),
        422
    );
}

#[test]
fn the_week_shows_the_meetings_around_its_day_and_no_others() {
    let mut office = Office::with_calendar();
    go(office.post("/meetings", planned("plan")));
    for (from, count) in [("2027-03-05", 1), ("2027-03-20", 0)] {
        let props = office.props(&format!("/meetings?from={from}T11:00:00Z"));
        let shown = props["meetings"].as_array().map(Vec::len);
        assert_eq!(shown, Some(count), "{from}");
    }
}

#[test]
fn only_a_meeting_with_a_date_is_called_off_and_only_by_who_planned_it() {
    let mut office = Office::with_calendar();
    let dated = go(office.post("/meetings", planned("plan")));
    let now = json!({"title": "Tides", "key": "now"});
    let undated = go(office.post("/meetings/now", now)).replace("/call/", "/c/");
    assert_eq!(office.props(&dated)["cancellable"], true);
    assert_eq!(office.props(&undated)["cancellable"], false);
    office.be("ben");
    assert_eq!(office.props(&dated)["cancellable"], false);
    office.be("ada");
    office.post(&format!("{dated}/cancel"), json!({}));
    assert_eq!(office.props(&dated)["cancellable"], false);
}

#[test]
fn a_time_somebody_only_keeps_free_says_no_more_than_that() {
    let mut office = Office::with_calendar();
    let props = office.props("/meetings?from=2027-06-01T06:00:00Z");
    let line = &props["meetings"][0];
    assert_eq!(line["busy"], true);
    assert_eq!(line["title"], "");
    assert_eq!(line["room"], Value::Null);
}

#[test]
fn without_a_calendar_nothing_is_planned_and_everything_else_goes_on() {
    let mut office = Office::start();
    let before = office.props("/meetings");
    assert_eq!(before["meetings"], Value::Null);
    assert_eq!(refused(&office.post("/meetings", planned("plan"))), 422);
    let after = office.props("/meetings");
    assert_eq!(after["frame"]["rooms"], before["frame"]["rooms"]);
    let now = json!({"title": "Tides", "key": "now"});
    assert!(go(office.post("/meetings/now", now)).starts_with("/call/"));
}

#[test]
fn meeting_now_opens_a_call_page() {
    let mut office = Office::start();
    let path = go(office.post("/meetings/now", json!({"title": "Tides", "key": "now"})));
    let props = office.props(&path);
    assert_eq!(props["room"]["kind"], "meeting");
    assert_eq!(props["call"], Value::Null);
}
