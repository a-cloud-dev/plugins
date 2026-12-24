use std::sync::atomic::{AtomicUsize, Ordering};

use crate::kit::{Office, go, refused, texts, value};
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_str, json};
use acloud::testing::{Session, TestApp};

const EACH: usize = 40;
const ROOMS: usize = 50;
const MANY: usize = 120;

fn talk(office: &mut Office, people: &[&str], key: &str) -> String {
    go(office.post("/talk", json!({"people": people, "key": key})))
}

fn told(office: &mut Office) -> Vec<(Vec<String>, String)> {
    office.pass_time();
    let mut held = office.app.stand_ins();
    let sent = std::mem::take(&mut held.notifications);
    sent.into_iter()
        .map(|(people, note)| (people, note.kind))
        .collect()
}

fn write(session: &Session, who: &str, way: &str, done: &AtomicUsize) {
    let mut app = session.open().expect("a session");
    app.sign_in(who, who);
    for at in 0..EACH {
        let words = json!({"text": format!("{who} {at}"), "key": format!("{who}-{at}")});
        let answer = app.visit(Method::Post, &format!("{way}/say"), &words);
        assert!(matches!(answer, Answer::Data(_)), "{who} {at}: {answer:?}");
    }
    done.fetch_add(1, Ordering::SeqCst);
}

fn after(app: &mut TestApp, way: &str, cursor: u64) -> Vec<Value> {
    let path = format!("{way}?after={cursor}");
    match app.visit(Method::Get, &path, &json!({})) {
        Answer::Page(screen) => {
            let props: Value = from_str(&screen.props).expect("properties are JSON");
            props["messages"].as_array().cloned().unwrap_or_default()
        }
        other => panic!("{path} showed {other:?}"),
    }
}

#[test]
fn who_reads_on_while_two_write_misses_no_message() {
    let mut office = Office::start();
    let way = format!("/c/{}", office.harbour);
    let sessions = [office.app.session(), office.app.session()];
    let done = AtomicUsize::new(0);
    let mut seen: Vec<(u64, String)> = Vec::new();
    std::thread::scope(|scope| {
        for (session, who) in sessions.iter().zip(["ada", "ben"]) {
            let (way, done) = (&way, &done);
            scope.spawn(move || write(session, who, way, done));
        }
        let mut cursor = 0;
        loop {
            let is_over = done.load(Ordering::SeqCst) == 2;
            let found = after(&mut office.app, &way, cursor);
            for message in &found {
                cursor = message["cursor"].as_u64().expect("a cursor");
                let text = message["text"].as_str().unwrap_or_default();
                seen.push((cursor, text.to_owned()));
            }
            if is_over && found.is_empty() {
                break;
            }
        }
    });
    assert!(seen.is_sorted_by(|one, next| one.0 < next.0));
    for who in ["ada", "ben"] {
        let own: Vec<String> = seen
            .iter()
            .filter(|(_, text)| text.starts_with(who))
            .map(|(_, text)| text.clone())
            .collect();
        let sent: Vec<String> = (0..EACH).map(|at| format!("{who} {at}")).collect();
        assert_eq!(own, sent);
    }
}

#[test]
fn nobody_waits_for_a_writer_in_another_room() {
    let mut office = Office::start();
    let held = office.harbour.clone();
    let rooms: Vec<String> = (0..ROOMS)
        .map(|at| office.room(&format!("berth-{at}"), &["ben"]))
        .collect();
    let sessions: Vec<Session> = rooms.iter().map(|_| office.app.session()).collect();
    office
        .app
        .run(|| {
            acloud::db::statement(
                r#"UPDATE "conversation" SET "last" = "last" + 1 WHERE "room" = $1"#,
            )
            .bind(held)
            .execute()?;
            std::thread::scope(|scope| {
                for (room, session) in rooms.iter().zip(&sessions) {
                    scope.spawn(move || write_once(session, room));
                }
            });
            Ok(())
        })
        .expect("one room is being written to");
    office.be("ben");
    for room in &rooms {
        let shown = office.props(&format!("/c/{room}"));
        assert_eq!(texts(&shown["messages"]), ["Hello"]);
    }
}

#[test]
fn a_person_in_very_many_rooms_sees_each_of_them_once() {
    let mut office = Office::start();
    let before = office.talk()["frame"]["rooms"].as_array().map(Vec::len);
    for at in 0..MANY {
        office.room(&format!("berth-{at}"), &["ada"]);
    }
    let shown = office.talk();
    let rooms = shown["frame"]["rooms"].as_array().expect("rooms");
    let ids: std::collections::HashSet<&str> = rooms
        .iter()
        .filter_map(|room| room["id"].as_str())
        .collect();
    assert_eq!(rooms.len(), ids.len());
    assert_eq!(Some(rooms.len()), before.map(|known| known + MANY));
}

fn write_once(session: &Session, room: &str) {
    let mut app = session.open().expect("a session");
    app.sign_in("ben", "ben");
    let words = json!({"text": "Hello", "key": room});
    let answer = app.visit(Method::Post, &format!("/c/{room}/say"), &words);
    assert!(matches!(answer, Answer::Data(_)), "{room}: {answer:?}");
}

#[test]
fn who_comes_later_reads_the_past_of_a_channel_and_not_of_a_group() {
    let mut office = Office::start();
    let group = talk(&mut office, &["ben", "dario"], "g");
    for way in [group.clone(), format!("/c/{}", office.harbour)] {
        let words = json!({"text": "Before", "key": office.key()});
        value(office.post(&format!("{way}/say"), words));
        let more = json!({"people": ["cleo"]});
        assert_eq!(office.post(&format!("{way}/invite"), more), Answer::Done);
        let words = json!({"text": "After", "key": office.key()});
        value(office.post(&format!("{way}/say"), words));
        office.be("cleo").post(&format!("{way}/join"), json!({}));
        let shown = office.props(&way);
        let expected: &[&str] = if way == group {
            &["After"]
        } else {
            &["Before", "After"]
        };
        assert_eq!(texts(&shown["messages"]), expected);
        assert_eq!(shown["room"]["unread"], 1);
        office.be("ada");
    }
    office.be("cleo");
    let found = office.props("/search?query=Before");
    assert_eq!(found["hits"].as_array().map(Vec::len), Some(1));
}

#[test]
fn two_people_have_one_chat_even_after_one_has_left() {
    let mut office = Office::start();
    let first = talk(&mut office, &["ben"], "a");
    assert_eq!(talk(&mut office, &["ben"], "b"), first);
    office.be("ben").post(&format!("{first}/join"), json!({}));
    assert_eq!(talk(&mut office, &["ada"], "a"), first);
    assert_eq!(office.props(&first)["room"]["name"], "ada");
    office.post(&format!("{first}/leave"), json!({}));
    assert_eq!(office.status(&first), 404);
    assert_eq!(talk(&mut office, &["ada"], "c"), first);
    assert_eq!(office.props(&first)["room"]["invited"], false);
}

#[test]
fn the_bell_rings_for_direct_words_and_mentions_and_not_for_who_wants_none() {
    let mut office = Office::start();
    let direct = talk(&mut office, &["ben"], "a");
    office.be("ben").post(&format!("{direct}/join"), json!({}));
    office.be("ada");
    told(&mut office);
    value(office.post(&format!("{direct}/say"), json!({"text": "Hi", "key": "1"})));
    assert_eq!(
        told(&mut office),
        [(vec!["ben".to_owned()], "message".to_owned())]
    );
    office.say("To all of you");
    assert_eq!(told(&mut office), []);
    office.say("Look, @ben");
    assert_eq!(
        told(&mut office),
        [(vec!["ben".to_owned()], "mention".to_owned())]
    );
    let quiet = json!({"notify": "nothing"});
    office.be("ben").does("notify", quiet);
    office.be("ada").say("Look, @ben");
    assert_eq!(told(&mut office), []);
    assert_eq!(office.be("ben").talk()["room"]["unread"], 0);
}

#[test]
fn who_has_read_a_message_already_and_nobody_after_a_deletion_hears_the_bell() {
    let mut office = Office::start();
    let direct = talk(&mut office, &["ben"], "a");
    office.be("ben").post(&format!("{direct}/join"), json!({}));
    let say = |office: &mut Office, key: &str| {
        let words = json!({"text": "Hi", "key": key});
        value(office.be("ada").post(&format!("{direct}/say"), words))["event"].clone()
    };
    told(&mut office);
    let read = say(&mut office, "1");
    let mark = json!({"event": read});
    assert_eq!(
        office.be("ben").post(&format!("{direct}/seen"), mark),
        Answer::Done
    );
    assert_eq!(told(&mut office), []);
    let gone = json!({"event": say(&mut office, "2"), "key": "gone"});
    assert_eq!(office.post(&format!("{direct}/remove"), gone), Answer::Done);
    assert_eq!(told(&mut office), []);
    say(&mut office, "3");
    assert_eq!(told(&mut office).len(), 1);
}

#[test]
fn a_room_keeps_somebody_who_may_change_it() {
    let mut office = Office::start();
    let down = json!({"person": "ada", "role": "member"});
    assert_eq!(refused(&office.act("role", down.clone())), 422);
    office.does("role", json!({"person": "ben", "role": "admin"}));
    office.does("role", down);
    assert_eq!(refused(&office.act("expel", json!({"person": "ben"}))), 403);
    office.be("ben").does("expel", json!({"person": "ada"}));
    assert_eq!(office.be("ada").props("/")["frame"]["rooms"], json!([]));
}

#[test]
fn a_file_is_let_go_with_the_last_message_that_carries_it() {
    let mut office = Office::start();
    let blob = office
        .app
        .stand_ins()
        .attach("plan.pdf", "application/pdf", b"berths");
    let event = office.say("The plan")["event"].clone();
    let other = office.room("watch", &["ada"]);
    let wanted = json!({"events": [event], "to": [other], "text": "fyi", "key": "p"});
    value(office.act("forward", wanted));
    let kept = |office: &mut Office| {
        let held = office.app.stand_ins();
        held.blob(&blob.id).is_some_and(|(_, kept)| kept)
    };
    office.does("remove", json!({"event": event, "key": "x"}));
    assert_eq!(office.talk()["messages"][0]["file"], json!(null));
    assert!(kept(&mut office));
    let way = format!("/c/{other}");
    let shown = office.props(&way);
    let passed = shown["messages"]
        .as_array()
        .and_then(|all| all.last().cloned());
    let gone = json!({"event": passed.expect("a message")["id"], "key": "y"});
    assert_eq!(office.post(&format!("{way}/remove"), gone), Answer::Done);
    assert!(kept(&mut office));
    office.pass_time();
    assert!(!kept(&mut office));
}

#[test]
fn a_changed_message_is_found_by_its_new_words_only() {
    let mut office = Office::start();
    let event = office.say("Crane at noon")["event"].clone();
    office.does(
        "edit",
        json!({"event": event, "text": "Ferry at 100%", "key": "e"}),
    );
    let count = |office: &mut Office, query: &str| {
        let shown = office.props(&format!("/search?query={query}"));
        shown["hits"].as_array().map(Vec::len)
    };
    assert_eq!(count(&mut office, "Crane"), Some(0));
    assert_eq!(count(&mut office, "100%25"), Some(1));
    assert_eq!(count(&mut office, "%25%25"), Some(0));
}
