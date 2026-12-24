use crate::kit::{Office, refused};
use acloud::serde_json::{Value, json};

fn newest(office: &mut Office) -> Value {
    let all = office.talk()["messages"].clone();
    all.as_array()
        .and_then(|all| all.last().cloned())
        .unwrap_or_default()
}

fn news(office: &mut Office) -> Option<usize> {
    office.props("/activity")["notices"]
        .as_array()
        .map(Vec::len)
}

fn found(office: &mut Office, word: &str) -> Option<usize> {
    office.props(&format!("/search?query={word}"))["hits"]
        .as_array()
        .map(Vec::len)
}

#[test]
fn a_deleted_message_is_hidden_at_once_and_comes_back_whole() {
    let mut office = Office::start();
    office
        .app
        .stand_ins()
        .attach("plan.pdf", "application/pdf", b"berths");
    let event = office.say("@ben the anchor")["event"].clone();
    office.does("pin", json!({"event": event, "on": true}));
    office.does(
        "edit",
        json!({"event": event, "text": "@ben the rope", "key": "e"}),
    );
    let before = newest(&mut office);
    let mentions = |office: &mut Office| office.props("/")["frame"]["rooms"][0]["mentions"].clone();
    assert_eq!(mentions(office.be("ben")), 1);
    office
        .be("ada")
        .does("remove", json!({"event": event, "key": "r"}));
    office.be("ben");
    let gone = newest(&mut office);
    assert_eq!(
        (&gone["kind"], &gone["text"], &gone["file"]),
        (&json!("deleted"), &json!(""), &Value::Null)
    );
    assert_eq!(news(&mut office), Some(0));
    assert_eq!(mentions(&mut office), 0);
    assert_eq!(found(&mut office, "rope"), Some(0));
    assert_eq!(office.talk()["pins"], json!([]));
    office.be("ada").does("restore", json!({"event": event}));
    assert_eq!(newest(&mut office), before);
    office.pass_time();
    assert_eq!(newest(&mut office), before);
    office.be("ben");
    assert_eq!(news(&mut office), Some(1));
    assert_eq!(found(&mut office, "rope"), Some(1));
    assert_eq!(mentions(&mut office), 1);
    assert_eq!(office.talk()["pins"].as_array().map(Vec::len), Some(1));
}

#[test]
fn a_deletion_is_final_after_a_few_seconds_without_anybody_being_there() {
    let mut office = Office::start();
    let event = office.say("Forget this")["event"].clone();
    office.does("remove", json!({"event": event, "key": "r"}));
    office.pass_time();
    let late = office.act("restore", json!({"event": event}));
    assert_eq!(refused(&late), 422);
    assert_eq!(newest(&mut office)["text"], "");
}

#[test]
fn only_who_deleted_a_message_brings_it_back() {
    let mut office = Office::start();
    let event = office.heard("ben", "Mine");
    office
        .be("ada")
        .does("remove", json!({"event": event, "key": "r"}));
    let wanted = json!({"event": event});
    assert_eq!(
        refused(&office.be("ben").act("restore", wanted.clone())),
        422
    );
    assert_ne!(
        refused(&office.be("cleo").act("restore", wanted.clone())),
        200
    );
    office.be("ada").does("restore", wanted);
    assert_eq!(newest(&mut office)["text"], "Mine");
}

#[test]
fn an_answer_is_counted_out_and_in_again() {
    let mut office = Office::start();
    let root = office.say("Who?")["event"].clone();
    let answer = office.say_with("Me", json!({"thread": root}))["event"].clone();
    let count = |office: &mut Office| office.talk()["messages"][0]["replies"].clone();
    assert_eq!(count(&mut office), 1);
    office.does("remove", json!({"event": answer, "key": "r"}));
    assert_eq!(count(&mut office), 0);
    office.does("restore", json!({"event": answer}));
    assert_eq!(count(&mut office), 1);
}
