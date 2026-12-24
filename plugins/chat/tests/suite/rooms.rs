use crate::kit::{Office, go, refused, texts, value};
use acloud::http::Method;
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
fn a_listed_channel_is_found_and_entered_at_once_with_its_past() {
    let mut office = Office::start();
    let room = made(&mut office, "North Pier", true);
    made(&mut office, "secret", false);
    let path = format!("/c/{room}");
    office.post(
        &format!("{path}/say"),
        json!({"text": "Low at six", "key": "tide"}),
    );
    let listed = office.be("cleo").props("/channels")["listed"].clone();
    assert_eq!(listed.as_array().map(Vec::len), Some(1));
    assert_eq!(listed[0]["name"], "north-pier");
    assert_eq!(office.status(&path), 404);
    assert_eq!(
        office.post(&format!("{path}/join"), json!({})),
        Answer::Done
    );
    let shown = office.props(&path);
    assert_eq!(shown["head"]["topic"], "Tides");
    assert!(texts(&shown["messages"]).contains(&"Low at six"));
    assert_eq!(shown["room"]["unread"], 0);
    assert_eq!(office.props("/channels")["listed"], json!([]));
}

#[test]
fn who_was_shown_out_does_not_walk_in_again_and_who_left_does() {
    let mut office = Office::start();
    let room = made(&mut office, "North Pier", true);
    let (join, leave) = (format!("/c/{room}/join"), format!("/c/{room}/leave"));
    office.be("cleo").post(&join, json!({}));
    assert_eq!(office.post(&leave, json!({})), Answer::Done);
    assert_eq!(office.post(&join, json!({})), Answer::Done);
    let expel = format!("/c/{room}/expel");
    assert_eq!(
        office.be("ada").post(&expel, json!({"person": "cleo"})),
        Answer::Done
    );
    assert_eq!(refused(&office.be("cleo").post(&join, json!({}))), 403);
}

#[test]
fn a_hidden_channel_cannot_be_joined() {
    let mut office = Office::start();
    let room = made(&mut office, "secret", false);
    let answer = office
        .be("cleo")
        .post(&format!("/c/{room}/join"), json!({}));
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
            json!({"events": [event], "to": ["x"], "text": "", "key": "5"}),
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

#[test]
fn the_list_shows_how_the_other_one_is_and_who_is_in_a_group() {
    let mut office = Office::start();
    office.post("/talk", json!({"people": ["ben"], "key": "two"}));
    office.post("/talk", json!({"people": ["ben", "cleo"], "key": "three"}));
    office
        .be("ben")
        .post("/presence", json!({"presence": "dnd"}));
    let rooms = office.be("ada").props("/")["frame"]["rooms"].clone();
    let of = |kind: &str| {
        let all = rooms.as_array().into_iter().flatten();
        let mut found = all.filter(|room| room["kind"] == kind);
        found.next().expect("a room")["mates"].clone()
    };
    assert_eq!(of("direct"), json!([{"name": "ben", "presence": "dnd"}]));
    assert_eq!(
        of("group"),
        json!([{"name": "ben", "presence": "dnd"}, {"name": "cleo", "presence": "available"}])
    );
    assert_eq!(of("channel"), json!([]));
}

#[test]
fn a_message_in_a_crowd_is_one_piece_of_news_and_not_one_for_each_person() {
    let mut office = Office::start();
    let names: Vec<String> = (0..260).map(|at| format!("sailor{at}")).collect();
    for name in &names {
        office.app.stand_ins().add_person(name, name);
    }
    let mut people = vec!["ada"];
    people.extend(names.iter().map(String::as_str));
    let wanted = json!({"name": "everyone", "topic": "", "people": people[1..], "listed": false, "key": office.key()});
    let way = go(office.be("ada").post("/channels", wanted));
    office.app.stand_ins().changes.clear();
    office.heard_in(way.trim_start_matches("/c/"), "ada", "The harbour is open");
    let told = office.app.stand_ins().changes.clone();
    assert!(told.len() < 10, "{} pieces of news", told.len());
    assert!(told.iter().any(|one| one.kind == "crowd"), "{told:?}");
    let Answer::Page(shown) = office.app.visit(Method::Get, "/", &json!({})) else {
        panic!("no page");
    };
    assert!(shown.watch.iter().any(|one| one.about.kind == "crowd"));
}

#[test]
fn where_only_some_begin_everybody_answers_and_nobody_gets_around_it() {
    let mut office = Office::start();
    let path = format!("/c/{}", office.harbour);
    let led = json!({"led": true});
    let settings = format!("{path}/settings");
    assert_eq!(refused(&office.be("ben").post(&settings, led.clone())), 403);
    assert_eq!(office.be("ada").post(&settings, led), Answer::Done);
    let begun = json!({"text": "The pier is shut", "key": "a"});
    let event = value(office.post(&format!("{path}/say"), begun))["event"].clone();
    let head = office.be("ben").props(&path)["head"].clone();
    assert_eq!(
        (&head["can_send"], &head["can_begin"]),
        (&json!(true), &json!(false))
    );
    let mut say = |more: Value| {
        let mut words = json!({"text": "Until when?", "key": office.key()});
        for (name, value) in more.as_object().expect("fields") {
            words[name] = value.clone();
        }
        office.post(&format!("{path}/say"), words)
    };
    assert_eq!(refused(&say(json!({}))), 403);
    assert_eq!(refused(&say(json!({"quote": event}))), 403);
    let loud = json!({"thread": event, "everywhere": true});
    assert_eq!(refused(&say(loud)), 403);
    assert!(matches!(say(json!({"thread": event})), Answer::Data(_)));
    let poll = json!({"question": "Open?", "options": ["Yes", "No"], "many": false, "named": false, "key": "p"});
    assert_eq!(refused(&office.post(&format!("{path}/poll"), poll)), 403);
    let pin = json!({"event": event, "on": true});
    assert_eq!(refused(&office.post(&format!("{path}/pin"), pin)), 403);
    let enter = format!("/call/{}/enter", office.harbour);
    assert_eq!(refused(&office.post(&enter, json!({}))), 403);
    office.be("ada").post(&enter, json!({}));
    assert_eq!(office.be("ben").post(&enter, json!({})), Answer::Done);
    let react = json!({"event": event, "reaction": "👍", "key": "r"});
    assert_eq!(office.post(&format!("{path}/react"), react), Answer::Done);
}
