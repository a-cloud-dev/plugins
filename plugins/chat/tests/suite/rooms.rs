use crate::kit::{Office, refused, texts, value};
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

fn made(office: &mut Office, name: &str, listed: bool) -> String {
    let wanted =
        json!({"name": name, "topic": "Tides", "people": [], "listed": listed, "key": name});
    let gone = value(office.post("/channels", wanted));
    let path = gone["go"].as_str().expect("a path");
    path.trim_start_matches("/c/").to_owned()
}

#[test]
fn a_listed_channel_is_found_and_entered_after_a_yes() {
    let mut office = Office::start();
    let room = made(&mut office, "North Pier", true);
    made(&mut office, "secret", false);
    let listed = office.be("cleo").props("/channels")["listed"].clone();
    assert_eq!(listed.as_array().map(Vec::len), Some(1));
    assert_eq!(listed[0]["name"], "north-pier");
    assert_eq!(
        office.post(&format!("/c/{room}/wish"), json!({})),
        Answer::Done
    );
    let yes = json!({"person": "cleo", "welcome": true});
    let wishes = format!("/c/{room}/wishes");
    assert_eq!(refused(&office.post(&wishes, yes.clone())), 404);
    let path = format!("/c/{room}");
    assert_eq!(
        office.be("ada").props(&path)["head"]["wishes"][0]["name"],
        "cleo"
    );
    assert_eq!(office.post(&wishes, yes), Answer::Done);
    assert_eq!(office.be("cleo").props(&path)["room"]["invited"], true);
    assert_eq!(
        office.post(&format!("/c/{room}/join"), json!({})),
        Answer::Done
    );
    assert_eq!(office.props(&path)["head"]["topic"], "Tides");
}

#[test]
fn a_hidden_channel_cannot_be_wished_for() {
    let mut office = Office::start();
    let room = made(&mut office, "secret", false);
    let answer = office
        .be("cleo")
        .post(&format!("/c/{room}/wish"), json!({}));
    assert_eq!(refused(&answer), 404);
}

#[test]
fn a_stranger_reaches_nothing_of_a_room() {
    let mut office = Office::start();
    let event = office.heard("ben", "Between us");
    office.does("pin", json!({"event": event, "on": true}));
    office.be("cleo");
    let path = format!("/c/{}", office.harbour);
    assert_eq!(office.status(&path), 404);
    let tries: Vec<(&str, Value)> = vec![
        ("say", json!({"text": "hi", "key": "1"})),
        ("edit", json!({"event": event, "text": "x", "key": "2"})),
        ("remove", json!({"event": event, "key": "3"})),
        (
            "react",
            json!({"event": event, "reaction": "👍", "key": "4"}),
        ),
        (
            "forward",
            json!({"event": event, "to": ["x"], "text": "", "key": "5"}),
        ),
        ("draft", json!({"text": "x"})),
        ("typing", json!({"on": true})),
        ("seen", json!({"event": event})),
        ("unread", json!({"event": event})),
        ("follow", json!({"event": event, "on": true})),
        ("save", json!({"event": event, "on": true})),
        (
            "remind",
            json!({"event": event, "at": "2099-01-01T00:00:00Z"}),
        ),
        ("join", json!({})),
        ("invite", json!({"people": ["cleo"]})),
        ("expel", json!({"person": "ben"})),
        ("role", json!({"person": "ben", "role": "admin"})),
        ("notify", json!({"notify": "nothing"})),
        ("settings", json!({"name": "mine"})),
        ("pin", json!({"event": event, "on": false})),
        (
            "bookmarks",
            json!({"title": "x", "address": "https://example.org"}),
        ),
        ("place", json!({"starred": true})),
    ];
    for (action, input) in tries {
        let status = refused(&office.act(action, input));
        assert!(matches!(status, 403 | 404), "{action} answered {status}");
    }
    assert_eq!(office.props("/search?query=Between")["hits"], json!([]));
}

#[test]
fn who_was_removed_loses_every_way_in() {
    let mut office = Office::start();
    let event = office.heard("ada", "Keep this");
    office.be("ben");
    office.does("save", json!({"event": event, "on": true}));
    office.say_with("Noted", json!({"thread": event}));
    assert_eq!(office.props("/later")["saved"][0]["words"], "Keep this");
    office.be("ada").does("expel", json!({"person": "ben"}));
    office.be("ben");
    assert_eq!(office.props("/later")["saved"][0]["words"], "");
    assert_eq!(office.props("/search?query=Keep")["hits"], json!([]));
    assert_eq!(office.props("/activity")["notices"], json!([]));
    assert_eq!(
        refused(&office.act("say", json!({"text": "hi", "key": "z"}))),
        404
    );
}

#[test]
fn only_those_who_manage_a_room_change_it() {
    let mut office = Office::start();
    let change = json!({"name": "South", "topic": "Boats", "listed": true});
    assert_eq!(
        refused(&office.be("ben").act("settings", change.clone())),
        403
    );
    let role = json!({"person": "ada", "role": "member"});
    assert_eq!(refused(&office.act("role", role)), 403);
    office.be("ada").does("settings", change);
    let shown = office.talk();
    assert_eq!(
        (&shown["room"]["name"], &shown["room"]["listed"]),
        (&json!("south"), &json!(true))
    );
    office.does("role", json!({"person": "ben", "role": "moderator"}));
    assert_eq!(office.talk()["head"]["members"][1]["role"], "moderator");
}

#[test]
fn pins_and_bookmarks_belong_to_the_room() {
    let mut office = Office::start();
    let event = office.heard("ben", "The rules");
    office.does("pin", json!({"event": event, "on": true}));
    assert_eq!(texts(&office.be("ben").talk()["pins"]), ["The rules"]);
    let bad = json!({"title": "x", "address": "javascript:alert(1)"});
    assert_eq!(refused(&office.act("bookmarks", bad)), 422);
    office.does(
        "bookmarks",
        json!({"title": "Tides", "address": "https://example.org/tides"}),
    );
    let mark = office.be("ada").talk()["head"]["bookmarks"][0].clone();
    assert_eq!(mark["title"], "Tides");
    let path = office.there(&format!("bookmarks/{}", mark["id"]));
    assert_eq!(office.delete(&path), Answer::Done);
    assert_eq!(office.talk()["head"]["bookmarks"], json!([]));
}

#[test]
fn an_encrypted_room_is_shown_but_not_written() {
    let mut office = Office::start();
    let room = office.harbour.clone();
    let locked = office.app.run(|| {
        acloud::db::statement(r#"UPDATE "conversation" SET "encrypted" = true WHERE "room" = $1"#)
            .bind(room)
            .execute()
    });
    assert_eq!(locked.expect("the room is found"), 1);
    let shown = office.talk();
    assert_eq!(
        (&shown["room"]["encrypted"], &shown["head"]["can_send"]),
        (&json!(true), &json!(false))
    );
    assert_eq!(
        refused(&office.act("say", json!({"text": "hi", "key": "a"}))),
        422
    );
}
