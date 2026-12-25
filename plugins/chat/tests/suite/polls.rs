use crate::kit::{Office, refused, value};
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

fn asked(office: &mut Office, many: bool, named: bool) -> String {
    let key = office.key();
    let wanted = json!({"question": "Which day?", "options": ["Monday", " Friday ", "Monday", ""],
        "many": many, "named": named, "key": key});
    let sent = value(office.act("poll", wanted));
    sent["event"].as_str().expect("an event").to_owned()
}

fn poll(office: &mut Office) -> Value {
    office.talk()["messages"][0]["poll"].clone()
}

fn counts(poll: &Value) -> Vec<(u64, bool)> {
    let choices = poll["choices"].as_array().expect("choices");
    let count = |one: &Value| one["count"].as_u64().unwrap_or_default();
    choices
        .iter()
        .map(|one| (count(one), one["mine"] == true))
        .collect()
}

#[test]
fn a_poll_is_answered_changed_and_ended() {
    let mut office = Office::start();
    let event = asked(&mut office, false, false);
    office.does("vote", json!({"event": event, "chosen": [0]}));
    office
        .be("ben")
        .does("vote", json!({"event": event, "chosen": [0]}));
    assert_eq!(counts(&poll(&mut office)), [(2, true), (0, false)]);
    office.does("vote", json!({"event": event, "chosen": [1]}));
    let shown = poll(&mut office);
    assert_eq!(counts(&shown), [(1, false), (1, true)]);
    assert_eq!(
        (&shown["people"], &shown["choices"][0]["names"]),
        (&json!(2), &json!([]))
    );
    for wrong in [json!([0, 1]), json!([2])] {
        let answer = office.act("vote", json!({"event": event, "chosen": wrong}));
        assert_eq!(refused(&answer), 422);
    }
    assert_eq!(
        refused(&office.act("poll/close", json!({"event": event}))),
        403
    );
    office.be("ada").does("poll/close", json!({"event": event}));
    let late = office.act("vote", json!({"event": event, "chosen": []}));
    assert_ne!(late, Answer::Done);
    assert_eq!(poll(&mut office)["closed"], true);
}

#[test]
fn an_open_poll_shows_names_and_takes_several_answers() {
    let mut office = Office::start();
    let event = asked(&mut office, true, true);
    office
        .be("ben")
        .does("vote", json!({"event": event, "chosen": [1, 0]}));
    let shown = poll(&mut office);
    assert_eq!(counts(&shown), [(1, true), (1, true)]);
    assert_eq!(
        (&shown["people"], &shown["choices"][1]["names"]),
        (&json!(1), &json!(["ben"]))
    );
    office.does("vote", json!({"event": event, "chosen": []}));
    assert_eq!(poll(&mut office)["people"], 0);
}

#[test]
fn a_stranger_neither_asks_nor_answers_and_a_poll_is_not_edited() {
    let mut office = Office::start();
    let event = asked(&mut office, false, false);
    let text = json!({"event": event, "text": "Else", "key": "e"});
    assert_eq!(refused(&office.act("edit", text)), 422);
    let empty = json!({"question": "Why?", "options": ["Yes", "Yes"], "many": false, "named": false, "key": "x"});
    assert_eq!(refused(&office.act("poll", empty)), 422);
    office.be("cleo");
    let vote = office.act("vote", json!({"event": event, "chosen": [0]}));
    assert_eq!(refused(&vote), 404);
    let ask = json!({"question": "Why?", "options": ["Yes", "No"], "many": false, "named": false, "key": "y"});
    assert_ne!(refused(&office.act("poll", ask)), 200);
}

#[test]
fn a_deleted_poll_takes_its_answers_with_it() {
    let mut office = Office::start();
    let event = asked(&mut office, false, true);
    office.does("vote", json!({"event": event, "chosen": [0]}));
    office.does("remove", json!({"event": event, "key": "gone"}));
    assert_eq!(poll(&mut office), Value::Null);
    office.does("restore", json!({"event": event}));
    assert_eq!(poll(&mut office)["people"], 1);
    office.does("remove", json!({"event": event, "key": "gone for good"}));
    office.pass_time();
    assert_eq!(poll(&mut office), Value::Null);
}

#[test]
fn a_forwarded_message_leads_back_only_whom_may_see_the_original() {
    let mut office = Office::start();
    let event = office.heard("ben", "The key hangs in the office");
    let other = office.room("pier", &["ada", "cleo"]);
    let passed = json!({"events": [event], "to": [other], "text": "", "key": "f"});
    value(office.act("forward", passed));
    let path = format!("/c/{other}");
    let origin = |office: &mut Office| {
        let shown = office.props(&path);
        let messages = shown["messages"].as_array().expect("messages");
        messages.last().expect("one")["origin"].clone()
    };
    assert_eq!(origin(&mut office)["event"], event);
    assert_eq!(origin(office.be("cleo")), Value::Null);
}

#[test]
fn several_messages_go_on_together_in_their_order() {
    let mut office = Office::start();
    let first = office.heard("ben", "Tide at six");
    let second = office.heard("ada", "Crane at seven");
    let other = office.room("pier", &["ada"]);
    let path = format!("/c/{other}");
    let passed = |events: Vec<String>| json!({"events": events, "to": [other], "text": "For tomorrow", "key": "f"});
    let both = passed(vec![first.clone(), second.clone()]);
    value(office.act("forward", both.clone()));
    value(office.act("forward", both));
    let shown = office.props(&path);
    assert_eq!(
        crate::kit::texts(&shown["messages"]),
        [
            "For tomorrow\n> *ben*\n> Tide at six",
            "> *ada*\n> Crane at seven"
        ]
    );
    let origins: Vec<&Value> = shown["messages"]
        .as_array()
        .expect("messages")
        .iter()
        .filter(|message| message["kind"] == "text")
        .map(|message| &message["origin"]["event"])
        .collect();
    assert_eq!(origins, [&json!(first), &json!(second)]);
    assert_eq!(shown["room"]["unread"], 0);
    let twice = passed(vec![first.clone(), first.clone()]);
    assert_eq!(refused(&office.act("forward", twice)), 404);
    let many = passed(vec![first; 21]);
    assert_eq!(refused(&office.act("forward", many)), 422);
}

#[test]
fn a_post_goes_to_more_channels_with_its_files_and_only_ones_own() {
    let mut office = Office::start();
    let pier = office.room("pier", &["ada"]);
    let way = office.there("say");
    for name in ["plan.pdf", "tide.pdf"] {
        let mut held = office.app.stand_ins();
        held.attach(name, "application/pdf", name.as_bytes());
    }
    let words = json!({"text": "Season opens", "key": "s", "level": "announcement"});
    let sent = value(office.post(&way, words));
    let events = sent["events"].clone();
    assert_eq!(events.as_array().map(Vec::len), Some(2));
    let wished = |to: &str, events: &Value| json!({"events": events, "to": to, "level": "announcement", "key": "s-0"});
    value(office.act("spread", wished(&pier, &events)));
    let shown = office.props(&format!("/c/{pier}"))["messages"].clone();
    let files: Vec<&Value> = shown
        .as_array()
        .into_iter()
        .flatten()
        .map(|one| &one["file"]["name"])
        .filter(|name| !name.is_null())
        .collect();
    assert_eq!(files, ["plan.pdf", "tide.pdf"]);
    let harbour = office.harbour.clone();
    assert_eq!(
        refused(&office.act("spread", wished(&harbour, &events))),
        403
    );
    let strange = json!([office.heard("ben", "Mine")]);
    office.be("ada");
    assert_eq!(refused(&office.act("spread", wished(&pier, &strange))), 403);
    office.be("ben");
    assert_ne!(refused(&office.act("spread", wished(&pier, &strange))), 200);
}
