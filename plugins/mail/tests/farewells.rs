use std::time::Duration;

use acloud::db::statement;
use acloud::serde_json::{Value, json};
use acloud::testing::{Certificate, Server};
use mail::office::{self, Receiving};
use mail::proof::{Outcome, Proof};
use mail::smtp::Handed;

use super::kit::{Post, refused};

const LINK: &str = "https://news.example.net/out?id=7";

fn newsletter(post: &mut Post, dkim: Outcome) {
    let ways = format!(
        "List-Unsubscribe: <mailto:out@example.net>, <{LINK}>\r\n\
         List-Unsubscribe-Post: List-Unsubscribe=One-Click\r\n"
    );
    came(post, dkim, &ways);
}

fn came(post: &mut Post, dkim: Outcome, ways: &str) {
    let last = format!(
        "From: Harbour News <news@example.net>\r\nTo: <1@example.org>\r\nSubject: Tents\r\n\
         {ways}\r\nNew tents\r\n"
    );
    let mail = Handed {
        from: "news@example.net".to_owned(),
        to: vec!["1@example.org".to_owned()],
        helo: "out.example.net".to_owned(),
        peer: "192.0.2.7".to_owned(),
        secure: true,
        proof: Some(Proof {
            from: "example.net".to_owned(),
            dkim,
            dmarc: dkim,
            signed: "example.net".to_owned(),
            ..Proof::default()
        }),
        pieces: Vec::new(),
        last: last.into_bytes(),
    };
    let host = "mail.example.org".to_owned();
    let taken = post
        .app
        .run(|| Ok(office::receive(&Receiving { host, mail })?.code));
    assert_eq!(taken.ok(), Some(250));
    post.learn();
}

fn shown(post: &mut Post) -> (String, Value) {
    let row = post.row("/?in=all", "Tents");
    let open = format!("/?in=all&open={}", row["id"].as_str().unwrap_or_default());
    let message = post.page(&open)["open"]["messages"][0].clone();
    let id = message["id"].as_str().unwrap_or_default().to_owned();
    (id, message["body"]["unsubscribe"].clone())
}

fn asked(sender: &mut Server, answer: &str) -> String {
    let Ok(mut client) = sender.visitor() else {
        return "nobody came".to_owned();
    };
    assert!(client.is_encrypted());
    let heard = client.received().unwrap_or_default();
    client.send(answer).unwrap_or_default();
    String::from_utf8(heard).unwrap_or_default()
}

fn start(dkim: Outcome) -> (Post, Server, String) {
    let mut post = Post::start();
    let sender = post.app.server("news.example.net", 443, Certificate::Valid);
    newsletter(&mut post, dkim);
    let (id, _) = shown(&mut post);
    (post, sender, id)
}

#[test]
fn a_newsletter_is_left_without_visiting_its_page() {
    let (mut post, mut sender, id) = start(Outcome::Pass);
    let before = json!({"link": LINK, "at_once": true, "state": ""});
    assert_eq!(shown(&mut post).1, before);

    post.post("/leave", json!({"message": id}));
    assert_eq!(shown(&mut post).1["state"], "waiting");
    post.app.run_workers().unwrap_or_default();
    let heard = asked(&mut sender, "HTTP/1.1 202 Accepted\r\n\r\n");
    assert!(heard.starts_with("POST /out?id=7 HTTP/1.1\r\nHost: news.example.net\r\n"));
    assert!(
        heard.ends_with("\r\n\r\nList-Unsubscribe=One-Click"),
        "{heard}"
    );
    assert!(!heard.contains("example.org"), "{heard}");
    post.app.run_workers().unwrap_or_default();
    assert_eq!(shown(&mut post).1["state"], "done");

    let row = post.page("/settings?tab=subscriptions")["subscriptions"][0].clone();
    assert_eq!(
        (&row["left"], &row["ignored"]),
        (&json!("done"), &json!(false))
    );
    let later = "UPDATE farewell SET asked_at = now() - interval '4 days'";
    post.app
        .run(|| statement(later).execute())
        .unwrap_or_default();
    let row = post.page("/settings?tab=subscriptions")["subscriptions"][0].clone();
    assert_eq!(row["ignored"], true);
}

#[test]
fn a_sender_who_refuses_leaves_the_way_over_the_page() {
    let (mut post, mut sender, _) = start(Outcome::Pass);
    post.post("/leave", json!({"address": "News@example.net"}));
    post.app.run_workers().unwrap_or_default();
    asked(
        &mut sender,
        "HTTP/1.1 302 Found\r\nLocation: /login\r\n\r\n",
    );
    post.app.run_workers().unwrap_or_default();
    assert_eq!(shown(&mut post).1["state"], "failed");
}

#[test]
fn a_busy_sender_is_asked_again_and_not_for_ever() {
    let (mut post, mut sender, id) = start(Outcome::Pass);
    post.post("/leave", json!({"message": id}));
    for turn in 1..=4 {
        post.app.run_workers().unwrap_or_default();
        let heard = asked(&mut sender, "HTTP/1.1 503 Busy\r\n\r\n");
        assert!(heard.starts_with("POST "), "{heard}");
        post.app.run_workers().unwrap_or_default();
        let state = if turn < 4 { "waiting" } else { "failed" };
        assert_eq!(shown(&mut post).1["state"], state, "{turn}");
        let due = "UPDATE farewell SET next_at = now()";
        post.app
            .run(|| statement(due).execute())
            .unwrap_or_default();
        post.app
            .let_pass(Duration::from_secs(61))
            .unwrap_or_default();
    }
}

#[test]
fn nobody_is_asked_whose_signature_is_missing() {
    let (mut post, _, id) = start(Outcome::None);
    assert_eq!(shown(&mut post).1["at_once"], false);
    refused(post.post("/leave", json!({"message": id})));
}

#[test]
fn a_list_that_takes_only_a_mail_gets_one() {
    let mut post = Post::start();
    let link = "mailto:Out+7@example.net?subject=leave%20news";
    came(
        &mut post,
        Outcome::Pass,
        &format!("List-Unsubscribe: <{link}>\r\n"),
    );
    let (id, way) = shown(&mut post);
    assert_eq!(way, json!({"link": link, "at_once": true, "state": ""}));
    post.post("/leave", json!({"message": id}));
    assert_eq!(shown(&mut post).1["state"], "done");

    let sql = "SELECT sender, cast(people AS text), blob FROM errand";
    let left = post
        .app
        .run(|| statement(sql).rows::<(String, String, String)>());
    let left = left.unwrap_or_default();
    let [(sender, people, blob)] = left.as_slice() else {
        panic!("{} mails left", left.len());
    };
    assert_eq!(sender, "1@example.org");
    assert_eq!(people, "[\"out+7@example.net\"]");
    let raw = post.app.run(|| acloud::blobs::get(blob)?.bytes());
    let raw = String::from_utf8(raw.unwrap_or_default()).unwrap_or_default();
    assert!(raw.contains("Subject: leave news\r\n"), "{raw}");
    assert!(!raw.contains("Auto-Submitted"), "{raw}");
}

#[test]
fn a_list_without_a_signature_gets_no_mail() {
    let mut post = Post::start();
    came(
        &mut post,
        Outcome::None,
        "List-Unsubscribe: <mailto:out@example.net>\r\n",
    );
    let (id, way) = shown(&mut post);
    assert_eq!(way, Value::Null);
    let answer = post.post("/leave", json!({"message": id}));
    assert_eq!(format!("{answer:?}"), "NotFound");
}

#[test]
fn a_row_offers_to_leave_a_newsletter_until_it_is_left() {
    let (mut post, _, id) = start(Outcome::Pass);
    let offered = |post: &mut Post| post.row("/?in=all", "Tents")["leave"].clone();
    assert_eq!(offered(&mut post), json!({"message": id, "link": ""}));
    post.post("/leave", json!({"message": id}));
    assert_eq!(offered(&mut post), Value::Null);
}

#[test]
fn a_row_offers_nothing_that_is_not_proven_or_lies_in_spam() {
    let (mut post, _, _) = start(Outcome::None);
    assert_eq!(post.row("/?in=all", "Tents")["leave"], Value::Null);
    let (mut post, _, _) = start(Outcome::Pass);
    let talk = post.row("/?in=all", "Tents")["id"].clone();
    post.post("/do", json!({"act": "spam", "talks": [talk]}));
    assert_eq!(post.row("/?in=spam", "Tents")["leave"], Value::Null);
}

#[test]
fn a_row_says_to_whom_a_leaving_mail_goes() {
    let mut post = Post::start();
    let way = "List-Unsubscribe: <mailto:out@example.net>\r\n";
    came(&mut post, Outcome::Pass, way);
    let link = post.row("/?in=all", "Tents")["leave"]["link"].clone();
    assert_eq!(link, "mailto:out@example.net");
}

#[test]
fn mail_from_before_learns_its_way_out() {
    let (mut post, _, id) = start(Outcome::Pass);
    let before = "UPDATE letter SET way_out = NULL";
    let cleared = post.app.run(|| statement(before).execute());
    assert_eq!(cleared.ok(), Some(1));
    assert_eq!(post.row("/?in=all", "Tents")["leave"], Value::Null);
    assert!(post.app.run(mail::store::learn_ways).is_ok());
    assert_eq!(
        post.row("/?in=all", "Tents")["leave"]["message"],
        id.as_str()
    );
}
