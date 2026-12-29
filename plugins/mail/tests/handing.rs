use acloud::blobs;
use acloud::db::statement;
use acloud::events::platform::PERSON_REMOVED;
use acloud::farewell::GivenTo;
use acloud::host::SettingValue;
use acloud::pages::Answer;
use acloud::secrets;
use acloud::serde_json::{Value, json};
use mail::office;
use mail::smtp::Reach;

use super::connecting::{add, connect, enter, start};
use super::kit::{Post, letter, refused};
use super::leftovers::{filled, left_of};

const HERS: &str = "/?box=left1";

fn goes(post: &mut Post, person: &str, given_to: GivenTo) {
    post.app.stand_ins().remove_person(person, given_to);
    post.app.deliver(PERSON_REMOVED, person).unwrap();
    post.app.run_jobs().unwrap();
}

fn to(person: &str) -> GivenTo {
    GivenTo::Person(person.to_owned())
}

pub fn left_to_ben() -> Post {
    let mut post = Post::start();
    filled(&mut post);
    goes(&mut post, "1", to("2"));
    post.ben();
    post
}

fn mailboxes(post: &mut Post) -> Vec<Value> {
    let rows = post.page("/")["frame"]["mailboxes"].clone();
    rows.as_array().unwrap().clone()
}

fn count(post: &mut Post, text: &'static str) -> i64 {
    let found = post.app.run(|| statement(text).one::<(i64,)>());
    found.unwrap().unwrap().0
}

fn learn(post: &mut Post) {
    while post.ask("/index?box=left1", json!({}))["complete"] != true {}
}

#[test]
fn whom_the_administrator_chose_finds_the_mail_beside_the_own() {
    let mut post = left_to_ben();

    let rows = mailboxes(&mut post);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["id"], Value::Null);
    assert_eq!(rows[1]["id"], "left1");
    assert_eq!(rows[1]["address"], "1@example.org");
    assert!(post.subjects("/").is_empty());
    assert_eq!(post.subjects("/?box=left1&in=all"), ["Boat"]);
    assert_eq!(post.page(HERS)["frame"]["person"], "mailbox:left1");
}

#[test]
fn the_search_finds_what_was_handed_over_and_its_hits_lead_there() {
    let mut post = left_to_ben();
    learn(&mut post);
    assert_eq!(post.subjects("/?box=left1&q=harbour"), ["Boat"]);
    let held = post.app.stand_ins();
    let paths: Vec<String> = held.search.values().map(|one| one.path.clone()).collect();
    drop(held);
    assert!(!paths.is_empty());
    assert!(
        paths.iter().all(|path| path.starts_with("/?box=left1&")),
        "{paths:?}"
    );
}

#[test]
fn new_mail_to_the_old_address_goes_on_to_whom_it_was_given() {
    let mut post = left_to_ben();
    post.arrive("lena@example.com", "Plan", "New plan");
    assert_eq!(post.subjects(HERS), ["Plan", "Boat"]);
    let sent = post.ask(
        "/send?box=left1",
        letter("k", "lena@example.com", "Hello", "Hi"),
    );
    assert!(
        sent["submission"].is_string() || sent["id"].is_string(),
        "{sent}"
    );
    let from = "SELECT blob FROM letter WHERE person = '1' AND subject = 'Hello'";
    let raw = post.app.run(|| {
        let (blob,) = statement(from).one::<(String,)>()?.unwrap_or_default();
        blobs::get(&blob)?.bytes()
    });
    let raw = String::from_utf8(raw.unwrap()).unwrap();
    assert!(
        raw.contains("Ben Cole") && raw.contains("1@example.org"),
        "{raw}"
    );
}

#[test]
fn nothing_the_person_had_set_up_acts_any_longer() {
    let mut post = Post::start();
    filled(&mut post);
    let mut later = letter("late", "lena@example.com", "Later on", "Hi");
    later["send_at"] = json!("2027-01-20T08:00:00Z");
    post.ask("/send", later);
    post.post("/absence", json!({}));
    post.put(
        "/absence",
        json!({"enabled": true, "subject": "Away", "text": "Not here", "start": null, "end": null, "known": false}),
    );
    post.post("/forwards", json!({"address": "ada@private.example"}));
    goes(&mut post, "1", to("2"));

    for table in [
        "SELECT count(*) FROM filter",
        "SELECT count(*) FROM rule",
        "SELECT count(*) FROM destination",
        "SELECT count(*) FROM manner",
        "SELECT count(*) FROM template",
        "SELECT count(*) FROM signature",
        "SELECT count(*) FROM searched",
        "SELECT count(*) FROM snooze",
        "SELECT count(*) FROM outgoing",
        "SELECT count(*) FROM parcel WHERE state = 'waiting'",
    ] {
        assert_eq!(count(&mut post, table), 0, "{table}");
    }
    post.ben();
    assert_eq!(post.subjects(HERS), ["Boat"], "a snoozed mail is back");
    assert_eq!(post.subjects("/?box=left1&in=drafts"), [""; 0]);
}

#[test]
fn nobody_else_opens_it() {
    let mut post = left_to_ben();
    post.app.stand_ins().add_person("3", "Cleo Dahl");
    post.app.sign_in("3", "Cleo Dahl");
    assert_eq!(post.get(HERS), Answer::NotFound);
    assert_eq!(mailboxes(&mut post), [Value::Null; 0]);
    post.delete("/inherited/1");
    assert_eq!(count(&mut post, "SELECT count(*) FROM inherited"), 1);
}

#[test]
fn a_mailbox_at_a_provider_goes_with_its_keys_and_is_not_handed_over() {
    let mut post = start();
    let id = add(&mut post, "ada@web.de");
    enter(&mut post, id, json!({"password": "word"}));
    connect(&mut post);
    post.arrive("lena@example.com", "Boat", "At nine");
    let key = format!("mailbox:{id}");
    assert!(post.app.run(|| secrets::is_set(&key)).unwrap());

    goes(&mut post, "1", to("2"));

    assert_eq!(count(&mut post, "SELECT count(*) FROM connected"), 0);
    assert_eq!(left_of(&mut post, &key), [""; 0]);
    for key in [key, format!("outlet:{id}:465"), format!("outlet:{id}:587")] {
        assert!(!post.app.run(|| secrets::is_set(&key)).unwrap(), "{key}");
    }
    post.ben();
    assert_eq!(mailboxes(&mut post).len(), 2);
}

#[test]
fn a_team_folder_locks_the_mail_and_refuses_what_comes() {
    let mut post = Post::start();
    filled(&mut post);
    goes(&mut post, "1", GivenTo::TeamFolder("9".to_owned()));

    let resting = "SELECT count(*) FROM inherited WHERE owner = '1' AND person = ''
        AND address = '1@example.org'";
    assert_eq!(count(&mut post, resting), 1);
    for (table, left) in [
        ("SELECT count(*) FROM letter WHERE person = '1'", 1),
        ("SELECT count(*) FROM address WHERE person = '1'", 1),
        ("SELECT count(*) FROM filter", 0),
        ("SELECT count(*) FROM writing", 0),
    ] {
        assert_eq!(count(&mut post, table), left, "{table}");
    }
    assert_eq!(post.app.stand_ins().search.len(), 0);
    post.ben();
    assert_eq!(mailboxes(&mut post), [Value::Null; 0]);
    assert_eq!(post.get(HERS), Answer::NotFound);
    for address in ["1@example.org", "1+news@example.org"] {
        let reach = post.app.run(|| office::reach(address)).unwrap();
        assert!(reach == Reach::Unknown, "{address}");
    }
    post.app.deliver(PERSON_REMOVED, "1").unwrap();
    assert_eq!(count(&mut post, resting), 1);
}

#[test]
fn mail_that_was_handed_over_is_locked_too_when_the_heir_leaves_for_a_team_folder() {
    let mut post = left_to_ben();
    goes(&mut post, "2", GivenTo::TeamFolder("9".to_owned()));
    let resting = "SELECT count(*) FROM inherited WHERE person = ''";
    assert_eq!(count(&mut post, resting), 2);
    assert_eq!(
        count(&mut post, "SELECT count(*) FROM letter WHERE person = '1'"),
        1
    );
}

#[test]
fn a_draft_is_given_to_nobody_wherever_it_lies() {
    let mut post = Post::start();
    post.arrive("lena@example.com", "Boat", "At noon");
    for (key, subject) in [("one", "Later"), ("two", "Dropped")] {
        post.ask("/drafts", letter(key, "lena@example.com", subject, "Hi"));
    }
    let row = post.row("/?in=drafts", "Dropped")["id"].clone();
    post.deed("trash", &[row.as_str().unwrap()], "drafts", "");
    post.ask("/send", letter("three", "lena@example.com", "Undone", "Hi"));

    goes(&mut post, "1", to("2"));

    let subjects = "SELECT count(*) FROM letter WHERE person = '1' AND subject <> 'Boat'";
    assert_eq!(count(&mut post, subjects), 0);
    assert_eq!(count(&mut post, "SELECT count(*) FROM writing"), 0);
    assert_eq!(count(&mut post, "SELECT count(*) FROM letter"), 1);
}

#[test]
fn hearing_twice_of_a_farewell_changes_nothing_the_heir_did() {
    let mut post = left_to_ben();
    let filter = json!({"conditions": {"words": "Boat"}, "actions": {"star": true}});
    post.ask("/filters?box=left1", filter);
    post.ask(
        "/drafts?box=left1",
        letter("mine", "lena@example.com", "Mine", "Hi"),
    );
    post.app.deliver(PERSON_REMOVED, "1").unwrap();
    post.app.run_jobs().unwrap();
    assert_eq!(count(&mut post, "SELECT count(*) FROM filter"), 1);
    assert_eq!(post.subjects("/?box=left1&in=drafts"), ["Mine"]);

    post.app.stand_ins().add_person("3", "Cleo Dahl");
    goes(&mut post, "2", to("3"));
    post.app.deliver(PERSON_REMOVED, "1").unwrap();
    post.app.run_jobs().unwrap();
    let hers = "SELECT count(*) FROM inherited WHERE owner = '1' AND person = '3'";
    assert_eq!(count(&mut post, hers), 1);
}

#[test]
fn what_was_learned_from_the_person_is_not_handed_on() {
    let mut post = Post::start();
    filled(&mut post);
    for text in [
        "INSERT INTO mute (person, thread, made_at) VALUES ('1', 'x', now())",
        "INSERT INTO lesson (person, message, address, words, spam) VALUES ('1', 'x', 'x', 'x', true)",
        "INSERT INTO weight (person, address, important) VALUES ('1', 'x', true)",
        "UPDATE preference SET notices = 'all'",
    ] {
        post.app.run(|| statement(text).execute()).unwrap();
    }
    goes(&mut post, "1", to("2"));
    for table in [
        "SELECT count(*) FROM mute",
        "SELECT count(*) FROM lesson",
        "SELECT count(*) FROM weight",
        "SELECT count(*) FROM preference WHERE notices <> 'main'",
    ] {
        assert_eq!(count(&mut post, table), 0, "{table}");
    }
}

#[test]
fn an_empty_mailbox_is_handed_over_for_the_mail_that_still_comes() {
    let mut post = Post::start();
    post.page("/");
    goes(&mut post, "1", to("2"));
    post.arrive("lena@example.com", "Plan", "New plan");
    post.ben();
    assert_eq!(post.subjects(HERS), ["Plan"]);
}

#[test]
fn mail_of_a_domain_no_longer_served_is_handed_over_too() {
    let mut post = Post::start();
    filled(&mut post);
    let other = SettingValue::Text("example.net".to_owned());
    post.app.set_setting("domains", other);
    goes(&mut post, "1", to("2"));
    post.ben();
    assert_eq!(post.subjects("/?box=left1&in=all"), ["Boat"]);
}

#[test]
fn who_never_had_an_address_leaves_nothing() {
    let mut post = Post::start();
    post.app.stand_ins().add_person("3", "Cleo Dahl");
    goes(&mut post, "3", to("2"));
    assert_eq!(count(&mut post, "SELECT count(*) FROM inherited"), 0);
}

#[test]
fn what_was_handed_over_goes_on_or_ends_with_the_next_farewell() {
    let mut post = left_to_ben();
    post.app.stand_ins().add_person("3", "Cleo Dahl");
    goes(&mut post, "2", to("3"));
    post.app.sign_in("3", "Cleo Dahl");
    assert_eq!(post.subjects("/?box=left1&in=all"), ["Boat"]);

    goes(&mut post, "3", GivenTo::Nobody);
    assert_eq!(left_of(&mut post, "1"), [""; 0]);
    assert_eq!(count(&mut post, "SELECT count(*) FROM inherited"), 0);
    assert_eq!(post.app.stand_ins().search.len(), 0);
}

#[test]
fn who_is_gone_too_gets_nothing() {
    let mut post = Post::start();
    filled(&mut post);
    post.app.stand_ins().remove_person("2", GivenTo::Nobody);
    goes(&mut post, "1", to("2"));
    assert_eq!(left_of(&mut post, "1"), [""; 0]);
}

#[test]
fn whoever_got_the_mail_can_delete_all_of_it() {
    let mut post = left_to_ben();
    post.delete("/inherited/1");
    post.app.run_jobs().unwrap();
    assert_eq!(mailboxes(&mut post), [Value::Null; 0]);
    assert_eq!(left_of(&mut post, "1"), [""; 0]);
    assert_eq!(
        count(&mut post, "SELECT count(*) FROM address WHERE person = '1'"),
        0
    );
}

#[test]
fn nothing_the_heir_set_up_there_acts_after_the_heir_is_gone_too() {
    let mut post = left_to_ben();
    let mut later = letter("late", "lena@example.com", "Later on", "Hi");
    later["send_at"] = json!("2027-01-20T08:00:00Z");
    post.ask("/send?box=left1", later);
    post.ask(
        "/filters?box=left1",
        json!({"conditions": {"words": "Boat"}, "actions": {"star": true}}),
    );
    post.put(
        "/absence?box=left1",
        json!({"enabled": true, "subject": "Away", "text": "Not here", "start": null, "end": null, "known": false}),
    );
    assert_eq!(
        count(&mut post, "SELECT count(*) FROM filter WHERE person = '1'"),
        1
    );
    post.app.stand_ins().add_person("3", "Cleo Dahl");
    goes(&mut post, "2", to("3"));
    for table in [
        "SELECT count(*) FROM filter",
        "SELECT count(*) FROM manner",
        "SELECT count(*) FROM outgoing",
        "SELECT count(*) FROM parcel WHERE state = 'waiting'",
    ] {
        assert_eq!(count(&mut post, table), 0, "{table}");
    }
}

#[test]
fn mail_that_was_handed_over_is_forwarded_to_nobody() {
    let mut post = left_to_ben();
    let answer = post.post(
        "/forwards?box=left1",
        json!({"address": "ben@private.example"}),
    );
    refused(answer);
    assert_eq!(count(&mut post, "SELECT count(*) FROM destination"), 0);
}

#[test]
fn a_mail_that_should_have_left_already_does_not_leave_later() {
    let mut post = Post::start();
    filled(&mut post);
    let mut later = letter("late", "lena@example.com", "Later on", "Hi");
    later["send_at"] = json!("2027-01-20T08:00:00Z");
    post.ask("/send", later);
    for late in [
        "UPDATE outgoing SET send_at = now() - interval '1 hour'",
        "UPDATE parcel SET send_at = now() - interval '1 hour' WHERE state = 'waiting'",
    ] {
        post.app.run(|| statement(late).execute()).unwrap();
    }
    goes(&mut post, "1", to("2"));
    let waiting = "SELECT count(*) FROM parcel WHERE state = 'waiting'";
    assert_eq!(count(&mut post, waiting), 0);
    let sent = "SELECT count(*) FROM parcel WHERE state <> 'waiting' AND subject = 'Later on'";
    assert_eq!(count(&mut post, sent), 0);
}
