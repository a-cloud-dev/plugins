use crate::kit::{Office, refused, value};
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

fn go(answer: Answer) -> String {
    value(answer)["go"].as_str().expect("a path").to_owned()
}

fn room_named(props: &Value, name: &str) -> Value {
    let rooms = props["frame"]["rooms"].as_array().expect("rooms");
    let found = rooms.iter().find(|room| room["name"] == name);
    found.cloned().unwrap_or(Value::Null)
}

fn team(office: &mut Office) -> (String, String) {
    let key = office.key();
    let path = go(office.post(
        "/teams",
        json!({"name": "Harbour", "about": "", "general": "General", "people": [{"id": "ben", "name": "ben"}], "key": key}),
    ));
    let props = office.props("/teams");
    let id = props["frame"]["teams"][0]["id"].to_string();
    (path, id)
}

#[test]
fn a_team_has_a_general_channel_that_everybody_in_it_enters_at_once() {
    let mut office = Office::start();
    let (path, id) = team(&mut office);
    office.be("ben");
    let props = office.props("/teams");
    assert_eq!(props["frame"]["teams"][0]["name"], "Harbour");
    assert_eq!(room_named(&props, "general")["invited"], false);
    assert_eq!(office.props(&path)["head"]["can_send"], true);
    office.be("cleo");
    assert_eq!(office.props("/teams")["frame"]["teams"], json!([]));
    assert_eq!(office.status(&format!("/teams/{id}")), 404);
    assert_eq!(office.status(&path), 404);
}

#[test]
fn a_channel_of_a_team_is_for_all_or_only_for_those_who_were_chosen() {
    let mut office = Office::start();
    let (_, id) = team(&mut office);
    let id: i64 = id.parse().expect("a number");
    for (name, listed) in [("tides", true), ("wages", false)] {
        let key = office.key();
        let wanted = json!({"name": name, "topic": "", "people": [], "listed": listed, "team": id, "key": key});
        go(office.post("/channels", wanted));
    }
    office.be("ben");
    let props = office.props("/teams");
    assert_eq!(room_named(&props, "tides")["team"], id);
    assert_eq!(room_named(&props, "wages"), Value::Null);
    office.be("cleo");
    let key = office.key();
    let wanted =
        json!({"name": "in", "topic": "", "people": [], "listed": true, "team": id, "key": key});
    assert_eq!(refused(&office.post("/channels", wanted)), 404);
    let listed = office.props("/channels")["listed"].clone();
    assert_eq!(listed, json!([]));
}

#[test]
fn only_owners_change_a_team_and_who_is_removed_loses_its_channels() {
    let mut office = Office::start();
    let (path, id) = team(&mut office);
    let at = format!("/teams/{id}");
    office.be("ben");
    let cleo = json!({"people": [{"id": "cleo", "name": "cleo"}]});
    assert_eq!(
        refused(&office.post(&format!("{at}/people"), cleo.clone())),
        403
    );
    assert_eq!(
        refused(&office.post(&at, json!({"name": "Mine", "about": ""}))),
        403
    );
    assert_eq!(refused(&office.delete(&at)), 403);
    office.props(&path);
    office.be("ada");
    value(office.post(&format!("{at}/people"), cleo));
    office.be("cleo");
    office.props(&path);
    office.be("ada");
    let note = value(office.post(&format!("{at}/remove"), json!({"person": "cleo"})));
    assert_eq!(note["note"], Value::Null);
    office.be("cleo");
    assert_eq!(office.status(&path), 404);
    office.be("ada");
    let leave = office.post(&format!("{at}/leave"), json!({}));
    assert_ne!(refused(&leave), 200);
    assert_eq!(
        office.post(
            &format!("{at}/owner"),
            json!({"person": "ben", "owner": true})
        ),
        Answer::Done
    );
    value(office.post(&format!("{at}/leave"), json!({})));
    assert_eq!(office.props("/teams")["frame"]["teams"], json!([]));
}

fn kinds(props: &Value) -> Vec<(String, bool)> {
    let notices = props["notices"].as_array().expect("notices");
    let read = |one: &Value| {
        let kind = one["kind"].as_str().unwrap_or_default().to_owned();
        (kind, one["seen"].as_bool().unwrap_or_default())
    };
    notices.iter().map(read).collect()
}

#[test]
fn activity_gathers_mentions_answers_reactions_and_missed_calls() {
    let mut office = Office::start();
    let first = office.say("The crane is back")["event"].clone();
    let there = office.there("react");
    office.be("ben");
    office.say_with("Good", json!({"thread": first}));
    office.say("@ada please look");
    let key = office.key();
    let given = json!({"event": first, "reaction": "👍", "key": key});
    assert_eq!(office.post(&there, given.clone()), Answer::Done);
    let call = format!("/call/{}", office.harbour);
    assert_eq!(
        office.post(&format!("{call}/enter"), json!({})),
        Answer::Done
    );
    office.post(&format!("{call}/leave"), json!({}));
    office.be("ada");
    let props = office.props("/activity");
    assert_eq!(props["frame"]["news"], 4);
    let mut found = kinds(&props);
    found.sort();
    let wanted = ["answer", "call", "mention", "reaction"];
    assert_eq!(found, wanted.map(|kind| (kind.to_owned(), false)));
    let latest = office.talk()["head"]["latest"].clone();
    office.does("seen", json!({"event": latest}));
    assert_eq!(office.props("/activity")["frame"]["news"], 0);
    office.be("cleo");
    assert_eq!(office.props("/activity")["notices"], json!([]));
}

#[test]
fn a_reaction_taken_back_and_a_deleted_message_leave_the_activity() {
    let mut office = Office::start();
    let first = office.say("The crane is back")["event"].clone();
    office.be("ben");
    let there = office.there("react");
    for _ in 0..2 {
        let key = office.key();
        office.post(
            &there,
            json!({"event": first, "reaction": "👍", "key": key}),
        );
    }
    let said = office.say("@ada secret")["event"].clone();
    office.be("ada");
    assert_eq!(kinds(&office.props("/activity")).len(), 1);
    office.be("ben");
    let key = office.key();
    office.does("remove", json!({"event": said, "key": key}));
    office.be("ada");
    assert_eq!(kinds(&office.props("/activity")), []);
}

#[test]
fn a_call_rings_is_answered_and_stands_in_the_history() {
    let mut office = Office::start();
    let call = format!("/call/{}", office.harbour);
    assert_eq!(
        office.post(&format!("{call}/enter"), json!({"audio": true})),
        Answer::Done
    );
    office.be("ben");
    let ringing = office.props("/")["frame"]["ringing"].clone();
    assert_eq!(
        (&ringing["name"], &ringing["video"]),
        (&json!("ada"), &json!(false))
    );
    assert_eq!(kinds(&office.props("/activity")), []);
    assert_eq!(office.props("/activity")["frame"]["news"], 0);
    assert_eq!(
        office.post(&format!("{call}/enter"), json!({})),
        Answer::Done
    );
    let props = office.props(&call);
    assert_eq!(props["frame"]["ringing"], Value::Null);
    assert_eq!(props["call"]["seats"].as_array().map(Vec::len), Some(2));
    let members = office.talk()["head"]["members"].clone();
    assert_eq!(members[0]["status"]["presence"], "call");
    office.post(&format!("{call}/leave"), json!({}));
    office.be("ada");
    office.post(&format!("{call}/leave"), json!({}));
    assert_eq!(office.props(&call)["call"], Value::Null);
    let line = office.props("/calls")["calls"][0].clone();
    assert_eq!(
        (&line["way"], &line["live"]),
        (&json!("out"), &json!(false))
    );
    office.be("ben");
    assert_eq!(office.props("/calls")["calls"][0]["way"], "in");
}

#[test]
fn a_call_nobody_answers_is_missed_and_strangers_do_not_get_in() {
    let mut office = Office::start();
    let call = format!("/call/{}", office.harbour);
    office.post(&format!("{call}/enter"), json!({}));
    office.post(&format!("{call}/leave"), json!({}));
    office.be("ben");
    assert_eq!(office.props("/calls")["calls"][0]["way"], "missed");
    assert_eq!(
        kinds(&office.props("/activity")),
        [("call".to_owned(), false)]
    );
    office.be("cleo");
    assert_eq!(office.status(&call), 404);
    assert_ne!(
        refused(&office.post(&format!("{call}/enter"), json!({}))),
        200
    );
    assert_eq!(office.props("/calls")["calls"], json!([]));
}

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

#[test]
fn both_lists_open_their_newest_conversation_at_once() {
    let mut office = Office::start();
    let teams = office.props("/teams");
    assert_eq!(
        (&teams["resting"], &teams["room"]["id"]),
        (&json!(true), &json!(office.harbour))
    );
    assert_eq!(office.talk()["resting"], false);
    assert_eq!(office.props("/")["room"], Value::Null);
}

#[test]
fn a_notice_opens_its_place_beside_the_list_and_a_post_names_who_answered() {
    let mut office = Office::start();
    office.does("settings", json!({"posts": true}));
    let root = office.say("Who opens the gate?")["event"].clone();
    office.be("ben");
    office.say_with("Me", json!({"thread": root}));
    office.say_with("Every day", json!({"thread": root}));
    office.be("ada");
    let root = root.as_str().unwrap_or_default();
    let path = format!("/c/{}?at={root}&list=activity", office.harbour);
    let props = office.props(&path);
    assert_eq!(props["list"], "activity");
    assert_eq!(props["notices"][0]["name"], "ben");
    assert_eq!(props["answers"][0]["names"], json!(["ben"]));
    assert_eq!(office.talk()["notices"], json!([]));
}

#[test]
fn whoever_left_a_call_is_told_so_when_staying() {
    let mut office = Office::start();
    let call = format!("/call/{}", office.harbour);
    let stay = format!("{call}/stay");
    assert_eq!(value(office.post(&stay, json!({})))["here"], false);
    assert_eq!(
        office.post(&format!("{call}/enter"), json!({})),
        Answer::Done
    );
    assert_eq!(value(office.post(&stay, json!({})))["here"], true);
    office.be("ben");
    assert_eq!(value(office.post(&stay, json!({})))["here"], false);
    office.be("ada");
    office.post(&format!("{call}/leave"), json!({}));
    assert_eq!(value(office.post(&stay, json!({})))["here"], false);
}
