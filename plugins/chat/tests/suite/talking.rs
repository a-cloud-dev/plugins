use crate::kit::{Office, refused, texts, value};
use acloud::pages::Answer;
use acloud::serde_json::json;

#[test]
fn what_is_said_is_shown_once_to_everybody_in_the_room() {
    let mut office = Office::start();
    let words = json!({"text": "Cranes on *Friday*", "key": "same"});
    let first = crate::kit::value(office.act("say", words.clone()));
    assert_eq!(
        crate::kit::value(office.act("say", words))["event"],
        first["event"]
    );

    let talk = office.be("ben").talk();
    assert_eq!(texts(&talk["messages"]), ["Cranes on *Friday*"]);
    assert_eq!(talk["room"]["unread"], 1);
    assert_eq!(talk["messages"][0]["mine"], false);
}

#[test]
fn nothing_empty_is_said() {
    let mut office = Office::start();
    assert_eq!(
        refused(&office.act("say", json!({"text": "  ", "key": "a"}))),
        422
    );
    assert_eq!(
        refused(&office.act("say", json!({"text": "x", "key": ""}))),
        422
    );
}

#[test]
fn only_the_author_edits_and_an_admin_may_delete() {
    let mut office = Office::start();
    let event = office.heard("ben", "Tyops");
    let change = json!({"event": event, "text": "Typos", "key": "e"});
    assert_eq!(refused(&office.act("edit", change.clone())), 403);
    office.be("ben").does("edit", change);
    assert_eq!(office.talk()["messages"][0]["edited"], true);
    let mine = office.be("ada").say("From the admin");
    let gone = json!({"event": mine["event"], "key": "f"});
    assert_eq!(refused(&office.be("ben").act("remove", gone)), 403);
    office
        .be("ada")
        .does("remove", json!({"event": event, "key": "g"}));
    assert_eq!(office.talk()["messages"][0]["kind"], "deleted");
    assert_eq!(office.talk()["messages"][0]["text"], "");
}

#[test]
fn a_reaction_is_given_and_taken_back() {
    let mut office = Office::start();
    let event = office.heard("ben", "Done");
    office.does(
        "react",
        json!({"event": event, "reaction": "🎉", "key": "1"}),
    );
    let given = office.talk()["messages"][0]["reactions"].clone();
    assert_eq!(
        (&given[0]["key"], &given[0]["count"]),
        (&json!("🎉"), &json!(1))
    );
    office.does(
        "react",
        json!({"event": event, "reaction": "🎉", "key": "2"}),
    );
    assert_eq!(office.talk()["messages"][0]["reactions"], json!([]));
}

#[test]
fn an_answer_in_a_thread_reaches_those_who_follow_it() {
    let mut office = Office::start();
    let root = office.heard("ben", "Who has the key?");
    office.say_with("Me", json!({"thread": root}));
    let told = office.be("ben").props("/activity");
    assert_eq!(told["notices"][0]["kind"], "answer");
    let path = format!("/c/{}?thread={root}", office.harbour);
    let shown = office.props(&path);
    assert_eq!(
        texts(&shown["thread"]["messages"]),
        ["Who has the key?", "Me"]
    );
    assert_eq!(shown["thread"]["following"], true);

    office.does("follow", json!({"event": root, "on": false}));
    assert_eq!(office.props(&path)["thread"]["following"], false);
}

#[test]
fn an_answer_also_sent_to_the_channel_stands_in_both() {
    let mut office = Office::start();
    let root = office.heard("ben", "Lunch?");
    office.say_with("Yes", json!({"thread": root, "everywhere": true}));
    let talk = office.talk();
    let again = &talk["messages"][1];
    assert_eq!(again["text"], "Yes");
    assert_eq!(again["thread"], json!(null));
    assert_eq!(again["quote"]["words"], "Lunch?");
}

#[test]
fn a_mention_counts_and_is_listed_under_activity() {
    let mut office = Office::start();
    office.say("Please look, @ben");
    office.say("nobody here is @benjamin");
    office.be("ben");
    assert_eq!(office.talk()["room"]["mentions"], 1);
    assert_eq!(office.app.badge().expect("a number"), 1);
    let found = office.props("/activity");
    assert_eq!(found["notices"][0]["words"], "Please look, @ben");
    assert_eq!(found["notices"][1], json!(null));
}

#[test]
fn reading_clears_the_count_and_unread_brings_it_back() {
    let mut office = Office::start();
    let event = office.heard("ben", "News");
    assert_eq!(office.talk()["room"]["unread"], 1);
    office.does("seen", json!({"event": event}));
    assert_eq!(office.talk()["room"]["unread"], 0);
    office.does("unread", json!({"event": event}));
    assert_eq!(office.talk()["room"]["unread"], 1);
    assert_eq!(office.talk()["head"]["flagged"], event);
    let marks = json!({"marks": [{"room": office.harbour, "event": event}]});
    assert_eq!(refused(&office.post("/seen", marks)), 200);
    assert_eq!(office.talk()["room"]["unread"], 0);
}

#[test]
fn a_draft_waits_until_it_is_sent() {
    let mut office = Office::start();
    office.does("draft", json!({"text": "half a thought"}));
    assert_eq!(office.talk()["head"]["draft"], "half a thought");
    assert_eq!(office.talk()["room"]["draft"], true);
    assert_eq!(office.talk()["room"]["said"], "half a thought");
    assert_eq!(office.be("ben").talk()["head"]["draft"], "");
    office.be("ada").say("a whole thought");
    assert_eq!(office.talk()["room"]["draft"], false);
}

#[test]
fn a_file_is_sent_kept_and_offered() {
    let mut office = Office::start();
    office
        .app
        .stand_ins()
        .attach("plan.pdf", "application/pdf", b"berths");
    office.say("The plan");
    let message = office.talk()["messages"][0].clone();
    assert_eq!(message["kind"], "file");
    assert_eq!(message["file"]["name"], "plan.pdf");
    assert_eq!(message["text"], "The plan");
    office
        .app
        .stand_ins()
        .attach("tide.pdf", "application/pdf", b"tides");
    office.say("");
    assert_eq!(office.talk()["room"]["said"], "tide.pdf");
}

#[test]
fn a_message_is_passed_on_with_its_author() {
    let mut office = Office::start();
    let event = office.heard("ben", "Tide at six");
    let other = office.room("watch", &["ada"]);
    let wanted = json!({"events": [event], "to": [other], "text": "fyi", "key": "p"});
    crate::kit::value(office.act("forward", wanted));
    let shown = office.props(&format!("/c/{other}"));
    assert_eq!(texts(&shown["messages"]), ["fyi\n> *ben*\n> Tide at six"]);
}

#[test]
fn a_chat_i_have_answered_is_not_unread() {
    let mut office = Office::start();
    office.heard("ben", "Who brings the cake?");
    let unread = |props: &acloud::serde_json::Value| props["frame"]["rooms"][0]["unread"].clone();
    assert_eq!(unread(&office.props("/")), 1);
    office.say("I do");
    assert_eq!(unread(&office.props("/")), 0);
    assert_eq!(office.app.badge().expect("a number"), 0);

    let event = office.heard("ben", "Great");
    office.does("unread", json!({"event": event}));
    office.say("And candles");
    let talk = office.talk();
    assert_eq!(talk["head"]["flagged"], json!(null));
    assert_eq!(talk["head"]["read_up_to"], talk["head"]["latest"]);
    assert_eq!(talk["room"]["unread"], 0);
}

#[test]
fn an_important_message_is_marked_for_everybody_until_it_is_deleted() {
    let mut office = Office::start();
    let sent = office.say_with("The pier is closed", json!({"level": "urgent"}));
    let wrong = json!({"text": "x", "key": "w", "level": "loud"});
    assert_eq!(refused(&office.act("say", wrong)), 422);
    office.be("ben");
    assert_eq!(office.talk()["messages"][0]["level"], "urgent");
    assert_eq!(office.props("/")["frame"]["rooms"][0]["level"], "urgent");
    office
        .be("ada")
        .does("remove", json!({"event": sent["event"], "key": "gone"}));
    assert_eq!(office.talk()["messages"][0]["level"], "");
}

#[test]
fn an_announcement_is_known_as_one() {
    let mut office = Office::start();
    office.say_with("Season opens", json!({"level": "announcement"}));
    office.be("ben");
    assert_eq!(office.talk()["messages"][0]["level"], "announcement");
}

#[test]
fn an_urgent_message_rings_again_until_it_is_read() {
    let mut office = Office::start();
    let people = json!({"people": ["ben", "cleo", "dario"], "key": "t"});
    let started = value(office.post("/talk", people));
    let way = started["go"].as_str().expect("a way").to_owned();
    for person in ["ben", "cleo", "dario"] {
        office.be(person).post(&format!("{way}/join"), json!({}));
    }
    let mute = json!({"text": "/mute", "key": "m"});
    assert_eq!(
        value(office.post(&format!("{way}/say"), mute))["note"],
        "note.muted"
    );
    office.be("ada");
    let urgent = json!({"text": "Close pier 4", "key": "u", "level": "urgent"});
    value(office.post(&format!("{way}/say"), urgent));
    let again = |office: &mut Office| {
        office.app.stand_ins().notifications.clear();
        office.app.run_job("alarm", r#"{"alarm":1}"#).expect("runs");
        let sent = office.app.stand_ins().notifications.clone();
        let mut people: Vec<String> = sent.into_iter().flat_map(|one| one.0).collect();
        people.sort();
        people
    };
    assert_eq!(again(&mut office), ["ben", "cleo"]);
    let talk = office.be("ben").props(&way);
    let mark = json!({"event": talk["head"]["latest"]});
    assert_eq!(office.post(&format!("{way}/seen"), mark), Answer::Done);
    assert_eq!(again(&mut office), ["cleo"]);
    office.be("cleo").post(&format!("{way}/leave"), json!({}));
    assert!(again(&mut office).is_empty());
}

#[test]
fn an_urgent_message_in_a_channel_rings_nobody_again() {
    let mut office = Office::start();
    office.say_with("Close pier 4", json!({"level": "urgent"}));
    office.app.stand_ins().notifications.clear();
    office
        .app
        .run_job("alarm", r#"{"alarm":1}"#)
        .expect("nothing to do");
    assert!(office.app.stand_ins().notifications.is_empty());
}

#[test]
fn who_calls_the_whole_team_makes_nobody_follow_the_conversation() {
    let mut office = Office::start();
    for (words, follows) in [
        ("@team the tide turns", false),
        ("@ben the tide turns", true),
    ] {
        let said = office.say(words);
        let root = said["event"].as_str().expect("an event").to_owned();
        let path = format!("/c/{}?thread={root}", office.harbour);
        office.be("ben");
        assert_eq!(
            office.props(&path)["thread"]["following"],
            follows,
            "{words}"
        );
        office.be("ada");
    }
}
