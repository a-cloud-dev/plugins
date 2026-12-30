use acloud::db::statement;
use acloud::host::SettingValue;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use acloud::testing::{Certificate, Server};

use super::forwarding::agreed;
use super::judge::Judge;
use super::kit::{Post, letter};

const DAY: i64 = 86_400;
const TAB: &str = "/settings?tab=domains";
const ANSWERS: [&str; 5] = [
    "220 hi\r\n",
    "250-mx.example.com\r\n250 8BITMIME\r\n",
    "250 ok\r\n",
    "250 ok\r\n",
    "354 go\r\n",
];

fn start() -> (Post, Server) {
    let mut post = Post::start();
    post.app.stand_ins().make_administrator("1");
    let mx = &[(10, "mx.example.com")];
    post.app.stand_ins().names.mx("example.com", mx);
    let server = post.app.server("mx.example.com", 25, Certificate::Unknown);
    (post, server)
}

fn delivered(post: &mut Post, server: &mut Server) -> String {
    post.app.run_workers().unwrap();
    let mut client = server.visitor().unwrap();
    let mut last = Vec::new();
    for answer in ANSWERS {
        client.send(answer).unwrap();
        last = client.received().unwrap();
    }
    client.send("250 queued\r\n").unwrap();
    client.received().unwrap_or_default();
    let mail = String::from_utf8(last).unwrap();
    let mail = mail.strip_suffix(".\r\n").unwrap();
    mail.replace("\r\n..", "\r\n.")
}

fn send(post: &mut Post, server: &mut Server, subject: &str) -> String {
    let mail = letter(subject, "lena@example.com", subject, ".At noon");
    post.ask("/send", mail);
    post.deliver_all();
    delivered(post, server)
}

fn row(post: &mut Post, at: usize) -> Value {
    post.page(TAB)["signing"]["zones"][0]["records"][at].clone()
}

fn publish(post: &mut Post, at: usize) {
    let row = row(post, at);
    let text = |name: &str| row[name].as_str().unwrap().to_owned();
    let (name, value) = (text("name"), text("value"));
    post.app.stand_ins().names.txt(&name, &[&value]);
}

fn check(post: &mut Post) {
    assert!(matches!(
        post.post("/domains/check", json!({})),
        Answer::Done
    ));
    post.app.run_workers().unwrap();
}

fn pass(post: &mut Post, seconds: i64) {
    let sql = "UPDATE zone SET seen_at = seen_at - $1 * interval '1 second',
                 since = since - $1 * interval '1 second'";
    let earlier = move || statement(sql).bind(seconds).execute();
    post.app.run(earlier).unwrap();
}

#[test]
fn mail_is_signed_once_the_entry_has_been_seen_for_an_hour() {
    let (mut post, mut server) = start();
    assert_eq!(row(&mut post, 0)["name"], "acloud-a._domainkey.example.org");
    check(&mut post);
    assert_eq!(row(&mut post, 0)["state"], "missing");
    assert!(!send(&mut post, &mut server, "Boat").contains("DKIM-Signature"));

    publish(&mut post, 0);
    check(&mut post);
    assert_eq!(row(&mut post, 0)["state"], "there");
    assert!(!send(&mut post, &mut server, "Oars").contains("DKIM-Signature"));

    pass(&mut post, 61 * 60);
    check(&mut post);
    let mail = send(&mut post, &mut server, "Sails");
    let judge = Judge::new("acloud-a");
    let mail = judge.sealed(&mail);
    assert!(judge.holds(&mail), "{mail}");
    assert!(!judge.holds(&mail.replace("Subject: Sails", "Subject: Nails")));
    assert!(!judge.holds(&mail.replace("At noon", "At nine")));
    for added in [
        "Reply-To: x@example.net",
        "Content-Type: multipart/mixed; boundary=x",
        "Sender: x@example.net",
    ] {
        assert!(!judge.holds(&format!("{added}\r\n{mail}")), "{added}");
    }
    assert!(!judge.holds(&mail.replace("From: ", "From: x@example.net\r\nFrom: ")));
}

fn signing(post: &mut Post) {
    publish(post, 0);
    check(post);
    pass(post, 61 * 60);
    check(post);
}

fn talk(client: &mut acloud::testing::Client, line: &str) {
    client.send(format!("{line}\r\n")).unwrap();
    client.received().unwrap();
}

#[test]
fn what_a_mail_program_hands_in_is_signed_as_it_leaves() {
    let (mut post, mut server) = start();
    signing(&mut post);
    post.app.app_password("1", "ada", "word");
    let mut client = post.app.connect(465).unwrap();
    for line in [
        "EHLO phone",
        "AUTH PLAIN AGFkYQB3b3Jk",
        "MAIL FROM:<1@example.org>",
        "RCPT TO:<lena@example.com>",
        "DATA",
    ] {
        talk(&mut client, line);
    }
    let body = "..dots\r\nline \t end  \r\n\r\n\r\n";
    let head = "from:  Ada\r\n <1@example.org>\r\nTo: a@example.com,\r\n\tb@example.com\r\nSUBJECT:\r\n  Oars";
    talk(&mut client, &format!("{head}\r\n\r\n{body}."));
    let mail = delivered(&mut post, &mut server);
    let judge = Judge::new("acloud-a");
    let mail = judge.sealed(&mail);
    assert!(judge.holds(&mail), "{mail:?}");
}

#[test]
fn mail_that_is_only_passed_on_is_not_signed_as_ours() {
    let (mut post, mut server) = start();
    signing(&mut post);
    let path = agreed(&mut post, "lena@example.com");
    post.put(&path, json!({"on": true}));
    let clear = || statement("DELETE FROM errand").execute();
    post.app.run(clear).unwrap();
    post.arrive("Ben <2@example.org>", "Forged", "Pay here");
    post.app.run_jobs().unwrap();
    let mail = delivered(&mut post, &mut server);
    assert!(mail.contains("Subject: Forged"));
    assert!(!mail.contains("DKIM-Signature"));
}

#[test]
fn a_new_key_takes_over_and_the_old_one_stays_for_a_week() {
    let (mut post, mut server) = start();
    signing(&mut post);
    let old = row(&mut post, 0);
    assert!(matches!(post.post("/domains/key", json!({})), Answer::Done));
    check(&mut post);
    let page = post.page(TAB);
    assert_eq!(page["signing"]["changing"], true);
    let zone = &page["signing"]["zones"][0];
    assert_eq!(
        zone["records"][0]["name"],
        "acloud-b._domainkey.example.org"
    );
    assert_eq!(zone["records"][0]["state"], "missing");
    assert_eq!(zone["records"][1]["name"], old["name"]);
    assert!(send(&mut post, &mut server, "Before").contains("s=acloud-a;"));

    publish(&mut post, 0);
    check(&mut post);
    assert!(send(&mut post, &mut server, "Early").contains("s=acloud-a;"));
    pass(&mut post, 61 * 60);
    check(&mut post);
    assert!(send(&mut post, &mut server, "After").contains("s=acloud-b;"));
    pass(&mut post, 6 * DAY);
    check(&mut post);
    assert_eq!(row(&mut post, 1)["name"], old["name"]);
    pass(&mut post, DAY);
    check(&mut post);
    assert_eq!(row(&mut post, 1)["name"], "example.org");

    post.post("/domains/key", json!({}));
    let next = row(&mut post, 0);
    assert_eq!(next["name"], old["name"]);
    assert_ne!(next["value"], old["value"]);
}

#[test]
fn a_key_cannot_be_changed_while_it_is_changing() {
    let (mut post, _server) = start();
    post.page(TAB);
    let mut change = || matches!(post.post("/domains/key", json!({})), Answer::Done);
    assert!(change());
    assert!(!change());
}

#[test]
fn an_entry_that_is_gone_or_wrong_ends_the_signing_and_silence_does_not() {
    let (mut post, mut server) = start();
    signing(&mut post);
    let name = "acloud-a._domainkey.example.org";
    post.app.stand_ins().names.set_broken(name, true);
    check(&mut post);
    assert_eq!(row(&mut post, 0)["state"], "there");
    assert!(send(&mut post, &mut server, "Boat").contains("DKIM-Signature"));
    post.app.stand_ins().names.set_broken(name, false);
    post.app.stand_ins().names.txt(name, &["v=DKIM1; p=other"]);
    check(&mut post);
    assert_eq!(row(&mut post, 0)["state"], "other");
    assert!(!send(&mut post, &mut server, "Oars").contains("DKIM-Signature"));
}

#[test]
fn the_page_says_what_to_enter_for_the_senders() {
    let (mut post, _server) = start();
    check(&mut post);
    let found = row(&mut post, 1);
    assert_eq!(found["value"], "v=spf1 a:mail.example.org ~all");
    assert_eq!(found["state"], "missing");
    assert_eq!(row(&mut post, 2)["name"], "_dmarc.example.org");
    assert_eq!(post.page(TAB)["signing"]["host_missing"], true);

    let old = "v=spf1 include:shop.example.net -all";
    post.app
        .stand_ins()
        .names
        .txt("example.org", &["other", old]);
    post.app
        .stand_ins()
        .names
        .txt("shop.example.net", &["v=spf1 -all"]);
    check(&mut post);
    let found = row(&mut post, 1);
    let wanted = "v=spf1 a:mail.example.org include:shop.example.net -all";
    assert_eq!(
        (&found["value"], &found["state"]),
        (&json!(wanted), &json!("other"))
    );
}

#[test]
fn only_an_administrator_sees_and_changes_the_entries() {
    let (mut post, _server) = start();
    assert!(post.ben().page(TAB)["signing"].is_null());
    for path in ["/domains/check", "/domains/key"] {
        assert!(
            !matches!(post.post(path, json!({})), Answer::Done),
            "{path}"
        );
    }
}

#[test]
fn a_from_line_that_can_be_read_in_two_ways_is_refused() {
    let (mut post, _server) = start();
    signing(&mut post);
    post.app.app_password("1", "ada", "word");
    let mut client = post.app.connect(465).unwrap();
    talk(&mut client, "EHLO phone");
    talk(&mut client, "AUTH PLAIN AGFkYQB3b3Jk");
    for (from, code) in [
        ("<2@example.org>:1@example.org", "553"),
        ("<2@example.org\u{1}>, 1@example.org", "553"),
        ("1@example.org, 2@example.org", "553"),
        ("2@example.org <1@example.org>", "553"),
        ("1@example.org (<2@example.org>)", "553"),
        ("\"Berg, <x> \\\" Ada\"\r\n\t<1@example.org>", "250"),
        ("=?utf-8?q?J=C3=B6rg?= <1@example.org>", "250"),
        ("1@example.org", "250"),
    ] {
        for line in [
            "MAIL FROM:<1@example.org>",
            "RCPT TO:<2@example.org>",
            "DATA",
        ] {
            talk(&mut client, line);
        }
        client
            .send(format!("From: {from}\r\n\r\nHi\r\n.\r\n"))
            .unwrap();
        let said = String::from_utf8(client.received().unwrap()).unwrap();
        assert!(said.starts_with(code), "{from:?}: {said}");
    }
}

#[test]
fn a_domain_that_was_taken_out_is_checked_anew() {
    let (mut post, mut server) = start();
    signing(&mut post);
    let domains = |post: &mut Post, text: &str| {
        let value = SettingValue::Text(text.to_owned());
        post.app.set_setting("domains", value);
        check(post);
    };
    domains(&mut post, "example.net");
    domains(&mut post, "example.org");
    assert_eq!(post.page(TAB)["signing"]["zones"][0]["signed"], false);
    assert!(!send(&mut post, &mut server, "Boat").contains("DKIM-Signature"));
}
