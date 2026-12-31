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
    assert_eq!(office.props(coming)["frame"]["calendar"], true);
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
    assert_eq!(office.props(&dated)["planned_by_me"], true);
    assert_eq!(office.props(&undated)["planned_by_me"], false);
    office.be("ben");
    assert_eq!(office.props(&dated)["planned_by_me"], false);
    office.be("ada");
    office.post(&format!("{dated}/cancel"), json!({}));
    assert_eq!(office.props(&dated)["planned_by_me"], false);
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
    assert_eq!(before["frame"]["calendar"], false);
    assert_eq!(refused(&office.post("/meetings", planned("plan"))), 422);
    let after = office.props("/meetings");
    assert_eq!(after["frame"]["rooms"], before["frame"]["rooms"]);
    let now = json!({"title": "Tides", "key": "now"});
    assert!(go(office.post("/meetings/now", now)).starts_with("/call/"));
}

#[test]
fn a_calendar_that_is_down_is_still_spoken_of() {
    let mut office = Office::start();
    office
        .app
        .stand_ins()
        .peer("calendar::between", |_: (String, i64, i64)| {
            Err::<Vec<chat::calendar::Dated>, _>(acloud::peer::Failure::Unavailable.into_error())
        });
    office
        .app
        .stand_ins()
        .peer("calendar::calendars", |(): ()| {
            Err::<Vec<String>, _>(acloud::peer::Failure::Unavailable.into_error())
        });
    let props = office.props("/meetings");
    assert_eq!(props["frame"]["calendar"], true);
    assert_eq!(props["meetings"], Value::Null);
}

#[test]
fn meeting_now_opens_a_call_page() {
    let mut office = Office::start();
    let path = go(office.post("/meetings/now", json!({"title": "Tides", "key": "now"})));
    let props = office.props(&path);
    assert_eq!(props["room"]["kind"], "meeting");
    assert_eq!(props["call"], Value::Null);
}

#[test]
fn a_planned_meeting_is_changed_with_its_conversation_and_only_where_wanted() {
    let mut office = Office::with_calendar();
    let path = go(office.post("/meetings", planned("plan")));
    let read = format!("{path}/meeting");
    let change = format!("{path}/meeting/change");
    let now = value(office.post(&read, json!({})));
    assert_eq!(now["about"], "Bring the plan");
    assert_eq!(now["local_start"], "2027-03-01T09:00:00");
    assert_eq!(now["people"], json!([{"id": "ben", "name": "ben"}]));
    assert_eq!(now["others"], json!(["dock@example.com"]));
    let wanted = json!({
        "title": "Crane at noon", "repeat": "weekly", "people": [{"id": "cleo", "name": "cleo"}],
        "when": {
            "starts_at": "2027-03-02T11:00:00Z", "ends_at": "2027-03-02T11:30:00Z", "zone": "Europe/Berlin",
            "local_start": "2027-03-02T12:00:00", "local_end": "2027-03-02T12:30:00",
        },
    });
    assert_eq!(office.post(&change, wanted), Answer::Done);
    let now = value(office.post(&read, json!({})));
    assert_eq!(now["title"], "Crane at noon");
    assert_eq!(now["about"], "Bring the plan");
    assert_eq!(now["repeat"], "weekly");
    assert_eq!(now["local_end"], "2027-03-02T12:30:00");
    assert_eq!(now["people"], json!([{"id": "cleo", "name": "cleo"}]));
    assert_eq!(
        room_named(&office.props("/"), "Crane at noon")["kind"],
        "meeting"
    );
    assert_eq!(office.be("ben").status(&path), 404);
    let theirs = office.be("cleo").props("/");
    assert_eq!(room_named(&theirs, "Crane at noon")["kind"], "meeting");
}

#[test]
fn who_is_switched_off_stays_invited_when_the_guests_change() {
    let mut office = Office::with_calendar();
    let path = go(office.post("/meetings", planned("plan")));
    let account = office.app.stand_ins().people.clone();
    office
        .app
        .stand_ins()
        .people
        .retain(|party| party.id != "ben");
    let read = value(office.post(&format!("{path}/meeting"), json!({})));
    assert_eq!(read["people"], json!([]));
    let wanted = json!({"people": [{"id": "cleo", "name": "cleo"}]});
    assert_eq!(
        office.post(&format!("{path}/meeting/change"), wanted),
        Answer::Done
    );
    office.app.stand_ins().people = account;
    let read = value(office.post(&format!("{path}/meeting"), json!({})));
    let invited = read["people"].as_array().map(Vec::len);
    assert_eq!(invited, Some(2));
    assert_eq!(office.be("ben").status(&path), 200);
    assert_eq!(office.be("cleo").status(&path), 200);
}

#[test]
fn only_who_planned_a_meeting_changes_it_and_never_to_a_wrong_time() {
    let mut office = Office::with_calendar();
    let path = go(office.post("/meetings", planned("plan")));
    let read = format!("{path}/meeting");
    let change = format!("{path}/meeting/change");
    let time = json!({"when": {
        "starts_at": "2027-03-02T11:00:00Z", "ends_at": "2027-03-02T11:00:00Z", "zone": "Europe/Berlin",
        "local_start": "2027-03-02T12:00:00", "local_end": "2027-03-02T12:00:00",
    }});
    for wrong in [time, json!({"title": " "}), json!({"repeat": "hourly"})] {
        assert_eq!(refused(&office.post(&change, wrong)), 422);
    }
    office.be("ben");
    assert_eq!(refused(&office.post(&read, json!({}))), 403);
    let mine = json!({"title": "Mine"});
    assert_eq!(refused(&office.post(&change, mine)), 403);
    office.be("ada");
    let now = value(office.post(&read, json!({})));
    assert_eq!(now["title"], "Crane, tides; and more");
    office.post(&format!("{path}/cancel"), json!({}));
    assert_eq!(refused(&office.post(&read, json!({}))), 403);
}

#[test]
fn the_form_knows_who_is_free() {
    let mut office = Office::with_calendar();
    go(office.post("/meetings", planned("free")));
    let asked = json!({
        "people": ["ben", "ada", "cleo"], "start": "2027-03-01T00:00:00Z", "end": "2027-03-02T00:00:00Z",
    });
    let found = value(office.post("/meetings/free", asked.clone()));
    let people: Vec<&Value> = found
        .as_array()
        .into_iter()
        .flatten()
        .map(|line| &line["person"])
        .collect();
    assert_eq!(people, ["ada", "ben", "cleo"]);
    assert_eq!(found[0]["taken"][0]["maybe"], false);
    assert_eq!(found[1]["taken"][0]["maybe"], true);
    assert_eq!(found[2]["known"], false);
    let mut long = asked.clone();
    long["end"] = json!("2027-04-01T00:00:00Z");
    assert_eq!(refused(&office.post("/meetings/free", long)), 422);
    let mut bare = Office::start();
    assert_eq!(value(bare.post("/meetings/free", asked)), Value::Null);
}
