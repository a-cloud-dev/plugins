use std::time::Duration;

use acloud::db::statement;
use acloud::serde_json::json;
use acloud::testing::{Certificate, Client, Server};

use super::kit::{Post, letter};

#[path = "../../../kit/marked.rs"]
mod marked;

const OFFERS: &str = "250-mx.example.com\r\n250-SIZE 90000000\r\n250 STARTTLS\r\n";

fn heard(client: &mut Client) -> String {
    String::from_utf8(client.received().unwrap_or_default()).unwrap_or_default()
}

fn start(names: &[(u16, &str)]) -> (Post, Server) {
    let mut post = Post::start();
    post.app.stand_ins().names.mx("example.com", names);
    let mx = post.app.server("mx.example.com", 25, Certificate::Unknown);
    (post, mx)
}

fn send(post: &mut Post, to: &str) {
    post.ask("/send", letter(to, to, "Boat", ".At noon"));
    post.deliver_all();
}

fn wake(post: &mut Post) {
    post.app.run_workers().unwrap_or_default();
}

fn left(post: &mut Post) -> (i64,) {
    let count = post
        .app
        .run(|| statement("SELECT count(*) FROM errand").one::<(i64,)>());
    count.ok().flatten().unwrap_or((-1,))
}

fn status(post: &mut Post) -> String {
    let sql = "SELECT cast(people AS text) FROM parcel ORDER BY id DESC LIMIT 1";
    let found = post.app.run(|| statement(sql).one::<(String,)>());
    found.ok().flatten().unwrap_or_default().0
}

#[test]
fn a_mail_leaves_for_another_server_encrypted() {
    let (mut post, mut mx) = start(&[(10, "mx.example.com")]);
    send(&mut post, "lena@example.com");
    assert_eq!(left(&mut post), (1,));
    wake(&mut post);
    let mut client = mx.visitor().unwrap();
    client.send("220 mx.example.com\r\n").unwrap();
    assert_eq!(heard(&mut client), "EHLO mail.example.org\r\n");
    client.send(OFFERS).unwrap();
    assert_eq!(heard(&mut client), "STARTTLS\r\n");
    client.send("220 go\r\n").unwrap();
    assert!(client.is_encrypted());
    assert_eq!(heard(&mut client), "EHLO mail.example.org\r\n");
    client.send(OFFERS).unwrap();
    assert!(heard(&mut client).starts_with("MAIL FROM:<"));
    client.send("250 ok\r\n").unwrap();
    assert_eq!(heard(&mut client), "RCPT TO:<lena@example.com>\r\n");
    client.send("250 ok\r\n").unwrap();
    assert_eq!(heard(&mut client), "DATA\r\n");
    client.send("354 go\r\n").unwrap();
    let mail = heard(&mut client);
    assert!(
        mail.contains("Subject: Boat\r\n") && mail.contains("At noon"),
        "{mail}"
    );
    assert!(mail.ends_with("\r\n.\r\n"));
    client.send("250 queued\r\n").unwrap();
    assert_eq!(left(&mut post), (0,));
    assert!(
        status(&mut post).contains("\"sent\""),
        "{}",
        status(&mut post)
    );
}

#[test]
fn a_domain_that_is_not_there_is_said_at_once_and_a_silent_one_waits() {
    let mut post = Post::start();
    send(&mut post, "lena@example.con");
    wake(&mut post);
    assert!(status(&mut post).contains("could not be found"));
    assert_eq!(left(&mut post), (0,));

    post.app.stand_ins().names.set_broken("example.com", true);
    send(&mut post, "lena@example.com");
    wake(&mut post);
    assert_eq!(left(&mut post), (1,));
    assert!(status(&mut post).contains("could not be looked up"));

    post.app.stand_ins().names.takes_no_mail("example.net");
    send(&mut post, "tom@example.net");
    wake(&mut post);
    assert!(status(&mut post).contains("does not accept mail"));
}

#[test]
fn a_server_that_says_nothing_is_left_for_the_next() {
    let (mut post, mut first) = start(&[(10, "mx.example.com"), (20, "two.example.com")]);
    let mut second = post.app.server("two.example.com", 25, Certificate::Unknown);
    send(&mut post, "lena@example.com");
    wake(&mut post);
    let quiet = first.visitor().unwrap();
    post.app.let_pass(Duration::from_secs(130)).unwrap();
    assert!(quiet.is_closed());
    let mut client = second.visitor().unwrap();
    client.send("220 hi\r\n").unwrap();
    assert_eq!(heard(&mut client), "EHLO mail.example.org\r\n");
}

fn to_the_last_dot(client: &mut Client) {
    for answer in [
        "220 hi\r\n",
        "250 mx.example.com\r\n",
        "250 ok\r\n",
        "250 ok\r\n",
        "354 go\r\n",
    ] {
        client.send(answer).unwrap_or_default();
        heard(client);
    }
}

#[test]
fn a_slow_server_does_not_hold_up_the_mail_for_others() {
    let (mut post, mut slow) = start(&[(10, "mx.example.com")]);
    let mut quick = post.app.server("mx.example.net", 25, Certificate::Unknown);
    let names = [(10, "mx.example.net")];
    post.app.stand_ins().names.mx("example.net", &names);
    send(&mut post, "lena@example.com");
    send(&mut post, "tom@example.net");
    post.app.run_workers().unwrap();
    let silent = slow.visitor().unwrap();
    let mut client = quick.visitor().unwrap();
    to_the_last_dot(&mut client);
    client.send("250 queued\r\n").unwrap();
    assert!(!silent.is_closed());
    assert_eq!(left(&mut post), (1,));
}

#[test]
fn a_mail_the_other_server_does_not_know_comes_back_to_its_sender() {
    let (mut post, mut mx) = start(&[(10, "mx.example.com")]);
    send(&mut post, "lena@example.com");
    wake(&mut post);
    let mut client = mx.visitor().unwrap();
    for answer in ["220 hi\r\n", "250 mx.example.com\r\n", "250 ok\r\n"] {
        client.send(answer).unwrap();
    }
    client.send("550 5.1.1 no such user\r\n").unwrap();
    assert_eq!(left(&mut post), (0,));
    let row = post.page("/")["list"]["rows"][0].clone();
    assert_eq!(
        (&row["subject"], &row["count"]),
        (&json!("Boat"), &json!(2))
    );
    let preview = row["preview"].as_str().unwrap_or_default();
    assert!(
        preview.starts_with("Your message did not reach"),
        "{preview}"
    );
}

#[test]
fn a_mail_waits_while_the_other_server_is_busy_and_goes_out_later() {
    let (mut post, mut mx) = start(&[(10, "mx.example.com")]);
    send(&mut post, "lena@example.com");
    wake(&mut post);
    let mut client = mx.visitor().unwrap();
    client.send("421 4.3.2 too busy\r\n").unwrap();
    assert_eq!(left(&mut post), (1,));
    post.app.let_pass(Duration::from_secs(61)).unwrap();
    assert!(mx.visitor().is_err());

    let due = "UPDATE errand SET next_at = now() - interval '1 second'";
    post.app.run(|| statement(due).execute()).unwrap();
    post.app.let_pass(Duration::from_secs(61)).unwrap();
    let mut client = mx.visitor().unwrap();
    to_the_last_dot(&mut client);
    client.send("250 queued\r\n").unwrap();
    assert_eq!(left(&mut post), (0,));
}

#[test]
fn a_mail_that_was_refused_can_still_be_read_and_searched() {
    let (mut post, _) = start(&[]);
    post.app.stand_ins().names.takes_no_mail("example.com");
    send(&mut post, "lena@example.com");
    wake(&mut post);
    assert_eq!(left(&mut post), (0,));
    post.learn();
    let row = post.row("/", "Boat");
    let talk = post.page(&format!(
        "/?in=all&open={}",
        row["id"].as_str().unwrap_or("")
    ));
    assert!(talk.to_string().contains("At noon"), "{talk}");
}

#[test]
fn every_row_marked_to_go_goes_with_the_person() {
    let mut post = Post::start();
    let apart = marked::Apart {
        whole: &["clue.person", "errand.sender", "parcel.sender"],
        ..Default::default()
    };
    marked::all_marked_rows_go(&mut post.app, ["2", "3"], &apart, |app| {
        app.stand_ins()
            .remove_person("2", acloud::farewell::GivenTo::Nobody);
        app.deliver(acloud::events::platform::PERSON_REMOVED, "2")
            .expect("it is heard");
        app.run_jobs().expect("the jobs run");
    })
    .expect("every table is asked");
}
