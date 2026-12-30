use acloud::db::statement;
use acloud::serde_json::json;

use super::kit::Post;

pub fn grow(post: &mut Post, subject: &'static str) {
    double(post, subject, 10);
}

pub fn double(post: &mut Post, subject: &'static str, times: u32) {
    let grown = post.app.run(|| {
        for _ in 0..times {
            let sql = "INSERT INTO letter (person, talk, blob, size, arrived_at, subject, topic, \
                       sender, address, recipients, copies, files, preview, shape) \
                       SELECT person, talk, blob, size, arrived_at - interval '1 day', subject, \
                       topic, sender, address, recipients, copies, files, preview, shape \
                       FROM letter WHERE subject = $1";
            statement(sql).bind(subject.to_owned()).execute()?;
        }
        let sql = "INSERT INTO slot (folder, uid, letter, seq, seen, answered, flagged, deleted, \
                   draft, keywords, since) SELECT s.folder, 100000 + l.id, l.id, 1000 + l.id, true, \
                   false, false, false, false, '[]'::jsonb, s.since FROM letter l, \
                   (SELECT folder, since, letter FROM slot WHERE letter = \
                   (SELECT min(id) FROM letter WHERE subject = $1)) s \
                   WHERE l.subject = $1 AND l.id > s.letter";
        statement(sql).bind(subject.to_owned()).execute()
    });
    assert_eq!(grown.unwrap() + 1, 1 << times);
}

fn crowded() -> Post {
    let mut post = Post::start();
    post.arrive("tom@example.net", "Oars", "Hi");
    post.arrive("mia@example.net", "Harbour", "Hello");
    grow(&mut post, "Harbour");
    post.arrive("tom@example.net", "Sails", "Hi");
    post
}

#[test]
fn a_very_long_conversation_hides_no_other() {
    let mut post = crowded();
    assert_eq!(post.subjects("/"), ["Sails", "Harbour", "Oars"]);
    assert_eq!(post.row("/", "Harbour")["count"], 1024);
    assert_eq!(post.subjects("/?q=from:tom"), ["Sails", "Oars"]);
}

#[test]
fn new_mail_in_a_very_long_conversation_is_sorted_and_shown() {
    let mut post = crowded();
    let filter =
        json!({"conditions": {"from": "lena"}, "actions": {"star": true}, "enabled": true});
    post.ask("/filters", filter);
    post.arrive("lena@example.com", "Re: Harbour", "At noon");
    let row = post.row("/", "Harbour");
    assert_eq!(
        (&row["count"], &row["starred"], &row["unread"]),
        (&json!(1025), &json!(true), &json!(true))
    );
    let open = post.page(&format!("/?open={}", row["id"].as_str().unwrap()));
    let last = open["open"]["messages"].as_array().unwrap().last().cloned();
    assert_eq!(last.unwrap()["from"]["address"], "lena@example.com");
}

#[test]
fn one_press_reaches_every_mail_of_a_very_long_conversation() {
    let mut post = crowded();
    let row = post.row("/", "Harbour")["id"].clone();
    let undo = post.deed("archive", &[row.as_str().unwrap()], "inbox", "");
    assert_eq!(post.subjects("/"), ["Sails", "Oars"]);
    post.post("/undo", undo);
    assert_eq!(post.subjects("/"), ["Sails", "Harbour", "Oars"]);
}

fn everybody_is_known(post: &mut Post) {
    let mut held = post.app.stand_ins();
    held.peer("contacts::known", |(all,): (Vec<String>,)| {
        let is_known = |one: &String| one == "lena@example.com";
        Ok(all.into_iter().filter(is_known).collect::<Vec<_>>())
    });
}

fn reads_all(post: &mut Post) -> bool {
    (0..30).any(|_| post.ask("/index", json!({}))["complete"] == true)
}

#[test]
fn what_was_sorted_by_hand_stays_and_older_mail_is_read_to_its_end() {
    let mut post = Post::start();
    everybody_is_known(&mut post);
    let boat = post.arrive("lena@example.com", "Boat", "Hi");
    post.deed("category", &[&boat], "inbox", "updates");
    for at in 0..45 {
        post.arrive("lena@example.com", &format!("Oars {at}"), "Hi");
    }
    assert!(reads_all(&mut post));
    let updates = post.subjects("/?in=category:updates");
    assert_eq!(updates.last().map(String::as_str), Some("Boat"));
    assert!(post.subjects("/").is_empty());
}

#[test]
fn somebody_known_is_not_sorted_with_the_strangers_of_a_conversation() {
    let mut post = Post::start();
    everybody_is_known(&mut post);
    for at in 0..45 {
        let subject = format!("Your invoice {at}");
        post.arrive("noreply@example.net", &subject, "Attached.");
        post.arrive("lena@example.com", &format!("Re: {subject}"), "Paid");
    }
    assert!(reads_all(&mut post));
    let sql = "SELECT l.id FROM letter l JOIN slot s ON s.letter = l.id \
               WHERE l.address = 'lena@example.com' AND jsonb_array_length(s.keywords) > 0";
    let sorted = post.app.run(|| statement(sql).rows::<(i64,)>());
    assert!(sorted.unwrap().is_empty());
}
