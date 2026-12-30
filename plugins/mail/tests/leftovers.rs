use acloud::Error;
use acloud::db::statement;
use acloud::events::platform::PERSON_REMOVED;
use acloud::farewell::GivenTo;
use acloud::search::{self, Entry};
use acloud::serde_json::{Value, from_str, json};

use crate::kit::{Post, letter, text};

pub fn filled(post: &mut Post) -> String {
    let map = [("map.png", "image/png", &b"picture"[..])];
    let id = post.arrive_with("lena@example.com", "Boat", "The harbour at noon", &map);
    post.learn();
    post.ask("/labels", json!({"name": "Trips", "colour": "blue"}));
    post.ask("/searched", json!({"words": "harbour"}));
    let filter = json!({"conditions": {"subject": "x"}, "actions": {"read": true}});
    post.ask("/filters", filter);
    post.ask("/drafts", letter("one", "lena@example.com", "Later", "Hi"));
    post.post(
        "/templates",
        json!({"name": "Hello", "subject": "", "body": text("Hi")}),
    );
    post.post("/block", json!({"address": "bad@example.com", "on": true}));
    post.get(&format!("/?open={id}&files=1"));
    post.deed("snooze", &[&id], "inbox", "2027-06-01T08:00:00Z");
    id
}

pub fn left_of(post: &mut Post, owner: &str) -> Vec<String> {
    let schema: Value = from_str(include_str!("../migrations/schema.json")).unwrap();
    let tables = schema["tables"].as_array().unwrap().iter();
    let is_owned = |table: &&Value| {
        let columns = table["columns"].as_array().unwrap();
        columns.iter().any(|column| column["name"] == "person")
    };
    let names = tables
        .filter(is_owned)
        .map(|table| table["name"].as_str().unwrap().to_owned());
    let names: Vec<String> = names.collect();
    let left = post.app.run(|| {
        let mut left = Vec::new();
        for table in names {
            let rows = format!("SELECT count(*) FROM \"{table}\" WHERE person = $1");
            let rows = statement(rows.leak()).bind(owner.to_owned());
            if rows.one::<(i64,)>()? != Some((0,)) {
                left.push(table);
            }
        }
        Ok::<_, Error>(left)
    });
    left.expect("the tables are read")
}

fn removed(post: &mut Post, person: &str) {
    post.app.stand_ins().remove_person(person, GivenTo::Nobody);
    post.app.deliver(PERSON_REMOVED, person).unwrap();
    post.app.run_jobs().unwrap();
}

fn leave_behind(post: &mut Post, ids: &[String]) {
    let page = "SELECT id FROM preference WHERE person = '1'";
    let left = post.app.run(|| {
        let (preference,) = statement(page).one::<(i64,)>()?.unwrap_or_default();
        let entries = ids.iter().map(|id| Entry {
            id: id.clone(),
            about: vec![acloud::Subject::new("preference", preference)],
            title: "Boat".to_owned(),
            text: "harbour".to_owned(),
            path: "/".to_owned(),
            changed_at: acloud::Timestamp::now(),
        });
        search::put(&entries.collect::<Vec<_>>())?;
        let words =
            "INSERT INTO searched (person, words) VALUES ('77', 'harbour') ON CONFLICT DO NOTHING";
        statement(words).execute()
    });
    left.expect("leftovers of an earlier version");
}

fn number_after(post: &mut Post, more: i64) -> i64 {
    let highest = "SELECT max(id) FROM letter";
    let highest = post.app.run(|| statement(highest).one::<(i64,)>());
    highest.unwrap().unwrap().0 + more
}

fn an_hour_later(post: &mut Post) {
    let earlier = "UPDATE leftover SET noted_at = noted_at - interval '61 minutes'";
    post.app.run(|| statement(earlier).execute()).unwrap();
}

fn swept(post: &mut Post) {
    for _ in 0..3 {
        post.app.run_job("sweep", "null").unwrap();
        an_hour_later(post);
        post.app.run_jobs().unwrap();
    }
}

fn entries(post: &mut Post) -> usize {
    post.app.stand_ins().search.len()
}

#[test]
fn nothing_of_a_removed_person_stays() {
    let mut post = Post::start();
    filled(&mut post);
    assert!(left_of(&mut post, "1").len() > 10);
    assert!(entries(&mut post) > 0);

    removed(&mut post, "1");

    assert_eq!(left_of(&mut post, "1"), [""; 0]);
    assert_eq!(entries(&mut post), 0);
}

#[test]
fn a_removed_person_takes_nothing_from_the_others() {
    let mut post = Post::start();
    filled(&mut post);
    let before = (left_of(&mut post, "1"), entries(&mut post));
    removed(&mut post, "2");
    assert_eq!((left_of(&mut post, "1"), entries(&mut post)), before);
}

#[test]
fn what_people_removed_earlier_left_behind_goes_once() {
    let mut post = Post::start();
    let gone = post.arrive("lena@example.com", "Gone", "Text");
    filled(&mut post);
    let kept = entries(&mut post);
    post.deed("trash", &[&gone], "inbox", "");
    post.deed("delete", &[&gone], "trash", "");
    let beyond = number_after(&mut post, 1).to_string();
    leave_behind(&mut post, &[gone.clone(), beyond.clone()]);
    let left = entries(&mut post);

    swept(&mut post);
    assert_eq!(left_of(&mut post, "77"), [""; 0]);
    assert_eq!(entries(&mut post), left - 1);
    let letters =
        "INSERT INTO letter (person, talk, blob, size, arrived_at, subject, topic, sender,
        address, recipients, copies, files, preview, shape)
        SELECT person, talk, blob, size, arrived_at, subject, topic, sender, address, recipients,
        copies, files, preview, shape FROM letter ORDER BY id DESC LIMIT 1 RETURNING id";
    let lost = post.app.run(|| {
        let (id,) = statement(letters).one::<(i64,)>()?.unwrap_or_default();
        statement("DELETE FROM letter WHERE id = $1")
            .bind(id)
            .execute()?;
        Ok::<_, Error>(id)
    });
    assert_eq!(lost.unwrap().to_string(), beyond);
    post.arrive("lena@example.com", "New", "Text");
    post.learn();
    swept(&mut post);
    assert!(!post.app.stand_ins().search.contains_key(&beyond));
    assert!(entries(&mut post) >= kept);

    leave_behind(&mut post, std::slice::from_ref(&gone));
    swept(&mut post);
    assert!(post.app.stand_ins().search.contains_key(&gone), "once");
    assert_eq!(left_of(&mut post, "77"), ["searched"]);
}

#[test]
fn a_person_who_is_switched_off_or_in_the_time_of_grace_keeps_everything() {
    let mut post = Post::start();
    filled(&mut post);
    let before = (left_of(&mut post, "1"), entries(&mut post));
    post.ben();
    post.app.stand_ins().people.clear();

    swept(&mut post);
    post.arrive("lena@example.com", "While away", "Text");
    swept(&mut post);

    assert_eq!((left_of(&mut post, "1"), entries(&mut post)), before);
}

#[test]
fn whoever_left_any_other_trace_keeps_the_words() {
    for trace in [
        "INSERT INTO ledger (person, seq) VALUES ('77', 0)",
        "INSERT INTO address (domain, local, person, main) VALUES ('example.org', 'x', '77', true)",
        "INSERT INTO shelf (person, name, kind, validity, next_uid, seq, total, unread)
         VALUES ('77', 'x', '', 1, 1, 0, 0, 0)",
    ] {
        let mut post = Post::start();
        post.page("/");
        leave_behind(&mut post, &[]);
        post.app.run(|| statement(trace).execute()).unwrap();
        swept(&mut post);
        assert!(
            left_of(&mut post, "77").contains(&"searched".to_owned()),
            "{trace}"
        );
    }
}

#[test]
fn many_leftovers_go_in_small_pieces() {
    let mut post = Post::start();
    post.page("/");
    let first: i64 = post
        .arrive("lena@example.com", "Boat", "Text")
        .parse()
        .unwrap();
    let far =
        "INSERT INTO letter (id, person, talk, blob, size, arrived_at, subject, topic, sender,
        address, recipients, copies, files, preview, shape) OVERRIDING SYSTEM VALUE
        SELECT id + 1300, person, talk, blob, size, arrived_at, subject, topic, sender, address,
        recipients, copies, files, preview, shape FROM letter";
    post.app.run(|| statement(far).execute()).unwrap();
    let ids: Vec<String> = (1..=1200).map(|more| (first + more).to_string()).collect();
    ids.chunks(400)
        .for_each(|some| leave_behind(&mut post, some));

    post.app.run_job("sweep", "null").unwrap();
    an_hour_later(&mut post);
    let steps = std::iter::from_fn(|| {
        post.app.run_job("mend", "{}").unwrap();
        Some(entries(&mut post))
    });
    let steps: Vec<usize> = steps.take(4).collect();

    assert_eq!(steps, [1200, 701, 201, 0]);
}

#[test]
fn nothing_goes_while_mail_knows_nobody() {
    let mut post = Post::start();
    post.page("/");
    leave_behind(&mut post, &["5".to_owned()]);
    let nobody = "DELETE FROM preference";
    post.app.run(|| statement(nobody).execute()).unwrap();

    swept(&mut post);

    assert_eq!(left_of(&mut post, "77"), ["searched"]);
    assert_eq!(entries(&mut post), 1);
}

#[test]
fn a_mail_that_is_just_being_saved_is_no_leftover() {
    let mut post = Post::start();
    post.page("/");
    let id = post.arrive("lena@example.com", "Boat", "Text");
    leave_behind(&mut post, &["1000".to_owned(), id]);
    let newest = "INSERT INTO letter (id, person, talk, blob, size, arrived_at, subject, topic,
        sender, address, recipients, copies, files, preview, shape) OVERRIDING SYSTEM VALUE
        SELECT 1001, person, talk, blob, size, arrived_at, subject, topic, sender, address,
        recipients, copies, files, preview, shape FROM letter";
    post.app.run(|| statement(newest).execute()).unwrap();

    post.app.run_job("sweep", "null").unwrap();
    post.app.run_jobs().unwrap();
    post.app.run_job("sweep", "null").unwrap();
    post.app.run_job("mend", "{}").unwrap();
    post.app.run_job("mend", "{}").unwrap();
    post.app.run_job("mend", "{}").unwrap();
    assert!(post.app.stand_ins().search.contains_key("1000"));

    swept(&mut post);
    assert!(!post.app.stand_ins().search.contains_key("1000"));
}
