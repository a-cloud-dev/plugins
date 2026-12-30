use acloud::db::statement;
use acloud::host::SettingValue;
use acloud::pages::Answer;
use acloud::secrets;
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

pub fn start() -> (Post, Server) {
    let mut post = Post::start();
    post.app.stand_ins().make_administrator("1");
    let mx = &[(10, "mx.example.com")];
    post.app.stand_ins().names.mx("example.com", mx);
    let server = post.app.server("mx.example.com", 25, Certificate::Unknown);
    (post, server)
}

pub fn delivered(post: &mut Post, server: &mut Server) -> String {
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

pub fn send(post: &mut Post, server: &mut Server, subject: &str) -> String {
    let mail = letter(subject, "lena@example.com", subject, ".At noon");
    post.ask("/send", mail);
    post.deliver_all();
    delivered(post, server)
}

pub fn row(post: &mut Post, at: usize) -> Value {
    post.page(TAB)["signing"]["zones"][0]["records"][at].clone()
}

pub fn publish(post: &mut Post, at: usize) {
    let row = row(post, at);
    let text = |name: &str| row[name].as_str().unwrap().to_owned();
    let (name, value) = (text("name"), text("value"));
    post.app.stand_ins().names.txt(&name, &[&value]);
}

pub fn check(post: &mut Post) {
    assert!(matches!(
        post.post("/domains/check", json!({})),
        Answer::Done
    ));
    post.app.run_workers().unwrap();
}

pub fn pass(post: &mut Post, seconds: i64) {
    let sql = "UPDATE zone SET seen_at = seen_at - $1 * interval '1 second',
                 since = since - $1 * interval '1 second',
                 gone_at = gone_at - $1 * interval '1 second'";
    let made = "UPDATE signer SET made_at = made_at - $1 * interval '1 second'";
    let earlier = move || {
        statement(sql).bind(seconds).execute()?;
        statement(made).bind(seconds).execute()
    };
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

pub fn signing(post: &mut Post) {
    publish(post, 0);
    check(post);
    pass(post, 61 * 60);
    check(post);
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
    check(&mut post);
    assert!(send(&mut post, &mut server, "Oars").contains("DKIM-Signature"));
    assert_eq!(post.page("/")["frame"]["alarm"]["unsigned"], json!([]));

    pass(&mut post, 61 * 60);
    check(&mut post);
    assert!(!send(&mut post, &mut server, "Rope").contains("DKIM-Signature"));
    assert_eq!(post.page(TAB)["signing"]["zones"][0]["stopped"], true);
    assert_eq!(
        post.page("/")["frame"]["alarm"]["unsigned"],
        json!(["example.org"])
    );
    assert_eq!(
        post.ben().page("/")["frame"]["alarm"]["unsigned"],
        json!([])
    );
}

#[test]
fn a_bad_look_and_a_silent_one_do_not_end_the_signing() {
    let (mut post, mut server) = start();
    signing(&mut post);
    let name = "acloud-a._domainkey.example.org";
    post.app.stand_ins().names.txt(name, &["v=DKIM1; p=other"]);
    check(&mut post);
    pass(&mut post, 61 * 60);
    post.app.stand_ins().names.set_broken(name, true);
    check(&mut post);
    assert!(send(&mut post, &mut server, "Boat").contains("DKIM-Signature"));
}

#[test]
fn an_entry_that_is_back_at_the_next_look_changes_nothing() {
    let (mut post, mut server) = start();
    signing(&mut post);
    let value = row(&mut post, 0)["value"].as_str().unwrap().to_owned();
    let name = "acloud-a._domainkey.example.org";
    post.app.stand_ins().names.txt(name, &["v=DKIM1; p=other"]);
    check(&mut post);
    pass(&mut post, 61 * 60);
    post.app.stand_ins().names.txt(name, &[&value]);
    check(&mut post);
    post.app.stand_ins().names.txt(name, &["v=DKIM1; p=other"]);
    check(&mut post);
    assert!(send(&mut post, &mut server, "Boat").contains("DKIM-Signature"));
}

#[test]
fn a_domain_without_an_entry_does_not_hold_up_the_change_of_the_key() {
    let (mut post, _server) = start();
    let both = SettingValue::Text("example.org, example.net".to_owned());
    post.app.set_setting("domains", both);
    signing(&mut post);
    post.post("/domains/key", json!({}));
    check(&mut post);
    publish(&mut post, 0);
    check(&mut post);
    pass(&mut post, 61 * 60);
    check(&mut post);
    pass(&mut post, 7 * DAY);
    check(&mut post);
    assert_eq!(post.page(TAB)["signing"]["changing"], false);
}

#[test]
fn an_exposed_key_ends_at_once_and_its_successor_waits_for_its_entry() {
    let (mut post, mut server) = start();
    signing(&mut post);
    let old = row(&mut post, 0)["value"].clone();
    post.post("/domains/key", json!({"exposed": true}));
    assert!(!send(&mut post, &mut server, "Boat").contains("DKIM-Signature"));
    let page = post.page(TAB);
    assert_eq!(page["signing"]["changing"], false);
    let new = row(&mut post, 0);
    assert_eq!(new["name"], "acloud-b._domainkey.example.org");
    assert_ne!(new["value"], old);
    let gone = post.app.run(|| secrets::sign("acloud-a", b"a letter"));
    assert!(gone.is_err());

    publish(&mut post, 0);
    check(&mut post);
    pass(&mut post, 61 * 60);
    check(&mut post);
    assert!(send(&mut post, &mut server, "Oars").contains("s=acloud-b;"));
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

#[test]
fn only_an_administrator_hears_that_the_mail_server_is_not_running() {
    let (mut post, _server) = start();
    assert_eq!(post.page("/")["frame"]["alarm"]["silent"], false);
    let sql = "UPDATE zone SET due_at = now() - interval '31 minutes'";
    let silent = move || statement(sql).execute();
    post.app.run(silent).unwrap();
    assert_eq!(post.page("/")["frame"]["alarm"]["silent"], true);
    assert_eq!(post.ben().page("/")["frame"]["alarm"]["silent"], false);
}
