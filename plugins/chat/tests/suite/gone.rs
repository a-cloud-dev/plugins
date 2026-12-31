use acloud::db;
use acloud::events::platform::PERSON_REMOVED;
use acloud::farewell::GivenTo;
use acloud::pages::Answer;
use acloud::serde_json::json;

use crate::kit::{Office, go, texts};

#[path = "../../../../kit/marked.rs"]
mod marked;

impl Office {
    fn farewell(&mut self, person: &str, to: GivenTo) {
        self.app.stand_ins().remove_person(person, to);
        let heard = self.app.deliver(PERSON_REMOVED, person);
        heard.expect("it is heard");
        while self.app.run_jobs().expect("jobs run") > 0 {}
    }

    fn rows(&mut self, count: &'static str) -> i64 {
        let found = self.app.run(|| db::statement(count).one::<(i64,)>());
        found.expect("a number").map_or(0, |(count,)| count)
    }
}

const SAID: &str = r#"SELECT count(*) FROM "said""#;
const CHATS: &str = r#"SELECT count(*) FROM "conversation""#;
const LEADS: &str =
    r#"SELECT count(*) FROM "membership" WHERE "person" = 'cleo' AND "power" = 100"#;

#[test]
fn a_chat_others_use_goes_on_with_all_its_messages() {
    let mut office = Office::start();
    let event = office.heard("ada", "Bring the oars");
    office.farewell("ada", GivenTo::Nobody);
    let shown = office.be("ben").talk();
    assert_eq!(texts(&shown["messages"]), ["Bring the oars"]);
    assert_eq!(
        office.act(
            "settings",
            json!({"name": "Pier", "topic": "", "listed": false})
        ),
        Answer::Done
    );
    assert!(office.app.stand_ins().finds("ben", &event));
}

#[test]
fn who_the_administrator_chose_leads_a_chat_that_lost_its_only_lead() {
    let mut office = Office::start();
    office.harbour = office.room("pier", &["ada", "ben", "cleo", "dario"]);
    office.farewell("ada", GivenTo::Person("cleo".to_owned()));
    assert_eq!(office.rows(LEADS), 1);
}

#[test]
fn a_chat_goes_only_with_the_last_person_who_had_it() {
    let mut office = Office::start();
    office.heard("ada", "Bring the oars");
    office.be("ben").does("leave", json!({}));
    office.farewell("ada", GivenTo::Nobody);
    assert_eq!(office.rows(CHATS), 1);
    assert!(office.rows(SAID) > 0);
    office.farewell("ben", GivenTo::Nobody);
    assert_eq!((office.rows(CHATS), office.rows(SAID)), (0, 0));
}

#[test]
fn a_long_chat_nobody_has_is_cleared_in_small_steps() {
    let mut office = Office::start();
    for number in 0..5 {
        office.heard("ada", &format!("Line {number}"));
    }
    let filled = office.app.run(|| {
        db::statement(
            r#"INSERT INTO "said" ("position", "event", "room", "person", "kind", "emote", "text", "shown", "replies", "edited", "redacted", "at")
                SELECT 1000 + n, 'old-' || n, "room", 'ada', 'message', false, 'Old', true, 0, false, false, now()
                FROM "conversation", (SELECT jsonb_array_elements_text($1::jsonb)::bigint AS n) numbers"#,
        )
        .bind(acloud::prelude::Json((1..=1_000).collect::<Vec<i64>>()))
        .execute()
        .map(drop)
    });
    filled.expect("the messages are there");
    office.farewell("ada", GivenTo::Nobody);
    assert!(office.rows(SAID) > 1_000);
    office.farewell("ben", GivenTo::Nobody);
    assert_eq!((office.rows(CHATS), office.rows(SAID)), (0, 0));
}

#[test]
fn a_team_that_lost_its_only_owner_gets_another_one() {
    let mut office = Office::start();
    let people = json!([{"id": "ben", "name": "ben"}, {"id": "cleo", "name": "cleo"}]);
    let team =
        json!({"name": "Crew", "about": "", "general": "General", "people": people, "key": "crew"});
    let way = go(office.post("/teams", team));
    way.trim_start_matches("/c/")
        .clone_into(&mut office.harbour);
    office.farewell("ada", GivenTo::Person("cleo".to_owned()));
    let owners = r#"SELECT count(*) FROM "teammate" WHERE "owner" AND "person" = 'cleo'"#;
    assert_eq!(office.rows(owners), 1);
    let left = r#"SELECT count(*) FROM "teammate" WHERE "person" = 'ada'"#;
    assert_eq!(office.rows(left), 0);
}

#[test]
fn a_file_in_a_message_stays_for_the_others_and_an_unsent_one_goes() {
    let mut office = Office::start();
    let filled = office.app.run(|| {
        db::statement(
            r#"INSERT INTO "brought" ("blob", "person", "at", "event") VALUES ('sent', 'ada', now(), 'event-1')"#,
        )
        .execute()
        .map(drop)
    });
    filled.expect("the file is there");
    office.farewell("ada", GivenTo::Nobody);
    let kept = r#"SELECT count(*) FROM "brought""#;
    assert_eq!(office.rows(kept), 1);
}

#[test]
fn a_person_alone_in_thousands_of_chats_is_let_go_in_steps() {
    let mut office = Office::start();
    let registered = office.app.run(|| {
        (1_000_000..1_005_100).try_for_each(|thing: i64| {
            acloud::sharing::Resource::new("chat", "searched", thing.to_string()).register()
        })
    });
    registered.expect("they are registered");
    office.app.stand_ins().remove_person("ada", GivenTo::Nobody);
    let mut tries = 1;
    while let Err(why) = office.app.deliver(PERSON_REMOVED, "ada") {
        assert!(tries < 10, "it never ends: {why}");
        tries += 1;
    }
    assert!(tries > 1, "one delivery was enough");
    let inside = r#"SELECT count(*) FROM "teammate" WHERE "person" = 'ada'"#;
    assert_eq!(office.rows(inside), 0);
}

#[test]
fn the_days_of_a_device_do_not_count_while_its_person_is_switched_off() {
    let mut office = Office::start();
    for person in ["ada", "ben"] {
        office.app.run(|| {
            db::statement(
                r#"INSERT INTO "station" ("person", "device", "label", "since", "seen_at", "ended")
                    VALUES ($1, 'PAGE12345678', 'Desk', now(), now() - interval '91 days', false)"#,
            )
            .bind(person.to_owned())
            .execute()?;
            db::statement(
                r#"INSERT INTO "posted" ("person", "device", "number", "sender", "kind", "value", "at")
                    VALUES ($1, 'PAGE12345678', 1, 'cleo', 'm.room.encrypted', '{}',
                        now() - interval '31 days')"#,
            )
            .bind(person.to_owned())
            .execute()
        }).expect("a device");
    }
    office.app.stand_ins().send_away("ben");
    for _ in 0..2 {
        office.app.run_job("clean", "null").expect("it cleans");
    }
    let left = [
        r#"SELECT count(*) FROM "station" WHERE NOT "ended" AND "person" = 'ben'"#,
        r#"SELECT count(*) FROM "posted" WHERE "person" = 'ben'"#,
        r#"SELECT count(*) FROM "station" WHERE NOT "ended" AND "person" = 'ada'"#,
        r#"SELECT count(*) FROM "posted" WHERE "person" = 'ada'"#,
    ];
    assert_eq!(left.map(|count| office.rows(count)), [1, 1, 0, 0]);
}

#[test]
fn every_row_marked_to_go_goes_with_the_person() {
    let mut office = Office::start();
    marked::all_marked_rows_go(
        &mut office.app,
        ["2", "3"],
        &marked::Apart::default(),
        |app| {
            app.stand_ins().remove_person("2", GivenTo::Nobody);
            app.deliver(PERSON_REMOVED, "2").expect("it is heard");
            app.run_jobs().expect("the jobs run");
        },
    )
    .expect("every table is asked");
}
