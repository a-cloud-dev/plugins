use acloud::db::statement;
use acloud::farewell::GivenTo;
use acloud::serde_json::{Value, json};

use super::crowded::double;
use super::handing::goes;
use super::kit::Post;
use super::spam_known::{LENA, befriend};

const ALL: i64 = 4096;

fn endless() -> (Post, String) {
    let mut post = Post::start();
    post.arrive("tom@example.net", "Harbour", "Hello");
    double(&mut post, "Harbour", 12);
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
         WHERE id IN (SELECT id FROM letter ORDER BY arrived_at LIMIT 50)",
    );
    let undo = post.deed("spam", &[&row], "inbox", "");
    assert_eq!(undo["learned"].as_array().map(Vec::len), Some(1));
    follow(&mut post);
    assert_eq!(
        spammed(&mut post),
        [("tom@example.net".to_owned(), ALL - 50)]
    );
    assert_eq!(within(&mut post, "inbox"), 50);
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

fn next_portion(post: &mut Post) {
    let job = post
        .app
        .stand_ins()
        .jobs
        .iter()
        .position(|job| job.name == "follow");
    let job = job.map(|at| post.app.stand_ins().jobs.remove(at)).unwrap();
    post.app.run_job(&job.name, &job.input).unwrap();
}

fn trashed(size: u32) -> (Post, String) {
    let mut post = Post::start();
    post.arrive("tom@example.net", "Harbour", "Hello");
    double(&mut post, "Harbour", size);
    let talk = count(&mut post, "SELECT max(talk) FROM letter").to_string();
    post.deed("trash", &[&talk], "inbox", "");
    (post, talk)
}

fn answered(post: &mut Post, talk: &str) -> String {
    let id = post
        .arrive("tom@example.net", "Oars", "Still needed")
        .to_string();
    let sql = "UPDATE letter SET talk = cast($1 AS bigint) WHERE subject = 'Oars'";
    let talk = talk.to_owned();
    post.app
        .run(|| statement(sql).bind(talk).execute())
        .unwrap();
    id
}

const KEPT: &str = "SELECT count(*) FROM letter WHERE subject = 'Oars'";

#[test]
fn what_goes_to_the_trash_after_the_press_is_not_deleted_for_good_with_the_rest() {
    let (mut post, talk) = trashed(10);
    let id = answered(&mut post, &talk);
    post.deed("delete", &[&talk], "trash", "");
    let later = json!({"act": "trash", "talks": [talk], "messages": [id], "place": "inbox"});
    post.ask("/do", later);
    follow(&mut post);
    assert_eq!(count(&mut post, KEPT), 1);
    assert_eq!(within(&mut post, "trash"), 1);
}

#[test]
fn a_mail_moved_back_by_hand_is_not_put_away_again() {
    let (mut post, row) = endless();
    post.deed("archive", &[&row], "inbox", "");
    let newest = count(
        &mut post,
        "SELECT max(l.id) FROM letter l JOIN slot s ON s.letter = l.id \
                       JOIN shelf f ON f.id = s.folder WHERE f.kind = 'archive'",
    );
    let back = json!({"act": "inbox", "talks": [row], "messages": [newest.to_string()], "place": "archive"});
    post.ask("/do", back);
    follow(&mut post);
    assert_eq!(within(&mut post, "inbox"), 1);
    assert_eq!(within(&mut post, "archive"), ALL - 1);
}

#[test]
fn undo_between_two_portions_says_that_not_all_came_back() {
    let (mut post, talk) = trashed(11);
    let undo = post.deed("delete", &[&talk], "trash", "");
    next_portion(&mut post);
    let left = within(&mut post, "trash");
    assert!(left > 0);
    assert_eq!(post.ask("/undo", undo), json!({"whole": false}));
    follow(&mut post);
    assert_eq!(within(&mut post, "trash"), left);
}

#[test]
fn the_opposite_press_calls_off_what_has_not_followed_yet() {
    let (mut post, row) = endless();
    change(&mut post, "UPDATE slot SET seen = false, flagged = true");
    post.deed("read", &[&row], "inbox", "");
    post.deed("unstar", &[&row], "inbox", "");
    let one = count(&mut post, "SELECT min(id) FROM letter").to_string();
    for act in ["unread", "star"] {
        let deed = json!({"act": act, "talks": [row], "messages": [one], "place": "inbox"});
        post.ask("/do", deed);
    }
    follow(&mut post);
    let turned = "SELECT count(*) FROM slot WHERE NOT seen AND flagged";
    assert_eq!(count(&mut post, turned), ALL - 4000 + 1);
}

#[test]
fn nothing_follows_in_a_mailbox_the_person_lost() {
    let (mut post, talk) = trashed(10);
    post.deed("delete", &[&talk], "trash", "");
    let left = within(&mut post, "trash");
    let waiting = post.app.stand_ins().jobs.clone();
    post.app.stand_ins().jobs.clear();
    goes(&mut post, "1", GivenTo::TeamFolder("9".to_owned()));
    for job in waiting.iter().filter(|job| job.name == "follow") {
        post.app.run_job(&job.name, &job.input).unwrap();
    }
    assert_eq!(within(&mut post, "trash"), left);
}
