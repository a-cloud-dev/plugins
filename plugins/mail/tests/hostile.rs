use acloud::db::statement;
use acloud::serde_json::json;
use acloud::testing::{Certificate, Server};

use super::connecting::{accounts, add, allow, enter};
use super::kit::Post;
use super::provider::mail;

const MOST_WORDS: usize = 5000;

struct Liar {
    server: Server,
    said: String,
}

impl Liar {
    fn start() -> (Post, Self) {
        let mut post = Post::start();
        allow(&mut post, "own");
        let server = post.app.server("imap.web.de", 993, Certificate::Valid);
        let id = add(&mut post, "ada@web.de");
        enter(&mut post, id, json!({"password": "word"}));
        post.whose = Some(id);
        let said = String::new();
        (post, Self { server, said })
    }

    fn pass(&mut self, answer: impl Fn(&str) -> Option<String>) {
        let mut client = self.server.visitor().unwrap();
        client.send("* OK ready\r\n").unwrap();
        client.received().unwrap();
        client.send("+ \r\n").unwrap();
        client.received().unwrap();
        client.send("a1 OK in\r\n").unwrap();
        for _ in 0..MOST_WORDS {
            let asked = String::from_utf8(client.received().unwrap()).unwrap();
            self.said.push_str(&asked);
            let Some((tag, command)) = asked.trim_end().split_once(' ') else {
                return;
            };
            let Some(told) = answer(command) else {
                client.leave().unwrap();
                return;
            };
            client.send(format!("{told}{tag} OK done\r\n")).unwrap();
        }
        panic!("it asks for ever");
    }

    fn again(&mut self, post: &mut Post, answer: impl Fn(&str) -> Option<String>) {
        let now = "UPDATE connected SET due_at = now() - interval '1 second'";
        post.app.run(|| statement(now).execute()).unwrap();
        post.app.news_were_missed().unwrap();
        self.pass(answer);
    }
}

fn opened(count: usize) -> String {
    format!("* {count} EXISTS\r\n* OK [UIDVALIDITY 7] x\r\n* OK [UIDNEXT 90] x\r\n")
}

fn line(uid: u32, size: usize) -> String {
    let at = "INTERNALDATE \"01-Feb-2026 10:00:00 +0100\"";
    format!("* {uid} FETCH (UID {uid} FLAGS () {at} RFC822.SIZE {size})\r\n")
}

fn body(uid: u32, mail: &str) -> String {
    let size = mail.len();
    format!("* {uid} FETCH (UID {uid} BODY[]<0> {{{size}}}\r\n{mail})\r\n")
}

fn honest(command: &str, uids: &[u32]) -> String {
    let words: Vec<&str> = command.split(' ').collect();
    match words[..] {
        ["LIST", ..] => "* LIST () \"/\" INBOX\r\n".to_owned(),
        ["EXAMINE", ..] => opened(uids.len()),
        ["UID", "SEARCH", ..] => {
            let all: Vec<String> = uids.iter().map(u32::to_string).collect();
            format!("* SEARCH {}\r\n", all.join(" "))
        }
        ["UID", "FETCH", uid, ..] if command.contains("BODY.PEEK") => {
            let uid = uid.parse().unwrap();
            body(uid, &mail(&format!("M{uid}")))
        }
        ["UID", "FETCH", ..] => uids.iter().map(|uid| line(*uid, 200)).collect(),
        _ => String::new(),
    }
}

fn sorted(post: &mut Post) -> Vec<String> {
    let mut found = post.subjects("/");
    found.sort();
    found
}

#[test]
fn a_mail_that_always_ends_the_connection_is_passed_over() {
    let (mut post, mut liar) = Liar::start();
    let answer = |command: &str| {
        let is_bad = command.starts_with("UID FETCH 2 ");
        (!is_bad).then(|| honest(command, &[1, 2, 3]))
    };
    liar.pass(answer);
    assert_eq!(sorted(&mut post), ["M3"]);
    liar.again(&mut post, answer);
    liar.again(&mut post, answer);
    liar.again(&mut post, answer);
    assert_eq!(sorted(&mut post), ["M1", "M3"]);
    let row = accounts(&mut post)[0].clone();
    assert_eq!([&row["count"], &row["skipped"]], [3, 1]);
    assert_eq!(
        (&row["trouble"], &row["copied"]),
        (&json!(""), &json!(true))
    );
}

#[test]
fn a_mail_that_is_too_large_is_passed_over_without_reading_it() {
    let (mut post, mut liar) = Liar::start();
    liar.pass(|command| {
        let is_list = command.starts_with("UID FETCH") && !command.contains("BODY.PEEK");
        Some(match is_list {
            true => [line(1, 200), line(2, 900_000_000), line(3, 200)].concat(),
            false => honest(command, &[1, 2, 3]),
        })
    });
    assert!(!liar.said.contains("UID FETCH 2 "), "{}", liar.said);
    assert_eq!(sorted(&mut post), ["M1", "M3"]);
    assert_eq!(accounts(&mut post)[0]["skipped"], 1);
}

#[test]
fn a_list_that_is_too_short_deletes_nothing() {
    let (mut post, mut liar) = Liar::start();
    liar.pass(|command| Some(honest(command, &[1, 2, 3])));
    assert_eq!(sorted(&mut post), ["M1", "M2", "M3"]);
    liar.again(&mut post, |command| {
        Some(match command.starts_with("EXAMINE") {
            true => opened(4),
            false => honest(command, &[1]),
        })
    });
    assert_eq!(sorted(&mut post), ["M1", "M2", "M3"]);
    liar.again(&mut post, |command| match command.starts_with("LIST") {
        true => Some(String::new()),
        false => Some(honest(command, &[1])),
    });
    assert_eq!(sorted(&mut post), ["M1", "M2", "M3"]);
    liar.again(&mut post, |command| Some(honest(command, &[1])));
    assert_eq!(sorted(&mut post), ["M1"]);
}

#[test]
fn a_number_without_a_mail_is_asked_once() {
    let (mut post, mut liar) = Liar::start();
    liar.pass(|command| {
        let is_list = command.starts_with("UID FETCH") && !command.contains("BODY.PEEK");
        Some(match is_list {
            true => line(1, 200),
            false => honest(command, &[1, 2]),
        })
    });
    assert_eq!(sorted(&mut post), ["M1"]);
    assert_eq!(accounts(&mut post)[0]["skipped"], 1);
}
