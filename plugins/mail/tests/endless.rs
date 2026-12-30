use acloud::db::statement;
use acloud::serde_json::{Value, json};

use super::crowded::double;
use super::kit::Post;
use super::spam_known::{LENA, befriend};

const ALL: i64 = 8192;

fn endless() -> (Post, String) {
    let mut post = Post::start();
    post.arrive("tom@example.net", "Harbour", "Hello");
    double(&mut post, "Harbour", 13);
    let talk = count(&mut post, "SELECT max(talk) FROM letter");
    (post, talk.to_string())
}

fn count(post: &mut Post, sql: &'static str) -> i64 {
    let found = post.app.run(|| statement(sql).one::<(i64,)>());
    found.unwrap().unwrap().0
}

fn within(post: &mut Post, kind: &str) -> i64 {
    let kind = kind.to_owned();
    let found = post.app.run(|| {
        let sql = "SELECT count(*) FROM slot s JOIN shelf f ON f.id = s.folder \
                   WHERE f.person = '1' AND f.kind = $1";
        statement(sql).bind(kind).one::<(i64,)>()
    });
    found.unwrap().unwrap().0
}

fn change(post: &mut Post, sql: &'static str) {
    post.app.run(|| statement(sql).execute()).unwrap();
}

fn follow(post: &mut Post) {
    for job in &mut post.app.stand_ins().jobs {
        job.run_at = None;
    }
    post.app.run_jobs().unwrap();
}

#[test]
fn putting_away_reaches_the_oldest_mail_and_the_trash_is_emptied_to_its_end() {
    let (mut post, row) = endless();
    let undo = post.deed("archive", &[&row], "inbox", "");
    follow(&mut post);
    assert_eq!(
        (within(&mut post, "inbox"), within(&mut post, "archive")),
        (0, ALL)
    );
    assert_ne!(undo["rest"], "");
    post.deed("read", &[&row], "archive", "");
    post.deed("trash", &[&row], "archive", "");
    follow(&mut post);
    assert_eq!(within(&mut post, "trash"), ALL);
    let is_complete =
        |post: &mut Post| post.ask("/empty", json!({"place": "trash"}))["complete"] == true;
    assert!((0..30).any(|_| is_complete(&mut post)));
    assert_eq!(count(&mut post, "SELECT count(*) FROM letter"), 0);
}

#[test]
fn a_long_conversation_is_deleted_for_good_to_its_end() {
    let mut post = Post::start();
    post.arrive("tom@example.net", "Harbour", "Hello");
    double(&mut post, "Harbour", 11);
    change(
        &mut post,
        "UPDATE slot SET folder = (SELECT id FROM shelf WHERE person = '1' AND kind = 'trash')",
    );
    let row = count(&mut post, "SELECT max(talk) FROM letter").to_string();
    let undo = post.deed("delete", &[&row], "trash", "");
    assert_ne!(undo["rest"], "");
    follow(&mut post);
    assert_eq!(count(&mut post, "SELECT count(*) FROM letter"), 0);
}

#[test]
fn a_long_conversation_leaves_the_trash_by_itself_when_its_time_is_over() {
    let mut post = Post::start();
    post.arrive("tom@example.net", "Harbour", "Hello");
    double(&mut post, "Harbour", 11);
    change(
        &mut post,
        "UPDATE slot SET since = since - interval '31 days', \
         folder = (SELECT id FROM shelf WHERE person = '1' AND kind = 'trash')",
    );
    post.app.run_job("sweep", "null").unwrap();
    post.app.run_jobs().unwrap();
    assert_eq!(count(&mut post, "SELECT count(*) FROM letter"), 0);
}

#[test]
fn old_mail_in_the_trash_goes_although_newer_mail_of_the_conversation_stays() {
    let (mut post, _) = endless();
    change(
        &mut post,
        "UPDATE slot SET folder = (SELECT id FROM shelf WHERE person = '1' AND kind = 'trash') \
         WHERE letter IN (SELECT id FROM letter ORDER BY arrived_at LIMIT 100)",
    );
    assert_eq!(within(&mut post, "trash"), 100);
    let done = post.ask("/empty", json!({"place": "trash"}));
    assert_eq!(done["complete"], true);
    assert_eq!(
        (within(&mut post, "trash"), within(&mut post, "inbox")),
        (0, ALL - 100)
    );
}

#[test]
fn undo_calls_off_what_has_not_followed_yet() {
    let (mut post, row) = endless();
    let undo = post.deed("archive", &[&row], "inbox", "");
    assert_eq!(post.ask("/undo", undo), json!({"whole": true}));
    follow(&mut post);
    assert_eq!(within(&mut post, "inbox"), ALL);
    let undo = post.deed("archive", &[&row], "inbox", "");
    follow(&mut post);
    assert_eq!(post.ask("/undo", undo), json!({"whole": false}));
    let undo = json!({"rest": "2/abc"});
    assert_eq!(post.ask("/undo", undo), json!({"whole": false}));
}

#[test]
fn a_snoozed_conversation_leaves_and_comes_back_whole() {
    let (mut post, row) = endless();
    let until = acloud::Timestamp::now().unix_seconds() + 86_400;
    let until = acloud::Timestamp::from_unix_seconds(until).to_string();
    let undo = post.deed("snooze", &[&row], "inbox", &until);
    assert_eq!(within(&mut post, "inbox"), 0);
    post.post("/undo", undo);
    assert_eq!(within(&mut post, "inbox"), ALL);
}

#[test]
fn a_deleted_label_leaves_the_oldest_mail_too() {
    let (mut post, row) = endless();
    let label = post.ask("/labels", json!({"name": "Boats", "colour": "blue"}));
    let word = label["keyword"].as_str().unwrap().to_owned();
    post.deed("label", &[&row], "inbox", &format!("+{word}"));
    follow(&mut post);
    let left = "SELECT count(*) FROM slot WHERE keywords @> '[\"boats\"]'::jsonb";
    assert_eq!(count(&mut post, left), ALL);
    let path = format!("/labels/{word}");
    assert_eq!(Post::told(post.delete(&path)), json!({"rest": true}));
    follow(&mut post);
    assert_eq!(count(&mut post, left), 0);
}

fn spammed(post: &mut Post) -> Vec<(String, i64)> {
    let sql = "SELECT l.address, count(*) FROM letter l JOIN slot s ON s.letter = l.id \
               JOIN shelf f ON f.id = s.folder WHERE f.kind = 'spam' GROUP BY 1 ORDER BY 1";
    let found = post.app.run(|| statement(sql).rows::<(String, i64)>());
    found.unwrap()
}

#[test]
fn old_mail_of_a_friend_stays_when_the_strangers_go_to_spam() {
    let (mut post, row) = endless();
    befriend(&mut post);
    change(
        &mut post,
        "UPDATE letter SET address = 'lena@example.com' \
         WHERE id IN (SELECT id FROM letter ORDER BY arrived_at LIMIT 100)",
    );
    let undo = post.deed("spam", &[&row], "inbox", "");
    assert_eq!(undo["learned"].as_array().map(Vec::len), Some(1));
    follow(&mut post);
    assert_eq!(
        spammed(&mut post),
        [("tom@example.net".to_owned(), ALL - 100)]
    );
    assert_eq!(within(&mut post, "inbox"), 100);
    let known: &Value = &undo["known"];
    assert!(!known.to_string().contains(LENA));
}

#[test]
fn one_old_mail_of_an_endless_conversation_is_reached_by_itself() {
    let (mut post, row) = endless();
    let oldest = "SELECT id FROM letter ORDER BY arrived_at, id LIMIT 1";
    let oldest = count(&mut post, oldest).to_string();
    let deed = json!({"act": "trash", "talks": [row], "messages": [oldest], "place": "inbox"});
    post.ask("/do", deed);
    assert_eq!(within(&mut post, "trash"), 1);
}
