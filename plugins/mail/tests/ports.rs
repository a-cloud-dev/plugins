use std::time::Duration;

use crate::kit::Post;
use acloud::testing::Client;

fn say(client: &mut Client, line: &str) -> String {
    client.send(format!("{line}\r\n")).expect("it listens");
    let said = String::from_utf8(client.received().expect("an answer")).expect("text");
    said.lines().last().unwrap_or_default().to_owned()
}

#[test]
fn a_mail_from_outside_arrives_over_the_port() {
    let mut post = Post::start();
    let mut client = post.app.connect(25).unwrap();
    assert_eq!(client.line().unwrap(), "220 mail.example.org ESMTP");
    assert!(say(&mut client, "EHLO out.example.com").starts_with("250 "));
    assert!(say(&mut client, "MAIL FROM:<lena@example.com>").starts_with("250 "));
    assert!(say(&mut client, "RCPT TO:<nobody@example.org>").starts_with("550 "));
    assert!(say(&mut client, "RCPT TO:<x@example.net>").starts_with("554 "));
    assert!(say(&mut client, "RCPT TO:<1@example.org>").starts_with("250 "));
    assert!(say(&mut client, "DATA").starts_with("354 "));
    let words = "K\u{e4}se ".repeat(60_000);
    let mail = format!(
        "From: Lena <lena@example.com>\r\nSubject: Picnic\r\n\
         Content-Type: text/plain; charset=utf-8\r\n\r\nK\u{e4}se {words}\r\n."
    );
    assert_eq!(say(&mut client, &mail), "250 2.0.0 Message accepted");
    assert!(say(&mut client, "QUIT").starts_with("221 "));
    assert!(client.is_closed());

    let row = post.row("/", "Picnic");
    assert!(
        row["preview"]
            .as_str()
            .unwrap()
            .starts_with("K\u{e4}se K\u{e4}se")
    );
}

#[test]
fn a_mail_program_hands_in_only_what_is_its_own() {
    let mut post = Post::start();
    post.app.app_password("1", "ada", "word");
    let mut client = post.app.connect(465).unwrap();
    say(&mut client, "EHLO phone");
    assert!(say(&mut client, "MAIL FROM:<1@example.org>").starts_with("530 "));
    assert!(say(&mut client, "AUTH PLAIN AGFkYQB3cm9uZw==").starts_with("535 "));
    assert!(say(&mut client, "AUTH PLAIN AGFkYQB3b3Jk").starts_with("235 "));
    assert!(say(&mut client, "MAIL FROM:<2@example.org>").starts_with("553 "));
    let mut hand_in = |head: &str| {
        assert!(say(&mut client, "MAIL FROM:<1@example.org>").starts_with("250 "));
        assert!(say(&mut client, "RCPT TO:<lena@example.com>").starts_with("250 "));
        assert!(say(&mut client, "RCPT TO:<2@example.org>").starts_with("250 "));
        assert!(say(&mut client, "DATA").starts_with("354 "));
        say(
            &mut client,
            &format!("{head}\r\nBcc: <x@example.org>\r\n\r\nHi\r\n."),
        )
    };
    assert!(hand_in("From: <2@example.org>\r\nSubject: Forged").starts_with("553 "));
    assert!(hand_in("From: <1@example.org>\r\nSubject: Boat").starts_with("250 "));

    assert_eq!(post.ben().subjects("/"), ["Boat"]);
}

#[test]
fn a_plain_connection_signs_nobody_in_until_it_is_encrypted() {
    let mut post = Post::start();
    post.app.app_password("1", "ada", "word");
    let mut client = post.app.connect(587).unwrap();
    say(&mut client, "EHLO phone");
    assert!(say(&mut client, "AUTH PLAIN AGFkYQB3b3Jk").starts_with("538 "));
    assert!(say(&mut client, "STARTTLS").starts_with("220 "));
    say(&mut client, "EHLO phone");
    assert!(say(&mut client, "AUTH PLAIN AGFkYQB3b3Jk").starts_with("235 "));
}

#[test]
fn who_says_nothing_is_sent_away() {
    let mut post = Post::start();
    let client = post.app.connect(25).unwrap();
    post.app.let_pass(Duration::from_secs(31)).unwrap();
    assert!(client.is_closed());
}
