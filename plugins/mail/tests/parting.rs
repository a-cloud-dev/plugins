use acloud::db::statement;
use acloud::events::platform::PERSON_REMOVED;
use acloud::farewell::GivenTo;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use super::connecting::{accounts, add, allow, connect, enter, start};
use super::kit::{Post, refused};

const KEYS: [&str; 3] = ["mailbox:ID", "outlet:ID:465", "outlet:ID:587"];

fn count(post: &mut Post, text: &'static str) -> i64 {
    let found = post.app.run(|| statement(text).one::<(i64,)>());
    found.unwrap().unwrap().0
}

fn filled(post: &mut Post) -> i64 {
    let id = add(post, "ada@web.de");
    enter(post, id, json!({"password": "word"}));
    connect(post);
    post.whose = Some(id);
    post.arrive("lena@example.com", "Boat", "At nine");
    post.whose = None;
    for key in KEYS {
        let key = key.replace("ID", &id.to_string());
        assert!(post.app.run(|| acloud::secrets::is_set(&key)).unwrap());
    }
    id
}

fn is_gone(post: &mut Post, id: i64) {
    post.app.run_jobs().unwrap();
    assert_eq!(count(post, "SELECT count(*) FROM connected"), 0);
    assert_eq!(count(post, "SELECT count(*) FROM letter"), 0);
    assert_eq!(
        count(
            post,
            "SELECT count(*) FROM shelf WHERE person LIKE 'mailbox:%'"
        ),
        0
    );
    for key in KEYS {
        let key = key.replace("ID", &id.to_string());
        assert!(!post.app.run(|| acloud::secrets::is_set(&key)).unwrap());
    }
}

#[test]
fn disconnecting_takes_the_copies_and_the_password_away() {
    let mut post = start();
    let id = filled(&mut post);
    post.delete(&format!("/mailboxes/{id}"));
    assert_eq!(accounts(&mut post), Vec::<Value>::new());
    is_gone(&mut post, id);
}

#[test]
fn thirty_days_after_switching_off_copies_and_password_go_together() {
    let mut post = start();
    let id = filled(&mut post);
    let rested = |days: i64| {
        move || {
            let text = "UPDATE connected SET resting_since = now() - $1 * interval '1 day'";
            statement(text).bind(days).execute()
        }
    };
    allow(&mut post, "off");
    post.app.run_job("sweep", "").unwrap();
    assert_eq!(
        count(
            &mut post,
            "SELECT count(*) FROM connected WHERE resting_since IS NOT NULL"
        ),
        1
    );

    post.app.run(rested(29)).unwrap();
    allow(&mut post, "own");
    post.app.run_job("sweep", "").unwrap();
    assert_eq!(
        count(
            &mut post,
            "SELECT count(*) FROM connected WHERE resting_since IS NULL"
        ),
        1
    );

    allow(&mut post, "off");
    post.app.run(rested(29)).unwrap();
    post.app.run_job("sweep", "").unwrap();
    assert_eq!(count(&mut post, "SELECT count(*) FROM letter"), 1);
    post.app.run(rested(31)).unwrap();
    post.app.run_job("sweep", "").unwrap();
    is_gone(&mut post, id);
}

#[test]
fn a_mailbox_nobody_finished_connecting_is_forgotten() {
    let mut post = start();
    add(&mut post, "ada@web.de");
    let old = "UPDATE connected SET made_at = now() - interval '25 hours'";
    post.app.run(|| statement(old).execute()).unwrap();
    post.app.run_job("sweep", "").unwrap();
    assert_eq!(accounts(&mut post), Vec::<Value>::new());
}

#[test]
fn an_open_mailbox_takes_a_new_password_but_no_other_person_or_server() {
    let mut post = start();
    let id = filled(&mut post);
    let other = json!({"password": "word", "login": "eve@web.de"});
    refused(enter(&mut post, id, other));
    let same = json!({"password": "new", "login": "ada@web.de"});
    assert_eq!(enter(&mut post, id, same), Answer::Done);
    assert_eq!(accounts(&mut post)[0]["login"], "ada@web.de");

    let open = "UPDATE connected SET server = 'imap.example.net'";
    post.app.run(|| statement(open).execute()).unwrap();
    let other =
        json!({"password": "word", "server": "imap.evil.example", "outlet": "smtp.example.net"});
    refused(enter(&mut post, id, other));
}

fn registered(post: &mut Post) -> usize {
    let held = || acloud::sharing::accessible("preference", "view");
    post.app.run(held).unwrap().len()
}

#[test]
fn a_disconnected_mailbox_leaves_nothing_registered() {
    let mut post = start();
    let id = filled(&mut post);
    post.page("/");
    let before = registered(&mut post);
    post.delete(&format!("/mailboxes/{id}"));
    assert_eq!((before, registered(&mut post)), (2, 1));
}

#[test]
fn a_mailbox_that_went_at_night_is_unregistered_with_the_next_visit() {
    let mut post = start();
    filled(&mut post);
    post.page("/");
    allow(&mut post, "off");
    let long = "UPDATE connected SET resting_since = now() - interval '31 days'";
    post.app.run(|| statement(long).execute()).unwrap();
    post.app.run_job("sweep", "").unwrap();
    assert_eq!(count(&mut post, "SELECT count(*) FROM connected"), 0);

    while post.ask("/index", json!({}))["complete"] != true {}

    assert_eq!(registered(&mut post), 1);
    assert_eq!(count(&mut post, "SELECT count(*) FROM preference"), 1);
}

#[test]
fn a_person_who_never_came_back_takes_the_settings_of_the_night_along() {
    let mut post = start();
    filled(&mut post);
    let old = "UPDATE connected SET resting_since = now() - interval '31 days'";
    allow(&mut post, "off");
    post.app.run(|| statement(old).execute()).unwrap();
    post.app.run_job("sweep", "").unwrap();
    post.app.stand_ins().remove_person("1", GivenTo::Nobody);
    post.app.deliver(PERSON_REMOVED, "1").unwrap();
    assert_eq!(count(&mut post, "SELECT count(*) FROM preference"), 0);
}
