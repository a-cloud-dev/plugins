use crate::kit::{Office, go, refused, room_named, value};
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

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
    assert_eq!(office.app.stand_ins().notifications.len(), 0);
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
fn a_call_stops_ringing_by_itself_and_tells_who_missed_it() {
    let mut office = Office::start();
    let call = format!("/call/{}", office.harbour);
    office.post(&format!("{call}/enter"), json!({}));
    let kinds = |office: &mut Office| -> Vec<String> {
        let sent = office.app.stand_ins().notifications.clone();
        sent.into_iter().map(|(_, one)| one.kind).collect()
    };
    assert_eq!(kinds(&mut office), ["ringing"]);
    for job in &mut office.app.stand_ins().jobs {
        job.run_at = None;
    }
    office.app.run_jobs().expect("jobs run");
    assert_eq!(kinds(&mut office), ["missed"]);
    office.post(&format!("{call}/leave"), json!({}));
    assert_eq!(kinds(&mut office), ["missed"]);
    office.be("ben");
    assert_eq!(office.props("/")["frame"]["ringing"], Value::Null);
}

#[test]
fn a_call_nobody_answers_is_missed_and_strangers_do_not_get_in() {
    let mut office = Office::start();
    let call = format!("/call/{}", office.harbour);
    office.post(&format!("{call}/enter"), json!({}));
    office.post(&format!("{call}/leave"), json!({}));
    let sent = office.app.stand_ins().notifications.clone();
    assert_eq!((sent.len(), sent[0].1.kind.as_str()), (1, "missed"));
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
