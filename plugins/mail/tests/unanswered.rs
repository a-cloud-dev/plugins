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
