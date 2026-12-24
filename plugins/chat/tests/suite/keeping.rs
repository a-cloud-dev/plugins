use crate::kit::{Office, refused, texts, value};
use acloud::events::platform;
use acloud::pages::Answer;
use acloud::prelude::Timestamp;
use acloud::serde_json::json;

fn from_now(seconds: i64) -> String {
    Timestamp::from_unix_seconds(Timestamp::now().unix_seconds() + seconds).to_string()
}

#[test]
fn a_message_is_kept_for_later_and_ticked_off() {
    let mut office = Office::start();
    let event = office.heard("ben", "Read the manual");
    office.does("save", json!({"event": event, "on": true}));
    assert_eq!(office.talk()["messages"][0]["saved"], true);
    let line = office.props("/later")["saved"][0].clone();
    assert_eq!(
        (&line["words"], &line["by"]),
        (&json!("Read the manual"), &json!("ben"))
    );
    let path = format!("/later/{}", line["id"]);
    assert_eq!(
        refused(&office.be("ben").post(&path, json!({"state": "done"}))),
        404
    );
    assert_eq!(
        office.be("ada").post(&path, json!({"state": "done"})),
        Answer::Done
    );
    assert_eq!(office.props("/later")["saved"], json!([]));
    assert_eq!(
        office.props("/later?state=done")["saved"][0]["id"],
        line["id"]
    );
    assert_eq!(office.delete(&path), Answer::Done);
    assert_eq!(office.props("/later?state=done")["saved"], json!([]));
}

#[test]
fn a_reminder_rings_once_and_only_for_its_owner() {
    let mut office = Office::start();
    let early = json!({"text": "Tea", "at": from_now(-60), "key": "a"});
    assert_eq!(refused(&office.post("/reminders", early)), 422);
    let soon = json!({"text": "Tea", "at": from_now(1), "key": "b"});
    assert_eq!(office.post("/reminders", soon.clone()), Answer::Done);
    assert_eq!(office.post("/reminders", soon), Answer::Done);
    std::thread::sleep(std::time::Duration::from_millis(1500));
    office.app.run_jobs().expect("the job runs");
    let sent = office.app.stand_ins().notifications.clone();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].0, ["ada"]);
    let shown = office.props("/later");
    assert_eq!(shown["saved"][0]["due"], true);
    assert_eq!(shown["frame"]["due"], 1);
}

#[test]
fn a_message_reminds_and_forgets_when_ticked_off() {
    let mut office = Office::start();
    let event = office.heard("ben", "Pay the port");
    office.does("remind", json!({"event": event, "at": from_now(3600)}));
    assert_eq!(office.app.stand_ins().jobs.len(), 1);
    let id = office.props("/later")["saved"][0]["id"].clone();
    office.post(&format!("/later/{id}"), json!({"state": "archived"}));
    assert_eq!(office.app.stand_ins().jobs.len(), 0);
}

#[test]
fn conversations_are_starred_and_sorted_into_own_sections() {
    let mut office = Office::start();
    office.does("place", json!({"starred": true}));
    assert_eq!(office.talk()["room"]["starred"], true);
    let shelf = value(office.post("/shelves", json!({"name": "Port"})));
    office.does("place", json!({"shelf": shelf, "moved": true}));
    assert_eq!(office.talk()["room"]["shelf"], shelf);
    let path = format!("/shelves/{shelf}");
    assert_eq!(
        refused(&office.be("ben").post(&path, json!({"name": "Mine"}))),
        404
    );
    let foreign = office.act("place", json!({"shelf": shelf, "moved": true}));
    assert_eq!(refused(&foreign), 404);
    assert_eq!(office.talk()["room"]["starred"], false);
    assert_eq!(office.be("ada").delete(&path), Answer::Done);
    assert_eq!(office.talk()["room"]["shelf"], json!(null));
    assert_eq!(office.talk()["room"]["starred"], true);
}

#[test]
fn a_status_is_seen_by_others_until_it_is_over() {
    let mut office = Office::start();
    let status = json!({"emoji": "🌴", "words": "On holiday", "until": from_now(4)});
    assert_eq!(office.post("/status", status), Answer::Done);
    let members = office.be("ben").talk()["head"]["members"].clone();
    assert_eq!(members[0]["status"]["words"], "On holiday");
    std::thread::sleep(std::time::Duration::from_millis(4200));
    let members = office.talk()["head"]["members"].clone();
    assert_eq!(members[0]["status"]["words"], "");
}

#[test]
fn a_person_who_is_gone_leaves_nothing_behind() {
    let mut office = Office::start();
    let event = office.heard("ben", "Bye");
    office.does("save", json!({"event": event, "on": true}));
    office.does("draft", json!({"text": "so long"}));
    office
        .app
        .deliver(platform::PERSON_REMOVED, "ada")
        .expect("the event is handled");
    assert_eq!(office.props("/later")["saved"], json!([]));
    assert_eq!(office.props("/")["frame"]["rooms"], json!([]));
    let shown = office.be("ben").talk();
    assert_eq!(texts(&shown["messages"]), ["Bye"]);
    assert_eq!(shown["head"]["members"].as_array().map(Vec::len), Some(1));
}

#[test]
fn a_hidden_chat_comes_back_with_the_next_message() {
    let mut office = Office::start();
    office.heard("ben", "Bye");
    office.does("place", json!({"hidden": true}));
    let line = |office: &mut Office| office.props("/")["frame"]["rooms"][0].clone();
    let hidden = line(&mut office);
    assert_eq!(
        (&hidden["hidden"], &hidden["unread"]),
        (&json!(true), &json!(0))
    );
    assert_eq!(line(office.be("ben"))["hidden"], false);
    let strange = office.be("cleo").act("place", json!({"hidden": true}));
    assert_eq!(refused(&strange), 404);

    office.heard("ben", "One more thing");
    let back = line(office.be("ada"));
    assert_eq!(
        (&back["hidden"], &back["unread"]),
        (&json!(false), &json!(1))
    );
    office.does("place", json!({"hidden": true}));
    office.does("place", json!({"hidden": false}));
    assert_eq!(line(&mut office)["hidden"], false);
}

#[test]
fn the_first_page_does_not_open_a_hidden_chat() {
    let mut office = Office::start();
    let started = value(office.post("/talk", json!({"people": ["ben"], "key": "t"})));
    let way = started["go"].as_str().expect("a way").to_owned();
    let words = json!({"text": "Hello", "key": "h"});
    value(office.post(&format!("{way}/say"), words));
    assert_eq!(office.props("/")["room"]["kind"], "direct");
    let place = format!("{way}/place");
    assert_eq!(office.post(&place, json!({"hidden": true})), Answer::Done);
    assert!(office.props("/").get("room").is_none());
}
