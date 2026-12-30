use acloud::pages::Answer;
use acloud::serde_json::json;
use acloud::testing::Certificate;

use super::connecting::{allow, heard};
use super::kit::{refused, text};
use super::outlet::{HOST, Outlet, count, letter, send, time_passes, troubles};

const LENA: &str = "lena@example.com";

#[test]
fn a_mail_goes_out_at_the_server_of_the_provider_and_nowhere_else() {
    let (mut post, _provider, mut outlet) = Outlet::start();
    let mut mail = letter("k1", &[LENA, "2@example.org"], "Boat");
    mail["bcc"] = json!([{"address": "tom@example.com"}]);
    send(&mut post, mail);
    let (mut client, said, mail) = outlet.given();
    let size = said
        .split("SIZE=")
        .nth(1)
        .and_then(|rest| rest.split("\r\n").next());
    assert!(
        size.is_some_and(|size| size.parse::<u64>().is_ok()),
        "{said}"
    );
    assert!(said.starts_with("MAIL FROM:<ben@web.de> SIZE="), "{said}");
    for to in [LENA, "2@example.org", "tom@example.com"] {
        assert!(said.contains(&format!("RCPT TO:<{to}>\r\n")), "{said}");
    }
    assert!(
        mail.contains("From: \"Ada Berg\" <ben@web.de>\r\n"),
        "{mail}"
    );
    assert!(!mail.contains("tom@example.com") && !mail.to_lowercase().contains("bcc:"));
    client.send("250 taken\r\n").unwrap();

    assert_eq!(post.subjects("/?in=sent"), ["Boat"]);
    assert!(troubles(&mut post).is_empty());
    assert_eq!(count(&mut post, "errand"), 0);
    time_passes(&mut post);
    assert!(!outlet.is_called());
    post.whose = None;
    assert!(post.ben().subjects("/").is_empty());
}

#[test]
fn the_password_and_the_mail_go_to_no_server_that_proves_nothing() {
    let (mut post, _provider, outlet) = Outlet::start();
    outlet.shut();
    let mut locked = post.app.server(HOST, 465, Certificate::Unknown);
    let mut open = post.app.server(HOST, 587, Certificate::Unknown);
    send(&mut post, letter("k1", &[LENA], "Boat"));
    if let Ok(mut client) = locked.visitor() {
        assert_eq!(heard(&mut client), "");
    }
    let mut client = open.visitor().unwrap();
    client.send("220 smtp.web.de\r\n").unwrap();
    assert_eq!(heard(&mut client), "EHLO [127.0.0.1]\r\n");
    client
        .send("250-smtp.web.de\r\n250-AUTH PLAIN\r\n250 STARTTLS\r\n")
        .unwrap();
    assert_eq!(heard(&mut client), "STARTTLS\r\n");
    let _ = client.send("220 go\r\n");
    assert_eq!(heard(&mut client), "");
    assert_eq!(
        (count(&mut post, "errand"), count(&mut post, "posting")),
        (0, 1)
    );
}

#[test]
fn a_server_without_encryption_gets_nothing() {
    let (mut post, _provider, outlet) = Outlet::start();
    outlet.shut();
    let mut open = post.app.server(HOST, 587, Certificate::Valid);
    send(&mut post, letter("k1", &[LENA], "Boat"));
    let mut client = open.visitor().unwrap();
    client.send("220 smtp.web.de\r\n").unwrap();
    heard(&mut client);
    client
        .send("250-smtp.web.de\r\n250 AUTH PLAIN LOGIN\r\n")
        .unwrap();
    assert!(!heard(&mut client).contains("AUTH"));
    assert_eq!(troubles(&mut post)[0]["kind"], "unsent");
    assert_eq!(count(&mut post, "errand"), 0);
}

#[test]
fn the_older_way_in_is_taken_where_it_is_the_only_one() {
    let (mut post, _provider, outlet) = Outlet::start();
    outlet.shut();
    let mut open = post.app.server(HOST, 587, Certificate::Valid);
    send(&mut post, letter("k1", &[LENA], "Boat"));
    let mut client = open.visitor().unwrap();
    client.send("220 smtp.web.de\r\n").unwrap();
    heard(&mut client);
    client.send("250-smtp.web.de\r\n250 STARTTLS\r\n").unwrap();
    assert_eq!(heard(&mut client), "STARTTLS\r\n");
    client.send("220 go\r\n").unwrap();
    assert!(client.is_encrypted());
    assert_eq!(heard(&mut client), "EHLO [127.0.0.1]\r\n");
    client
        .send("250-smtp.web.de\r\n250 AUTH LOGIN\r\n")
        .unwrap();
    for (said, answer) in [
        ("AUTH LOGIN\r\n", "334 VXNlcm5hbWU6\r\n"),
        ("YmVuQHdlYi5kZQ==\r\n", "334 UGFzc3dvcmQ6\r\n"),
        ("d29yZA==\r\n", "235 in\r\n"),
    ] {
        assert_eq!(heard(&mut client), said);
        client.send(answer).unwrap();
    }
    assert_eq!(heard(&mut client), "MAIL FROM:<ben@web.de>\r\n");
}

#[test]
fn what_broke_before_the_end_is_tried_again() {
    let (mut post, _provider, mut outlet) = Outlet::start();
    send(&mut post, letter("k1", &[LENA], "Boat"));
    outlet.entered().leave().unwrap();
    assert!(!outlet.is_called());
    assert!(troubles(&mut post).is_empty());
    time_passes(&mut post);
    let mail = outlet.take();
    assert!(mail.contains("Subject: Boat"));
    assert!(troubles(&mut post).is_empty());
}

#[test]
fn a_server_that_is_busy_at_the_end_is_asked_again() {
    let (mut post, _provider, mut outlet) = Outlet::start();
    send(&mut post, letter("k1", &[LENA], "Boat"));
    let (mut client, ..) = outlet.given();
    client.send("451 later\r\n").unwrap();
    assert!(troubles(&mut post).is_empty());
    time_passes(&mut post);
    outlet.take();
}

#[test]
fn a_mail_whose_end_is_unknown_is_never_sent_again_by_itself() {
    let (mut post, _provider, mut outlet) = Outlet::start();
    send(&mut post, letter("k1", &[LENA], "Boat"));
    let (client, _, first) = outlet.given();
    client.leave().unwrap();
    let trouble = troubles(&mut post)[0].clone();
    assert_eq!(
        (&trouble["kind"], &trouble["subject"]),
        (&json!("unsure"), &json!("Boat"))
    );
    for _ in 0..3 {
        time_passes(&mut post);
        post.app.run_jobs().unwrap();
    }
    assert!(!outlet.is_called());

    let path = format!("/troubles/{}/again", trouble["id"]);
    post.post(&path, json!({}));
    refused(post.post(&path, json!({})));
    let second = outlet.take();
    assert_eq!(first, second);
    assert!(troubles(&mut post).is_empty());
    assert!(!outlet.is_called());
}

#[test]
fn a_mail_that_is_left_as_it_is_never_goes_out_again() {
    let (mut post, _provider, mut outlet) = Outlet::start();
    send(&mut post, letter("k1", &[LENA], "Boat"));
    outlet.given().0.leave().unwrap();
    let id = troubles(&mut post)[0]["id"].clone();
    post.delete(&format!("/troubles/{id}"));
    assert!(troubles(&mut post).is_empty());
    time_passes(&mut post);
    assert!(!outlet.is_called());
    assert_eq!(count(&mut post, "posting"), 0);
}

#[test]
fn a_restart_in_the_last_moment_leaves_the_question_and_not_a_second_mail() {
    let (mut post, _provider, mut outlet) = Outlet::start();
    send(&mut post, letter("k1", &[LENA], "Boat"));
    let _open = outlet.given();
    time_passes(&mut post);
    assert!(!outlet.is_called());
    assert_eq!(troubles(&mut post)[0]["kind"], "unsure");
}

#[test]
fn a_refused_mail_is_a_draft_again_and_says_why() {
    let (mut post, _provider, mut outlet) = Outlet::start();
    send(&mut post, letter("k1", &[LENA, "tom@example.com"], "Boat"));
    let mut client = outlet.entered();
    client.send("250 good\r\n").unwrap();
    client.send("250 good\r\n").unwrap();
    client.send("550 no such person\r\n").unwrap();
    assert!(!heard(&mut client).contains("DATA"));
    let trouble = troubles(&mut post)[0].clone();
    assert_eq!(trouble["kind"], "unsent");
    assert_eq!(
        (&trouble["reason"], &trouble["details"]),
        (
            &json!("There is no mailbox tom@example.com."),
            &json!("550 no such person")
        )
    );
    assert_eq!(post.subjects("/?in=drafts"), ["Boat"]);
    assert!(post.subjects("/?in=sent").is_empty());

    post.post(&format!("/troubles/{}/again", trouble["id"]), json!({}));
    assert!(outlet.take().contains("Subject: Boat"));
    assert_eq!(post.subjects("/?in=sent"), ["Boat"]);
}

#[test]
fn a_draft_that_was_changed_since_is_not_sent_in_its_old_form() {
    let (mut post, _provider, mut outlet) = Outlet::start();
    send(&mut post, letter("k1", &[LENA], "Boat"));
    outlet.asked().send("535 no\r\n").unwrap();
    let trouble = troubles(&mut post)[0].clone();
    assert!(
        trouble["reason"].as_str().unwrap().contains("password"),
        "{trouble}"
    );
    let draft = post.row("/?in=drafts", "Boat")["message"].clone();
    let mut newer = letter("k2", &[LENA], "Ship");
    newer["draft"] = draft;
    post.ask("/drafts", newer);
    refused(post.post(&format!("/troubles/{}/again", trouble["id"]), json!({})));
    assert!(!outlet.is_called());
}

#[test]
fn nothing_goes_out_once_mailboxes_are_switched_off() {
    let (mut post, _provider, mut outlet) = Outlet::start();
    post.ask("/send", letter("k1", &[LENA], "Early"));
    post.deliver_all();
    post.ask("/send", letter("k2", &[LENA], "Late"));
    allow(&mut post, "off");
    post.app.run_workers().unwrap();
    post.deliver_all();
    assert!(!outlet.is_called());
    let id = post.whose.take();
    let all = troubles(&mut post);
    let mut subjects: Vec<&str> = all
        .iter()
        .filter_map(|one| one["subject"].as_str())
        .collect();
    subjects.sort_unstable();
    assert_eq!(subjects, ["Early", "Late"]);
    assert!(all.iter().all(|one| one["mailbox"] == json!(id)), "{all:?}");
    allow(&mut post, "own");
    time_passes(&mut post);
    assert!(!outlet.is_called());
}

#[test]
fn a_mailbox_that_was_disconnected_sends_nothing_any_more() {
    let (mut post, provider, mut outlet) = Outlet::start();
    post.ask("/send", letter("k1", &[LENA], "Boat"));
    post.deliver_all();
    post.whose = None;
    post.delete(&format!("/mailboxes/{}", provider.id));
    time_passes(&mut post);
    assert!(!outlet.is_called());
    assert_eq!(count(&mut post, "posting"), 0);
}

#[test]
fn nobody_writes_as_the_mailbox_of_another() {
    let (mut post, _provider, mut outlet) = Outlet::start();
    let mut own = letter("k1", &[LENA], "Boat");
    own["from"] = json!("lena@web.de");
    post.post("/send", own);
    let whose = post.whose.take();
    post.post("/send", letter("k2", &[LENA], "Boat"));
    post.ben();
    let there = format!("/send?box={}", whose.unwrap());
    post.post(&there, letter("k3", &[LENA], "Boat"));
    post.deliver_all();
    assert!(!outlet.is_called());
    assert_eq!(
        (count(&mut post, "errand"), count(&mut post, "posting")),
        (0, 0)
    );
}

#[test]
fn only_the_person_of_a_mailbox_answers_what_became_of_its_mail() {
    let (mut post, _provider, mut outlet) = Outlet::start();
    send(&mut post, letter("k1", &[LENA], "Boat"));
    outlet.given().0.leave().unwrap();
    post.whose = None;
    let trouble = troubles(&mut post)[0].clone();
    assert_eq!(
        (&trouble["kind"], &trouble["from"]),
        (&json!("unsure"), &json!("ben@web.de"))
    );
    let path = format!("/troubles/{}", trouble["id"]);
    post.ben();
    assert!(troubles(&mut post).is_empty());
    let again = format!("{path}/again");
    assert_eq!(post.post(&again, json!({})), Answer::NotFound);
    assert_eq!(post.delete(&path), Answer::NotFound);
    post.ada();
    assert_eq!(troubles(&mut post).len(), 1);
    post.post(&again, json!({}));
    assert!(outlet.take().contains("Subject: Boat"));
    assert!(troubles(&mut post).is_empty());
}

#[test]
fn signatures_of_the_person_are_there_in_every_mailbox() {
    let (mut post, _provider, _outlet) = Outlet::start();
    let id = post.whose.take();
    let input = json!({"name": "Short", "body": text("Ada"), "for_new": true, "for_replies": true});
    post.post("/signatures", input);
    post.whose = id;
    assert_eq!(
        post.page("/")["frame"]["signatures"][0]["name"],
        json!("Short")
    );
}
