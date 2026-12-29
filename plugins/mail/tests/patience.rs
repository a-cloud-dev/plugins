use acloud::db::statement;
use acloud::serde_json::json;
use acloud::testing::Certificate;

use super::connecting::heard;
use super::outlet::{HOST, Outlet, count, letter, send, time_passes, troubles};

const LENA: &str = "lena@example.com";

fn change(post: &mut super::kit::Post, text: &'static str) {
    post.app.run(|| statement(text).execute()).unwrap();
}

#[test]
fn one_person_never_holds_more_than_one_way_out() {
    let (mut post, _provider, mut outlet) = Outlet::start();
    post.ask("/send", letter("k1", &[LENA], "Boat"));
    send(&mut post, letter("k2", &[LENA], "Oars"));
    let (mut client, _, first) = outlet.given();
    assert!(!outlet.is_called(), "the second waits for the first");
    client.send("250 taken\r\n").unwrap();
    let second = outlet.take();
    let has = |mail: &str, subject: &str| mail.contains(&format!("Subject: {subject}\r\n"));
    assert!(has(&first, "Boat") != has(&second, "Boat"));
    assert!(has(&first, "Oars") != has(&second, "Oars"));
}

#[test]
fn a_mail_nobody_ever_settled_comes_back_as_a_draft() {
    let (mut post, _provider, mut outlet) = Outlet::start();
    send(&mut post, letter("k1", &[LENA], "Boat"));
    let _held = outlet.entered();
    change(
        &mut post,
        "UPDATE posting SET until = now() - interval '2 hours', due_at = now() - interval '1 second'",
    );
    post.app.news_were_missed().unwrap();
    assert_eq!(troubles(&mut post)[0]["kind"], "unsent");
    assert_eq!(post.subjects("/?in=drafts"), ["Boat"]);
    assert_eq!(count(&mut post, "posting"), 0);
}

#[test]
fn a_mail_is_not_sent_because_a_server_says_yes_too_early() {
    let (mut post, _provider, mut outlet) = Outlet::start();
    send(&mut post, letter("k1", &[LENA], "Boat"));
    let mut client = outlet.entered();
    while heard(&mut client) != "DATA\r\n" {
        client.send("250 good\r\n").unwrap();
    }
    client.send("250 taken\r\n").unwrap();
    assert!(heard(&mut client).is_empty());
    assert_eq!(count(&mut post, "posting"), 1);
    assert!(troubles(&mut post).is_empty());
    time_passes(&mut post);
    outlet.take();
    assert_eq!(post.subjects("/?in=sent"), ["Boat"]);
}

#[test]
fn what_a_server_says_while_signing_in_is_never_shown() {
    let (mut post, _provider, mut outlet) = Outlet::start();
    send(&mut post, letter("k1", &[LENA], "Boat"));
    let mut client = outlet.asked();
    change(&mut post, "UPDATE posting SET until = now()");
    client.send("454 you said word\r\n").unwrap();
    let trouble = troubles(&mut post)[0].clone();
    assert_eq!(trouble["kind"], "unsent");
    assert_eq!(trouble["details"], "");
    assert!(!trouble["reason"].as_str().unwrap().contains("word"));
}

#[test]
fn a_server_that_is_busy_after_the_lock_is_asked_again() {
    let (mut post, _provider, outlet) = Outlet::start();
    outlet.shut();
    let mut open = post.app.server(HOST, 587, Certificate::Valid);
    send(&mut post, letter("k1", &[LENA], "Boat"));
    let mut client = open.visitor().unwrap();
    client.send("220 smtp.web.de\r\n").unwrap();
    heard(&mut client);
    client.send("250-smtp.web.de\r\n250 STARTTLS\r\n").unwrap();
    heard(&mut client);
    client.send("220 go\r\n").unwrap();
    heard(&mut client);
    client.send("421 busy\r\n").unwrap();
    assert!(heard(&mut client).is_empty());
    assert!(troubles(&mut post).is_empty());
    assert_eq!(count(&mut post, "posting"), 1);
}

#[test]
fn all_mailboxes_of_a_person_share_one_measure_a_day() {
    let (mut post, _provider, mut outlet) = Outlet::start();
    change(
        &mut post,
        "INSERT INTO posted (person, day, count)
         VALUES ('1', floor(extract(epoch FROM now()) / 86400)::bigint, 2000)",
    );
    send(&mut post, letter("k1", &[LENA], "Boat"));
    assert!(!outlet.is_called());
    let trouble = troubles(&mut post)[0].clone();
    assert_eq!(
        (&trouble["kind"], &trouble["subject"]),
        (&json!("unsent"), &json!("Boat"))
    );
}

#[test]
fn a_mail_that_waited_long_for_its_turn_is_still_tried() {
    let (mut post, _provider, mut outlet) = Outlet::start();
    post.ask("/send", letter("k1", &[LENA], "Boat"));
    post.deliver_all();
    change(
        &mut post,
        "UPDATE posting SET until = now() - interval '9 hours'",
    );
    time_passes(&mut post);
    drop(outlet.entered());
    assert!(troubles(&mut post).is_empty(), "it has two hours from now");
    time_passes(&mut post);
    outlet.take();
    assert_eq!(count(&mut post, "posting"), 1);
}

#[test]
fn a_refusal_is_said_in_plain_words_and_the_words_of_the_server_are_kept() {
    let (mut post, _provider, mut outlet) = Outlet::start();
    send(&mut post, letter("k1", &[LENA], "Boat"));
    let mut client = outlet.entered();
    heard(&mut client);
    let said = "553 5.7.1 Sender address rejected: not owned by you";
    client.send(format!("{said}\r\n")).unwrap();
    let trouble = troubles(&mut post)[0].clone();
    let plain = "This address does not belong to the account at the provider.";
    assert_eq!(
        (&trouble["reason"], &trouble["details"]),
        (&json!(plain), &json!(said))
    );
    let kept = "SELECT count(*) FROM parcel WHERE error <> ''";
    let kept =
        |post: &mut super::kit::Post| post.app.run(|| statement(kept).one::<(i64,)>()).unwrap();
    assert_eq!(kept(&mut post), Some((1,)));
    post.delete(&format!("/troubles/{}", trouble["id"]));
    assert_eq!(kept(&mut post), Some((0,)), "they go with the notice");
}
