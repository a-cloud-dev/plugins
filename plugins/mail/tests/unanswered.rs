use acloud::db::statement;
use acloud::serde_json::{Value, json};

use super::kit::{Post, letter};

fn write(post: &mut Post, subject: &str, words: &str) {
    post.ask("/send", letter(subject, "lena@example.com", subject, words));
    post.deliver_all();
}

fn days_pass(post: &mut Post, days: i64) {
    let earlier = move || {
        let sql = "UPDATE letter SET arrived_at = arrived_at - $1 * interval '1 day'";
        statement(sql).bind(days).execute()?;
        let sql = "UPDATE parcel SET send_at = send_at - $1 * interval '1 day'";
        statement(sql).bind(days).execute()
    };
    post.app.run(earlier).unwrap();
}

fn open(post: &mut Post) -> Vec<String> {
    let page = post.page("/");
    let all = page["unanswered"].as_array().unwrap().iter();
    all.map(|one| one["subject"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn a_question_without_an_answer_is_shown_after_three_days_and_hidden_with_one_press() {
    let mut post = Post::start();
    write(&mut post, "Boat", "Is nine fine?");
    write(&mut post, "Oars", "At nine.");
    days_pass(&mut post, 2);
    assert_eq!(open(&mut post), Vec::<String>::new());
    days_pass(&mut post, 2);
    assert_eq!(open(&mut post), ["Boat"]);
    let shown = post.page("/")["unanswered"][0].clone();
    assert_eq!(shown["people"], json!(["lena"]));
    assert_eq!(post.ben().page("/")["unanswered"], json!([]));
    assert_eq!(post.ada().page("/?in=sent")["unanswered"], json!([]));

    post.post("/unanswered", json!({"message": shown["message"]}));
    assert_eq!(open(&mut post), Vec::<String>::new());
}

#[test]
fn an_answer_or_two_weeks_end_the_reminder() {
    let mut post = Post::start();
    write(&mut post, "Boat", "Is nine fine?");
    days_pass(&mut post, 4);
    assert_eq!(open(&mut post), ["Boat"]);
    post.arrive("lena@example.com", "Re: Boat", "Yes");
    assert_eq!(open(&mut post), Vec::<String>::new());

    write(&mut post, "Oars", "Who has them?");
    days_pass(&mut post, 15);
    assert_eq!(open(&mut post), Vec::<String>::new());
}

#[test]
fn the_reminder_can_be_switched_off() {
    let mut post = Post::start();
    write(&mut post, "Boat", "Is nine fine?");
    days_pass(&mut post, 4);
    let mut prefs: Value = post.page("/")["frame"]["prefs"].clone();
    assert_eq!(prefs["reminders"], true);
    prefs["reminders"] = json!(false);
    post.put("/prefs", prefs);
    assert_eq!(open(&mut post), Vec::<String>::new());
}

#[test]
fn the_days_count_from_the_time_a_mail_left() {
    let mut post = Post::start();
    write(&mut post, "Boat", "Is nine fine?");
    let sql = "UPDATE letter SET arrived_at = arrived_at - interval '20 days'";
    post.app.run(|| statement(sql).execute()).unwrap();
    assert_eq!(open(&mut post), Vec::<String>::new());
    days_pass(&mut post, 4);
    assert_eq!(open(&mut post), ["Boat"]);
}

#[test]
fn a_very_long_conversation_hides_neither_the_question_nor_its_answer() {
    let mut post = Post::start();
    write(&mut post, "Boat", "Is nine fine?");
    days_pass(&mut post, 4);
    let grow = || {
        for _ in 0..10 {
            let sql = "INSERT INTO letter (person, talk, blob, size, arrived_at, subject, topic, \
                       sender, address, recipients, copies, files, preview, shape) \
                       SELECT person, talk, blob, size, arrived_at - interval '1 day', subject, \
                       topic, sender, address, recipients, copies, files, preview, shape \
                       FROM letter WHERE subject = 'Boat'";
            statement(sql).execute()?;
        }
        let sql = "INSERT INTO slot (folder, uid, letter, seq, seen, answered, flagged, deleted, \
                   draft, keywords, since) SELECT s.folder, 1000 + l.id, l.id, 1000 + l.id, true, \
                   false, false, false, false, '[]'::jsonb, s.since FROM letter l \
                   JOIN letter f ON f.talk = l.talk AND f.id < l.id JOIN slot s ON s.letter = f.id \
                   WHERE l.subject = 'Boat'";
        statement(sql).execute()
    };
    assert!(post.app.run(grow).unwrap() > 1000);
    assert_eq!(open(&mut post), ["Boat"]);
    let message = post.page("/")["unanswered"][0]["message"].clone();
    post.arrive("lena@example.com", "Re: Boat", "Yes");
    assert_eq!(open(&mut post), Vec::<String>::new());
    let gone = "DELETE FROM slot USING letter l WHERE l.id = letter AND l.subject = 'Re: Boat'";
    post.app.run(|| statement(gone).execute()).unwrap();
    assert_eq!(open(&mut post), ["Boat"]);
    post.post("/unanswered", json!({"message": message}));
    assert_eq!(open(&mut post), Vec::<String>::new());
}

#[test]
fn a_question_to_hidden_receivers_only_is_not_reminded_of() {
    let mut post = Post::start();
    let mut hidden = letter("k", "lena@example.com", "Boat", "Is nine fine?");
    hidden["bcc"] = hidden["to"].take();
    hidden["to"] = json!([]);
    post.ask("/send", hidden);
    post.deliver_all();
    write(&mut post, "Oars", "Who has them?");
    days_pass(&mut post, 4);
    assert_eq!(open(&mut post), ["Oars"]);
}

#[test]
fn own_copies_automatic_replies_and_spam_are_no_answer() {
    let mut post = Post::start();
    write(&mut post, "Boat", "Is nine fine?");
    days_pass(&mut post, 4);
    post.arrive("1@example.org", "Re: Boat", "Is nine fine?");
    assert_eq!(open(&mut post), ["Boat"], "the own copy");
    let away = "Re: Boat\r\nAuto-Submitted: auto-replied";
    post.arrive("lena@example.com", away, "I am away");
    assert_eq!(open(&mut post), ["Boat"], "an automatic reply");
    post.arrive("prize@example.net", "Re: Boat", "Buy");
    let talk = post.row("/", "Boat")["id"].clone();
    assert_eq!(open(&mut post), Vec::<String>::new());
    post.deed("spam", &[talk.as_str().unwrap()], "inbox", "");
    assert_eq!(open(&mut post), ["Boat"], "a mail in Spam");

    let listed =
        "Re: Boat\r\nList-Id: <crew.example.com>\r\nList-Unsubscribe: <https://example.com/x>";
    post.arrive("lena@example.com", listed, "Yes");
    assert_eq!(open(&mut post), Vec::<String>::new(), "through a list");
}

#[test]
fn a_later_mail_of_ones_own_ends_the_reminder() {
    let mut post = Post::start();
    write(&mut post, "Boat", "Is nine fine?");
    days_pass(&mut post, 4);
    write(&mut post, "Re: Boat", "Found it.");
    assert_eq!(open(&mut post), Vec::<String>::new());
}
