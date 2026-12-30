use acloud::db;
use acloud::events::platform;
use acloud::farewell::GivenTo;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::prelude::Json;
use acloud::search::Entry;
use acloud::serde_json::{Value, json};
use acloud::testing::TestApp;

use crate::kit::{Office, go};
use crate::linked::{file_of, link};
use crate::pier::Pier;

impl Office {
    fn settle_down(&mut self) {
        while self.app.run_jobs().expect("jobs run") > 0 {}
    }

    fn found_by(&mut self, event: &str) -> Vec<&'static str> {
        let held = self.app.stand_ins();
        let people = ["ada", "ben", "cleo", "dario"];
        people
            .into_iter()
            .filter(|person| held.finds(person, event))
            .collect()
    }

    fn sql(&mut self, text: &'static str) {
        let done = self.app.run(|| db::statement(text).execute().map(drop));
        done.expect("the statement runs");
    }

    fn told(&mut self, text: &str) -> String {
        let said = self.say(text);
        said["event"].as_str().expect("an event").to_owned()
    }

    fn group(&mut self, people: &[&str]) -> String {
        let key = self.key();
        go(self.post(
            "/talk",
            json!({"people": people, "name": "Pier", "key": key}),
        ))
        .trim_start_matches("/c/")
        .to_owned()
    }
}

fn entries(office: &mut Office) -> Vec<Entry> {
    all_in(&mut office.app)
}

fn all_in(app: &mut TestApp) -> Vec<Entry> {
    let (mut all, mut after) = (Vec::new(), None);
    loop {
        let batch = app.search_entries(after, 100).expect("a batch");
        all.extend(batch.entries);
        after = batch.next;
        if after.is_none() {
            return all;
        }
    }
}

#[test]
fn a_message_is_found_by_who_is_in_the_chat_and_leads_to_its_place() {
    let mut office = Office::start();
    let event = office.told("Bring the **oars**");
    assert_eq!(office.found_by(&event), ["ada", "ben"]);
    let answer = office.say_with("Two pairs", json!({"thread": event}));
    let answer = answer["event"].as_str().expect("an event").to_owned();
    let all = entries(&mut office);
    let title = all.iter().find(|one| one.id == event);
    assert_eq!(
        title.map(|one| one.title.as_str()),
        Some("ada: Bring the **oars**")
    );
    let path = |id: &str| {
        all.iter()
            .find(|one| one.id == id)
            .map(|one| one.path.clone())
    };
    let place = format!("/c/{}?at={event}", office.harbour);
    assert_eq!(path(&event), Some(place.clone()));
    assert_eq!(path(&answer), Some(format!("{place}&thread={event}")));
}

#[test]
fn editing_deleting_and_bringing_back_count_at_once() {
    let mut office = Office::start();
    let event = office.told("Bring the oars");
    let edit = json!({"event": event, "text": "Bring the sails", "key": "edit"});
    office.does("edit", edit);
    let text = |office: &mut Office| {
        let all = entries(office);
        all.iter().map(|one| one.text.clone()).collect::<String>()
    };
    let now = text(&mut office);
    assert!(now.contains("sails") && !now.contains("oars"), "{now}");
    office.does("remove", json!({"event": event, "key": "gone"}));
    assert!(office.found_by(&event).is_empty());
    office.does("restore", json!({"event": event, "key": "back"}));
    assert_eq!(office.found_by(&event), ["ada", "ben"]);
}

#[test]
fn who_leaves_or_is_shown_out_finds_nothing_from_then_on() {
    let mut office = Office::start();
    let event = office.told("Bring the oars");
    let (action, person) = (office.there("expel"), json!({"person": "ben"}));
    assert_eq!(office.post(&action, person), Answer::Done);
    assert_eq!(office.found_by(&event), ["ada"]);
    office.be("ada").does("leave", json!({}));
    assert!(office.found_by(&event).is_empty());
}

#[test]
fn who_comes_later_finds_only_what_they_may_read() {
    let mut office = Office::start();
    office.harbour = office.be("ada").group(&["ben", "cleo"]);
    let before = office.told("Bring the oars");
    office.does("invite", json!({"people": ["dario"]}));
    let after = office.told("Bring the sails");
    assert_eq!(office.found_by(&before), ["ada", "ben", "cleo"]);
    assert_eq!(office.found_by(&after), ["ada", "ben", "cleo", "dario"]);
    office.does("expel", json!({"person": "ben"}));
    office.does("expel", json!({"person": "cleo"}));
    let without = office.told("The two are out");
    office.does("invite", json!({"people": ["ben"]}));
    office.does("invite", json!({"people": ["cleo"], "past": true}));
    office.settle_down();
    assert_eq!(office.found_by(&before), ["ada", "cleo"]);
    assert_eq!(office.found_by(&after), ["ada", "cleo", "dario"]);
    assert_eq!(office.found_by(&without), ["ada", "cleo", "dario"]);
}

#[test]
fn a_linked_file_never_brings_its_name_into_the_search() {
    let mut office = Office::start();
    let file = file_of(&mut office, "ada", "Salaries.pdf");
    let bare = link(&mut office, &file, "");
    let told = link(&mut office, &file, "Please read");
    assert!(office.found_by(&bare).is_empty());
    assert_eq!(office.found_by(&told), ["ada", "ben"]);
    assert!(!format!("{:?}", entries(&mut office)).contains("Salaries"));
}

#[test]
fn a_person_who_is_gone_finds_nothing_and_the_others_go_on() {
    let mut office = Office::start();
    let event = office.told("Bring the oars");
    office.app.stand_ins().remove_person("ada", GivenTo::Nobody);
    let heard = office.app.deliver(platform::PERSON_REMOVED, "ada");
    heard.expect("it is heard");
    assert_eq!(office.found_by(&event), ["ben"]);
    let next = office.be("ben").told("Still here");
    assert_eq!(office.found_by(&next), ["ben"]);
}

#[test]
fn twenty_thousand_old_messages_are_taken_in_by_small_steps() {
    let mut office = Office::start();
    let first = office.told("Bring the oars");
    let filled = office.app.run(|| {
        db::statement(
        r#"INSERT INTO "said" ("position", "event", "room", "person", "kind", "emote", "text", "shown", "replies", "edited", "redacted", "at")
            SELECT 1000 + n, 'old-' || n, "room", 'ada', 'message', false,
                CASE WHEN n % 1000 = 0 THEN $1 ELSE 'Old words ' || n END,
                true, 0, false, false, now() FROM "conversation", (SELECT jsonb_array_elements_text($2::jsonb)::bigint AS n) numbers"#,
        )
        .bind("rope and tar ".repeat(2400))
        .bind(Json((1..=20_000).collect::<Vec<i64>>()))
        .execute()
        .map(drop)
    });
    filled.expect("the messages are there");
    office.sql(r#"UPDATE "conversation" SET "last" = 21000"#);
    office.sql(r#"DELETE FROM "circle""#);
    office.sql(r#"DELETE FROM "searched""#);
    office.post("/here", json!({"active": true}));
    assert!(office.found_by("old-1").is_empty());
    office.settle_down();
    for event in [first.as_str(), "old-1", "old-1000", "old-20000"] {
        assert_eq!(office.found_by(event), ["ada", "ben"], "{event}");
    }
    assert_eq!(entries(&mut office).len(), 20_001);
}

const HOW: &str = "m.megolm.v1.aes-sha2";

fn seal(pier: &mut Pier, transaction: &str) -> String {
    let line = format!(
        "PUT /rooms/{}/send/m.room.encrypted/{transaction}",
        pier.room
    );
    let content = json!({"algorithm": HOW, "ciphertext": "Zwergmispel"});
    let ada = pier.ada.clone();
    let sent = pier.town.does(&ada, &line, &content);
    let event = sent["event_id"].as_str().expect("an event");
    event.trim_start_matches('$').to_owned()
}

fn settle_pier(pier: &mut Pier) {
    pier.visit(Method::Post, "/here", &json!({"active": true}));
    while pier.town.app.run_jobs().expect("jobs run") > 0 {}
}

#[test]
fn an_encrypted_chat_is_never_in_the_search_and_a_chat_that_becomes_one_leaves_it() {
    let mut pier = Pier::new();
    let address = format!("/c/{}/say", pier.bare());
    let words = json!({"text": "Before the lock", "key": "before"});
    let Answer::Data(said) = pier.visit(Method::Post, &address, &words) else {
        panic!("nothing was said");
    };
    let said: Value = acloud::serde_json::from_str(&said).expect("JSON");
    let before = said["event"].as_str().expect("an event").to_owned();
    assert!(pier.town.app.stand_ins().finds("1", &before));
    let line = format!("PUT /rooms/{}/state/m.room.encryption", pier.room);
    let ada = pier.ada.clone();
    pier.town.does(&ada, &line, &json!({"algorithm": HOW}));
    let sealed = seal(&mut pier, "one");
    for _ in 0..2 {
        for event in [&before, &sealed] {
            for person in ["1", "2"] {
                assert!(!pier.town.app.stand_ins().finds(person, event));
            }
        }
        assert!(all_in(&mut pier.town.app).is_empty());
        settle_pier(&mut pier);
    }
}
