use acloud::db;
use acloud::events::platform::PERSON_REMOVED;
use acloud::farewell::GivenTo;
use acloud::pages::Answer;
use acloud::prelude::Json;
use acloud::serde_json::json;
use acloud::sharing::{Resource, revoke};

use crate::kit::{Office, go, refused, value};

impl Office {
    fn work(&mut self) {
        while self.app.run_jobs().expect("jobs run") > 0 {}
    }

    fn pulse(&mut self, person: &str) {
        let beat = self.be(person).post("/here", json!({"active": true}));
        assert_eq!(beat, Answer::Done);
        self.work();
    }

    fn sees(&mut self, person: &str, event: &str) -> bool {
        self.app.stand_ins().finds(person, event)
    }

    fn number(&mut self, count: &'static str) -> i64 {
        let found = self.app.run(|| db::statement(count).one::<(i64,)>());
        found.expect("a number").map_or(0, |(count,)| count)
    }

    fn change(&mut self, text: &'static str) {
        let done = self.app.run(|| db::statement(text).execute().map(drop));
        done.expect("the statement runs");
    }

    fn crowd(&mut self, name: &str, from: u32, to: u32) -> Vec<String> {
        let people: Vec<String> = (from..to).map(|at| format!("{name}-{at}")).collect();
        for person in &people {
            self.app.stand_ins().add_person(person, person);
        }
        people
    }

    fn channel(&mut self, name: &str, people: &[String]) -> String {
        let wanted =
            json!({"name": name, "topic": "", "people": people, "listed": true, "key": name});
        let way = go(self.be("ada").post("/channels", wanted));
        way.trim_start_matches("/c/").to_owned()
    }

    fn loses_its_share(&mut self, person: &'static str) {
        self.be("ada");
        let done = self.app.run(move || {
            let gates = [
                ("searched", r#"SELECT "id" FROM "searched""#),
                ("circle", r#"SELECT "id" FROM "circle""#),
            ];
            for (kind, all) in gates {
                for (id,) in db::statement(all).rows::<(i64,)>()? {
                    let gate = Resource::new("chat", kind, id);
                    for share in gate.shares().unwrap_or_default() {
                        if share.grantee == acloud::sharing::Grantee::User(person.to_owned()) {
                            revoke(share.id)?;
                        }
                    }
                }
            }
            Ok(())
        });
        done.expect("the share is gone");
    }
}

const UNSETTLED: &str = r#"SELECT count(*) FROM "searched" WHERE NOT "settled""#;
const OPEN: &str = r#"SELECT count(*) FROM "searched" s JOIN "conversation" t ON t."room" = s."room"
    WHERE s."open" AND t."name" = 'pier'"#;

#[test]
fn an_invitation_that_fails_gives_nobody_the_search() {
    let mut office = Office::start();
    let event = office.heard("ada", "Bring the oars");
    let wanted = json!({"people": ["cleo", "does-not-exist"], "past": true});
    assert_ne!(refused(&office.act("invite", wanted)), 200);
    assert!(!office.sees("cleo", &event));
    office.pulse("ada");
    assert!(!office.sees("cleo", &event));
    office.does("invite", json!({"people": ["cleo"], "past": true}));
    office.work();
    assert!(office.sees("cleo", &event));
}

#[test]
fn a_person_with_many_chats_is_forgotten_in_all_of_them() {
    let mut office = Office::start();
    let people = office.crowd("crew", 0, 20);
    for number in 0..60 {
        office.channel(&format!("pier-{number}"), &people);
    }
    let gone = &people[0];
    office.app.stand_ins().remove_person(gone, GivenTo::Nobody);
    let heard = office.app.deliver(PERSON_REMOVED, gone);
    heard.expect("it is heard");
    office.work();
    let left =
        r#"SELECT count(*) FROM "membership" WHERE "person" = 'crew-0' AND "state" <> 'gone'"#;
    assert_eq!(office.number(left), 0);
}

#[test]
fn many_people_come_and_a_large_team_takes_somebody_in_at_once() {
    let mut office = Office::start();
    let people = office.crowd("crew", 0, 150);
    office.harbour = office.channel("pier", &people);
    let late = office.crowd("late", 0, 20);
    office.does("invite", json!({"people": late}));
    let inside =
        r#"SELECT count(*) FROM "membership" WHERE "state" = 'join' AND "person" LIKE 'late-%'"#;
    assert_eq!(office.number(inside), 20);
}

#[test]
fn somebody_leaves_a_full_chat_while_another_one_waits_for_the_search() {
    let mut office = Office::start();
    let first = office.crowd("crew", 0, 180);
    office.harbour = office.channel("pier", &first);
    let event = office.heard("ada", "Bring the oars");
    let second = office.crowd("next", 0, 19);
    office.does("invite", json!({"people": second, "past": true}));
    office.work();
    assert!(office.sees("next-18", &event));
    office.change(
        r#"UPDATE "membership" SET "person" = 'cleo', "name" = 'cleo' WHERE "person" = 'crew-7'"#,
    );
    office.change(r#"UPDATE "searched" SET "settled" = false"#);
    office.be("ada").does("leave", json!({}));
    assert!(!office.sees("ada", &event));
    office.pulse("crew-1");
    assert!(!office.sees("crew-7", &event));
    assert!(office.sees("cleo", &event) && office.sees("crew-1", &event));
}

#[test]
fn who_was_shown_out_while_the_chat_was_too_large_finds_nothing_when_it_shrinks() {
    let mut office = Office::start();
    let people = office.crowd("crew", 0, 188);
    office.harbour = office.channel("pier", &people);
    let event = office.heard("ada", "Bring the oars");
    let more = office.crowd("next", 0, 11);
    office.does("invite", json!({"people": more}));
    office.work();
    assert!(office.sees("crew-3", &event));
    let action = office.there("join");
    assert_eq!(office.be("cleo").post(&action, json!({})), Answer::Done);
    office.work();
    assert_eq!(office.number(OPEN), 0);
    assert!(!office.sees("crew-4", &event));
    office.be("ada").does("expel", json!({"person": "crew-3"}));
    office.work();
    assert_eq!(office.number(OPEN), 0);
    for number in 0..10 {
        let person = format!("next-{number}");
        office.does("expel", json!({"person": person}));
    }
    office.work();
    assert_eq!(office.number(OPEN), 1);
    assert!(!office.sees("crew-3", &event));
    assert!(office.sees("crew-4", &event));
}

#[test]
fn what_the_platform_refuses_to_take_away_gets_a_new_place() {
    let mut office = Office::start();
    let people = json!([{"id": "ben", "name": "ben"}, {"id": "cleo", "name": "cleo"}]);
    let team =
        json!({"name": "Crew", "about": "", "general": "General", "people": people, "key": "crew"});
    let way = go(office.post("/teams", team));
    way.trim_start_matches("/c/")
        .clone_into(&mut office.harbour);
    let event = office.heard("ada", "Bring the oars");
    office.does("role", json!({"person": "ben", "role": "admin"}));
    let team = office.number(r#"SELECT "id" FROM "team""#);
    office.post(
        &format!("/teams/{team}/owner"),
        json!({"person": "ben", "owner": true}),
    );
    office.loses_its_share("ben");
    assert!(office.sees("cleo", &event) && !office.sees("ben", &event));
    office.be("ben");
    let gone = value(office.post(&format!("/teams/{team}/remove"), json!({"person": "cleo"})));
    assert_eq!(gone["note"], json!(null));
    assert!(!office.sees("cleo", &event));
    office.work();
    assert!(!office.sees("cleo", &event));
    assert!(office.sees("ada", &event) && office.sees("ben", &event));
    office.pulse("ada");
    let owed = r#"SELECT count(*) FROM "owed""#;
    assert_eq!((office.number(owed), office.number(UNSETTLED)), (0, 0));
}

#[test]
fn who_cannot_repair_the_search_leaves_the_turn_to_somebody_who_can() {
    let mut office = Office::start();
    let event = office.heard("ada", "Bring the oars");
    office.loses_its_share("ben");
    assert!(!office.sees("ben", &event));
    office.change(r#"UPDATE "searched" SET "settled" = false, "tried" = NULL"#);
    office.pulse("ben");
    assert!(!office.sees("ben", &event));
    office.pulse("ada");
    assert!(office.sees("ben", &event));
}

#[test]
fn hearing_twice_that_a_person_is_gone_leaves_the_others_their_search() {
    let mut office = Office::start();
    let event = office.heard("ada", "Bring the oars");
    office.loses_its_share("ben");
    office.app.stand_ins().remove_person("ada", GivenTo::Nobody);
    for _ in 0..2 {
        let heard = office.app.deliver(PERSON_REMOVED, "ada");
        heard.expect("it is heard");
    }
    office.work();
    office.pulse("ben");
    assert!(office.sees("ben", &event));
}

#[test]
fn the_search_goes_on_at_the_right_place_when_a_chat_got_a_new_one() {
    let mut office = Office::start();
    let first = office.harbour.clone();
    office.heard("ada", "Bring the oars");
    let done = office.app.run(|| {
        db::statement(
            r#"INSERT INTO "said" ("position", "event", "room", "person", "kind", "emote", "text", "shown", "replies", "edited", "redacted", "at")
                SELECT 1000 + n, 'old-' || n, "room", 'ada', 'message', false, 'Old', true, 0, false, false, now()
                FROM "conversation", (SELECT jsonb_array_elements_text($1::jsonb)::bigint AS n) numbers"#,
        )
        .bind(Json((1..=300).collect::<Vec<i64>>()))
        .execute()
        .map(drop)
    });
    done.expect("the messages are there");
    let second = office.room("pier", &["ada", "ben"]);
    let event = office.heard_in(&second, "ada", "Bring the sails");
    office.work();
    let begun = office.app.search_entries(None, 100).expect("a batch");
    assert!(begun.next.is_some());
    office.change(r#"DELETE FROM "searched" WHERE "id" = (SELECT min("id") FROM "searched")"#);
    let (mut after, mut found) = (begun.next, Vec::new());
    while let Some(next) = after {
        let batch = office.app.search_entries(Some(next), 100).expect("a batch");
        found.extend(batch.entries.into_iter().map(|entry| entry.id));
        after = batch.next;
    }
    assert!(found.contains(&event), "{first} is gone, {second} is not");
}

#[test]
fn walking_in_and_out_of_a_full_chat_never_opens_its_search_again() {
    let mut office = Office::start();
    let people = office.crowd("crew", 0, 189);
    office.harbour = office.channel("pier", &people);
    let more = office.crowd("next", 0, 10);
    office.does("invite", json!({"people": more}));
    assert_eq!(office.number(OPEN), 1);
    let (into, out) = (office.there("join"), office.there("leave"));
    for _ in 0..2 {
        assert_eq!(office.be("cleo").post(&into, json!({})), Answer::Done);
        assert_eq!(office.number(OPEN), 0);
        assert_eq!(office.be("cleo").post(&out, json!({})), Answer::Done);
        assert_eq!(office.number(OPEN), 0);
    }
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
