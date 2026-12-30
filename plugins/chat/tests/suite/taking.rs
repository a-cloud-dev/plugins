use acloud::events::platform::PERSON_REMOVED;
use acloud::farewell::GivenTo;
use acloud::pages::Answer;
use acloud::serde_json::json;

use crate::kit::{Office, go};
use crate::settling::UNSETTLED;

#[test]
fn the_search_goes_from_a_long_chat_to_the_start_of_the_next_one() {
    let mut office = Office::start();
    office.said_much(300);
    let second = office.room("pier", &["ada", "ben"]);
    let event = office.heard_in(&second, "ada", "Bring the sails");
    office.work();
    let (mut after, mut found) = (None, Vec::new());
    loop {
        let batch = office.app.search_entries(after, 100).expect("a batch");
        found.extend(batch.entries.into_iter().map(|entry| entry.id));
        after = batch.next;
        if after.is_none() {
            break;
        }
    }
    assert!(found.contains(&event) && found.contains(&"old-300".to_owned()));
}

const CLEO_LEAVES: &str = r#"UPDATE "membership" SET "state" = 'leave' WHERE "person" = 'cleo'"#;
const TAKES: &str =
    r#"UPDATE "searched" SET "settled" = false, "takes" = true, "stirred" = '', "tried" = NULL"#;

impl Office {
    fn cleo_left_and_nobody_took_her_search(&mut self) {
        self.does("invite", json!({"people": ["cleo"], "past": true}));
        self.work();
        self.change(CLEO_LEAVES);
        self.change(TAKES);
    }
}

#[test]
fn nothing_new_reaches_a_search_that_is_still_to_be_taken_away() {
    let mut office = Office::start();
    office.cleo_left_and_nobody_took_her_search();
    office.change(r#"UPDATE "searched" SET "tried" = now()"#);
    let event = office.heard("ada", "Bring the oars");
    office.work();
    assert!(!office.sees("cleo", &event));
    let all = office.app.search_entries(None, 100).expect("a batch");
    assert!(all.entries.iter().all(|entry| entry.id != event));
    office.change(r#"UPDATE "searched" SET "tried" = NULL"#);
    office.pulse("ada");
    assert!(!office.sees("cleo", &event));
    assert!(office.sees("ada", &event) && office.sees("ben", &event));
}

#[test]
fn whoever_writes_settles_the_search_of_the_chat() {
    let mut office = Office::start();
    office.cleo_left_and_nobody_took_her_search();
    let event = office.heard("ben", "Bring the oars");
    assert_eq!(office.number(UNSETTLED), 0);
    office.work();
    assert!(!office.sees("cleo", &event) && office.sees("ada", &event));
}

#[test]
fn everybody_in_the_chat_may_take_a_search_away() {
    let mut office = Office::start();
    let event = office.heard("ada", "Bring the oars");
    office.loses_its_share("ben");
    office.be("ada");
    office.cleo_left_and_nobody_took_her_search();
    office.work();
    office.loses_its_share("ben");
    office.pulse("ben");
    assert!(!office.sees("cleo", &event));
    assert!(office.sees("ada", &event) && office.sees("ben", &event));
}

#[test]
fn a_new_channel_with_195_people_is_in_the_search() {
    let mut office = Office::start();
    let people = office.crowd("crew", 0, 194);
    office.harbour = office.channel("pier", &people);
    let event = office.heard("ada", "Bring the oars");
    office.work();
    assert!(office.sees("crew-7", &event));
}

#[test]
fn who_set_a_change_off_stays_known_when_something_else_follows() {
    let mut office = Office::start();
    office.does("invite", json!({"people": ["cleo"]}));
    office.change(r#"UPDATE "searched" SET "settled" = false, "stirred" = 'ada'"#);
    office
        .app
        .stand_ins()
        .remove_person("cleo", GivenTo::Nobody);
    let heard = office.app.deliver(PERSON_REMOVED, "cleo");
    heard.expect("it is heard");
    office.work();
    let known = r#"SELECT count(*) FROM "searched" WHERE "stirred" = 'ada'"#;
    assert_eq!(office.number(known), 1);
}

#[test]
fn a_search_that_is_not_yet_cleared_never_makes_a_done_change_look_failed() {
    let mut office = Office::start();
    office.does("invite", json!({"people": ["cleo", "dario"], "past": true}));
    office.does("role", json!({"person": "ben", "role": "admin"}));
    office.work();
    office.said_much(55_000);
    office.loses_its_share("ben");
    office.be("ben").does("expel", json!({"person": "cleo"}));
    let left = r#"SELECT count(*) FROM "membership" WHERE "person" = 'cleo' AND "state" = 'join'"#;
    assert_eq!(office.number(left), 0);
}

#[test]
fn the_update_looks_at_every_chat_from_before_once_more() {
    let mut office = Office::start();
    office.does("invite", json!({"people": ["cleo"], "past": true}));
    let event = office.heard("ada", "Bring the oars");
    office.work();
    office.change(CLEO_LEAVES);
    office.pulse("ada");
    assert!(office.sees("cleo", &event));
    let update = include_str!("../../migrations/0025_crowded.sql");
    let at = update.find("UPDATE").expect("the update");
    office.change(update[at..].trim_end().trim_end_matches(';'));
    office.pulse("ada");
    office.work();
    assert!(!office.sees("cleo", &event));
    assert!(office.sees("ada", &event) && office.sees("ben", &event));
}

#[test]
fn an_interrupted_clearing_goes_on_with_the_next_member() {
    let mut office = Office::start();
    let event = office.heard("ada", "Bring the oars");
    office.cleo_left_and_nobody_took_her_search();
    office.change(r#"UPDATE "searched" SET "upto" = 0"#);
    office.work();
    let left = r#"SELECT "upto" FROM "searched" WHERE "settled" = false"#;
    assert_eq!(office.number(left), 0);
    office.pulse("ben");
    office.work();
    assert!(!office.sees("cleo", &event));
    assert!(office.sees("ada", &event) && office.sees("ben", &event));
}

#[test]
fn a_call_rings_and_settles_only_the_search_of_its_own_chat() {
    let mut office = Office::start();
    let talk = go(office.post("/talk", json!({"people": ["ben"], "key": "talk"})));
    office.room("pier", &["ada", "ben"]);
    office.work();
    office.change(r#"UPDATE "searched" SET "settled" = false, "stirred" = 'ada'"#);
    let enter = format!("{}/enter", talk.replace("/c/", "/call/"));
    assert_eq!(office.post(&enter, json!({})), Answer::Done);
    let rung = r#"SELECT count(*) FROM "seat" WHERE "person" = 'ben' AND "state" = 'rung'"#;
    assert_eq!(office.number(rung), 1);
    assert_eq!(office.number(UNSETTLED), 2);
}

fn sources(folder: &std::path::Path) -> Vec<std::path::PathBuf> {
    let entries = std::fs::read_dir(folder).expect("a folder");
    let paths = entries.map(|entry| entry.expect("an entry").path());
    paths
        .flat_map(|path| match path.is_dir() {
            true => sources(&path),
            false => vec![path],
        })
        .collect()
}

#[test]
fn only_one_file_gives_and_takes_rights() {
    let all = sources(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"));
    let gives = |path: &std::path::PathBuf| {
        let text = std::fs::read_to_string(path).expect("a source");
        let calls = [
            ".register()",
            ".register_shared(",
            ".share(&",
            "revoke(",
            ".unregister(",
        ];
        calls.iter().any(|call| text.contains(call))
    };
    let mut found: Vec<String> = all
        .into_iter()
        .filter(gives)
        .filter_map(|path| Some(path.file_name()?.to_str()?.to_owned()))
        .collect();
    found.sort();
    assert_eq!(found, ["departed.rs", "granting.rs"]);
}
