use acloud::db::statement;
use acloud::host::SettingValue;
use acloud::serde_json::{Value, json};

use super::kit::{Post, refused};

fn code(post: &mut Post) -> String {
    let sql = "SELECT code FROM destination ORDER BY id DESC LIMIT 1";
    let found = post.app.run(|| statement(sql).one::<(String,)>());
    found.ok().flatten().unwrap_or_default().0
}

fn first(post: &mut Post) -> Value {
    post.page("/settings?tab=filters")["forwards"][0].clone()
}

pub fn agreed(post: &mut Post, address: &str) -> String {
    post.post("/forwards", json!({"address": address}));
    let path = format!("/forwards/{}", first(post)["id"]);
    let code = code(post);
    assert_eq!(
        post.ask(&format!("{path}/code"), json!({"code": code})),
        true
    );
    path
}

fn filter(from: &str, forward: &str) -> Value {
    json!({"conditions": {"from": from}, "actions": {"forward": forward}, "enabled": true})
}

fn work(post: &mut Post) {
    let ran = post.app.run_jobs().unwrap_or(usize::MAX);
    assert!(ran < 20, "{ran}");
}

fn errands(post: &mut Post) -> Vec<(String, String, String)> {
    let sql = "SELECT sender, cast(people AS text), blob FROM errand ORDER BY id";
    let found = post
        .app
        .run(|| statement(sql).rows::<(String, String, String)>());
    found.unwrap_or_default()
}

#[test]
fn an_address_agrees_with_its_code_before_anything_goes_there() {
    let mut post = Post::start();
    post.post("/forwards", json!({"address": " 2@Example.org "}));
    let row = first(&mut post);
    assert_eq!(
        (&row["address"], &row["confirmed"]),
        (&json!("2@example.org"), &json!(false))
    );
    refused(post.post("/filters", filter("lena", "2@example.org")));
    refused(post.post("/forwards", json!({"address": "2@example.org"})));
    refused(post.post("/forwards", json!({"address": "1@example.org"})));
    let sent = code(&mut post);
    let row = post.ben().row("/", "Code to forward mail to you");
    assert!(
        row["preview"].as_str().unwrap_or_default().contains(&sent),
        "{row}"
    );

    let path = format!("/forwards/{}/code", first(post.ada())["id"]);
    for _ in 0..5 {
        assert_eq!(post.ask(&path, json!({"code": "no"})), false);
    }
    refused(post.post(&path, json!({"code": sent})));
}

#[test]
fn a_filter_forwards_what_fits_and_keeps_it() {
    let mut post = Post::start();
    let path = agreed(&mut post, "2@example.org");
    post.post("/filters", filter("lena@example.com", "2@example.org"));
    post.arrive("lena@example.com", "Boat", "At noon");
    post.arrive("tom@example.net", "Oars", "Two");
    work(&mut post);
    assert_eq!(post.subjects("/"), ["Oars", "Boat"]);
    assert_eq!(
        post.ben().subjects("/"),
        ["Boat", "Code to forward mail to you"]
    );
    assert_eq!(post.row("/", "Boat")["address"], "lena@example.com");
    refused(post.ada().delete(&path));
}

#[test]
fn all_mail_leaves_for_another_server_but_spam() {
    let mut post = Post::start();
    let path = agreed(&mut post, "lena@example.com");
    let asked = errands(&mut post);
    assert_eq!((asked.len(), asked[0].0.as_str()), (1, ""));
    post.put(&path, json!({"on": true}));
    post.post("/block", json!({"address": "loud@example.net", "on": true}));
    post.arrive("loud@example.net", "Win", "Now");
    post.arrive("tom@example.net", "Oars", "Two");
    work(&mut post);
    let left = errands(&mut post);
    assert_eq!(left.len(), 2);
    let (sender, people, blob) = &left[1];
    assert_eq!(
        (sender.as_str(), people.as_str()),
        ("1@example.org", "[\"lena@example.com\"]")
    );
    let raw = post.app.run(|| acloud::blobs::get(blob)?.bytes());
    let raw = String::from_utf8(raw.unwrap_or_default()).unwrap_or_default();
    assert!(
        raw.starts_with("X-Forwarded-For: 1@example.org\r\nX-Forwarded-To: lena@example.com\r\n")
    );
    assert!(
        raw.contains("Subject: Oars") && !raw.contains("Return-Path"),
        "{raw}"
    );
}

#[test]
fn two_mailboxes_that_forward_to_each_other_stop() {
    let mut post = Post::start();
    let path = agreed(&mut post, "2@example.org");
    post.put(&path, json!({"on": true}));
    let path = agreed(post.ben(), "1@example.org");
    post.put(&path, json!({"on": true}));
    post.ada().arrive("tom@example.net", "Oars", "Two");
    work(&mut post);
    let count = "SELECT count(*) FROM letter WHERE subject = 'Oars'";
    let count = post.app.run(|| statement(count).one::<(i64,)>());
    assert_eq!(count.ok().flatten(), Some((3,)));
}

#[test]
fn without_an_address_of_ones_own_the_reason_is_said() {
    let mut post = Post::start();
    post.app
        .set_setting("domains", SettingValue::Text(String::new()));
    let said = refused(post.post("/forwards", json!({"address": "tom@example.net"})));
    assert!(said.contains("no mail address"), "{said}");
}

#[test]
fn a_mail_waiting_to_be_forwarded_stays_when_the_address_is_taken_off() {
    let mut post = Post::start();
    let path = agreed(&mut post, "lena@example.com");
    let asked = errands(&mut post).len();
    post.put(&path, json!({"on": true}));
    post.arrive("tom@example.net", "Oars", "Two");
    post.delete(&path);
    work(&mut post);
    assert_eq!(errands(&mut post).len(), asked);
}
