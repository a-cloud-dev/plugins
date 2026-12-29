use acloud::db::statement;
use acloud::host::SettingValue;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use acloud::testing::{Certificate, Client, Server};

use super::kit::{Post, refused};

const HELLO: &str = "* OK [CAPABILITY IMAP4rev1 AUTH=PLAIN] ready\r\n";

pub fn start() -> Post {
    let mut post = Post::start();
    allow(&mut post, "own");
    post
}

pub fn allow(post: &mut Post, choice: &str) {
    let choice = SettingValue::Text(choice.to_owned());
    post.app.set_setting("mailboxes", choice);
}

pub fn accounts(post: &mut Post) -> Vec<Value> {
    let page = post.page("/settings?tab=accounts");
    page["accounts"].as_array().unwrap().clone()
}

fn account(post: &mut Post) -> Value {
    accounts(post).first().cloned().unwrap_or_default()
}

pub fn add(post: &mut Post, address: &str) -> i64 {
    let id = post.ask("/mailboxes", json!({"address": address}));
    id.as_i64()
        .unwrap_or_else(|| id.as_str().unwrap().parse().unwrap())
}

pub fn enter(post: &mut Post, id: i64, input: Value) -> Answer {
    let answer = post.post(&format!("/mailboxes/{id}/password"), input);
    post.app.run_workers().unwrap();
    answer
}

pub fn heard(client: &mut Client) -> String {
    String::from_utf8(client.received().unwrap()).unwrap()
}

pub fn greeted(server: &mut Server) -> Client {
    let mut client = server.visitor().unwrap();
    client.send(HELLO).unwrap();
    client
}

pub fn signing_in(server: &mut Server) -> (Client, String) {
    let mut client = greeted(server);
    let command = heard(&mut client);
    assert!(command.ends_with(" AUTHENTICATE PLAIN\r\n"), "{command}");
    client.send("+ \r\n").unwrap();
    let key = heard(&mut client);
    (client, key)
}

pub fn state(post: &mut Post) -> (String, String) {
    let row = account(post);
    let word = |name: &str| row[name].as_str().unwrap_or_default().to_owned();
    (word("state"), word("trouble"))
}

pub fn is(state: &str, trouble: &str) -> (String, String) {
    (state.to_owned(), trouble.to_owned())
}

#[test]
fn nobody_connects_a_mailbox_until_it_is_allowed() {
    let mut post = Post::start();
    let page = post.page("/");
    assert_eq!(page["frame"]["may_connect"], false);
    refused(post.post("/mailboxes", json!({"address": "ada@web.de"})));
    allow(&mut post, "own");
    assert_eq!(post.page("/")["frame"]["may_connect"], true);
    add(&mut post, "ada@web.de");
}

#[test]
fn a_known_provider_needs_only_the_password() {
    let mut post = start();
    let mut server = post.app.server("imap.web.de", 993, Certificate::Valid);
    let id = add(&mut post, " Ada@WEB.de ");
    let row = account(&mut post);
    assert_eq!(
        (&row["address"], &row["state"]),
        (&json!("ada@web.de"), &json!("asking"))
    );
    assert!(
        row["hint"]["text"].as_str().unwrap().contains("IMAP"),
        "{row}"
    );
    assert!(
        row["hint"]["link"]
            .as_str()
            .unwrap()
            .starts_with("https://hilfe.web.de/")
    );

    enter(&mut post, id, json!({"password": "sea-word"}));
    assert_eq!(state(&mut post), is("checking", ""));
    let (mut client, key) = signing_in(&mut server);
    assert_eq!(key, "AGFkYUB3ZWIuZGUAc2VhLXdvcmQ=\r\n");
    client.send("a1 OK in\r\n").unwrap();

    assert_eq!(state(&mut post), is("on", ""));
    let frame = post.page("/")["frame"].clone();
    assert_eq!(frame["mailboxes"][1]["address"], "ada@web.de");
    post.whose = Some(id);
    assert_eq!(
        post.page("/")["frame"]["identities"][0]["address"],
        "ada@web.de"
    );
}

#[test]
fn the_password_is_in_no_table() {
    let mut post = start();
    let id = add(&mut post, "ada@web.de");
    enter(&mut post, id, json!({"password": "sea-word"}));
    let row = post.app.run(|| {
        statement("SELECT concat(address, server, login, state, trouble) FROM connected")
            .one::<(String,)>()
    });
    let (row,) = row.unwrap().unwrap();
    assert!(
        row.contains("ada@web.de") && !row.contains("sea-word"),
        "{row}"
    );
    assert!(!format!("{:?}", post.page("/settings?tab=accounts")).contains("sea-word"));
}

#[test]
fn a_refused_password_is_told_and_not_tried_again() {
    let mut post = start();
    let mut server = post.app.server("posteo.de", 993, Certificate::Valid);
    let id = add(&mut post, "ada@posteo.de");
    enter(&mut post, id, json!({"password": "wrong"}));
    let (mut client, _) = signing_in(&mut server);
    client
        .send("* 1 news\r\na1 NO [AUTHENTICATIONFAILED] no\r\n")
        .unwrap();
    assert_eq!(state(&mut post), is("asking", "refused"));
    due(&mut post);
    assert!(server.visitor().is_err());
    assert_eq!(post.page("/")["frame"]["mailboxes"], json!([]));

    enter(&mut post, id, json!({"password": "right"}));
    let (mut client, _) = signing_in(&mut server);
    client.send("a1 OK in\r\n").unwrap();
    assert_eq!(state(&mut post), is("on", ""));
}

fn due(post: &mut Post) {
    let now = "UPDATE connected SET due_at = now() - interval '1 second'";
    post.app.run(|| statement(now).execute()).unwrap();
    post.app.news_were_missed().unwrap();
}

#[test]
fn a_busy_or_silent_server_is_not_a_wrong_password() {
    let mut post = start();
    let id = add(&mut post, "ada@posteo.de");
    enter(&mut post, id, json!({"password": "right"}));
    assert_eq!(state(&mut post), is("asking", "unreachable"));

    let mut server = post.app.server("posteo.de", 993, Certificate::Valid);
    enter(&mut post, id, json!({"password": "right"}));
    let (mut client, _) = signing_in(&mut server);
    client.send("a1 NO [UNAVAILABLE] later\r\n").unwrap();
    assert_eq!(state(&mut post), is("asking", "unreachable"));
}

#[test]
fn the_password_goes_to_no_server_with_a_false_certificate() {
    let mut post = start();
    let mut server = post.app.server("posteo.de", 993, Certificate::Unknown);
    let id = add(&mut post, "ada@posteo.de");
    enter(&mut post, id, json!({"password": "right"}));
    if let Ok(mut client) = server.visitor() {
        assert_eq!(heard(&mut client), "");
    }
    assert_eq!(state(&mut post), is("asking", "unreachable"));
}

#[test]
fn the_server_of_a_company_is_found() {
    let mut post = start();
    let mut server = post
        .app
        .server("imap.harbour.example", 993, Certificate::Valid);
    let id = add(&mut post, "ada@harbour.example");
    assert_eq!(state(&mut post), is("looking", ""));
    let mut outlet = post
        .app
        .server("smtp.harbour.example", 465, Certificate::Valid);
    post.app.run_workers().unwrap();
    greeted(&mut server);
    let mut client = outlet.visitor().unwrap();
    client.send("220 smtp.harbour.example\r\n").unwrap();
    assert_eq!(heard(&mut client), "EHLO [127.0.0.1]\r\n");
    client.send("250 smtp.harbour.example\r\n").unwrap();
    let row = account(&mut post);
    assert_eq!(
        [&row["state"], &row["server"], &row["outlet"]],
        ["asking", "imap.harbour.example", "smtp.harbour.example"]
    );
    refused(enter(&mut post, id, json!({"password": "right"})));
    let input = json!({"password": "right", "outlet": "smtp.harbour.example"});
    enter(&mut post, id, input);
    assert_eq!(
        signing_in(&mut server).1,
        "AGFkYUBoYXJib3VyLmV4YW1wbGUAcmlnaHQ=\r\n"
    );
}

#[test]
fn a_domain_at_a_known_provider_is_recognised() {
    let mut post = start();
    post.app
        .stand_ins()
        .names
        .mx("harbour.example", &[(1, "aspmx.l.google.com")]);
    post.app.stand_ins().names.mx(
        "office.example",
        &[(0, "office-example.mail.protection.outlook.com")],
    );
    post.app
        .stand_ins()
        .names
        .mx("fake.example", &[(0, "notgoogle.com")]);
    for (domain, state, server, trouble) in [
        ("harbour", "asking", "imap.gmail.com", ""),
        ("office", "unfound", "", "microsoft"),
        ("fake", "unfound", "", ""),
    ] {
        let id = add(&mut post, &format!("ada@{domain}.example"));
        post.app.run_workers().unwrap();
        let row = account(&mut post);
        assert_eq!(
            [&row["state"], &row["server"], &row["trouble"]],
            [state, server, trouble]
        );
        post.delete(&format!("/mailboxes/{id}"));
    }
}

#[test]
fn an_unknown_server_is_named_by_hand() {
    let mut post = start();
    let id = add(&mut post, "ada@harbour.example");
    post.app.run_workers().unwrap();
    assert_eq!(state(&mut post), is("unfound", ""));
    refused(enter(&mut post, id, json!({"password": "right"})));
    for server in [
        "10.0.0.1",
        "localhost",
        "a b.example",
        "https://x.example/",
        "",
    ] {
        refused(enter(
            &mut post,
            id,
            json!({"password": "right", "server": server}),
        ));
    }
    let mut server = post.app.server("in.boats.example", 993, Certificate::Valid);
    let mut input = json!({"password": "right", "server": " In.Boats.Example ", "login": "ada7"});
    refused(enter(&mut post, id, input.clone()));
    assert_eq!(account(&mut post)["outlet"], "", "nothing was guessed");
    input["outlet"] = json!("in.boats.example");
    enter(&mut post, id, input);
    assert_eq!(signing_in(&mut server).1, "AGFkYTcAcmlnaHQ=\r\n");
    assert_eq!(account(&mut post)["outlet"], "in.boats.example");
    let input = json!({"password": "right", "server": "", "outlet": "Out.Boats.example"});
    enter(&mut post, id, input);
    assert_eq!(account(&mut post)["outlet"], "out.boats.example");
    let input = json!({"password": "right", "outlet": "10.0.0.1"});
    refused(enter(&mut post, id, input));
}

#[test]
fn the_guess_of_the_way_out_is_shown_before_it_gets_the_password() {
    let mut post = start();
    for (server, guess, is_fixed) in [
        ("imap.boats.example", "smtp.boats.example", false),
        ("mail.boats.example", "mail.boats.example", false),
        ("imap.example", "imap.example", false),
        ("imap.ionos.de", "smtp.ionos.de", true),
        ("imap.strato.de", "smtp.strato.de", true),
    ] {
        let id = add(&mut post, "ada@harbour.example");
        post.app.run_workers().unwrap();
        let known = "UPDATE connected SET server = $1, state = 'asking'";
        let known = || statement(known).bind(server.to_owned()).execute();
        post.app.run(known).unwrap();
        let row = account(&mut post);
        assert_eq!(
            (&row["outlet"], &row["is_fixed"]),
            (&json!(guess), &json!(is_fixed)),
            "{server}"
        );
        post.delete(&format!("/mailboxes/{id}"));
    }
}

#[test]
fn a_typed_way_out_is_never_quietly_replaced() {
    let mut post = start();
    let id = add(&mut post, "ada@harbour.example");
    post.app.run_workers().unwrap();
    let mut input = json!({
        "password": "right", "server": "imap.ionos.de", "login": "ada", "outlet": "smtp.boats.example",
    });
    let said = refused(enter(&mut post, id, input.clone()));
    assert!(said.contains("smtp.ionos.de"), "{said}");
    assert_eq!(state(&mut post), is("unfound", ""));
    input["outlet"] = json!("smtp.ionos.de");
    enter(&mut post, id, input);
    assert_eq!(account(&mut post)["outlet"], "smtp.ionos.de");
}

#[test]
fn what_cannot_be_connected_is_said_at_once() {
    let mut post = start();
    for (address, word) in [
        ("ada", "address"),
        ("ada@", "address"),
        ("ada@example.org", "a.cloud"),
        ("ada@outlook.com", "Microsoft"),
    ] {
        let said = refused(post.post("/mailboxes", json!({"address": address})));
        assert!(said.contains(word), "{address}: {said}");
    }
    let id = add(&mut post, "ada@web.de");
    assert!(
        add(&mut post, "ada@web.de") != id,
        "an unfinished one begins again"
    );
    assert_eq!(accounts(&mut post).len(), 1);
    connect(&mut post);
    refused(post.post("/mailboxes", json!({"address": "ada@web.de"})));
    for number in 1..10 {
        add(&mut post, &format!("ada{number}@web.de"));
    }
    connect(&mut post);
    refused(post.post("/mailboxes", json!({"address": "more@web.de"})));
}

pub fn connect(post: &mut Post) {
    let on = "UPDATE connected SET state = 'on', due_at = now() + interval '1 hour'";
    post.app.run(|| statement(on).execute()).unwrap();
}

#[test]
fn passwords_are_not_guessed_through_us() {
    let mut post = start();
    let id = add(&mut post, "ada@web.de");
    let path = format!("/mailboxes/{id}/password");
    for number in 0..30 {
        post.post(&path, json!({"password": format!("guess{number}")}));
    }
    let said = refused(post.post(&path, json!({"password": "guess"})));
    assert!(said.contains("tomorrow"), "{said}");
}

#[test]
fn nobody_reaches_the_mailbox_of_another() {
    let mut post = start();
    let id = add(&mut post, "ada@web.de");
    connect(&mut post);
    post.ben();
    assert_eq!(accounts(&mut post), Vec::<Value>::new());
    for answer in [
        post.post(
            &format!("/mailboxes/{id}/password"),
            json!({"password": "x"}),
        ),
        post.delete(&format!("/mailboxes/{id}")),
        post.get(&format!("/?box={id}")),
    ] {
        assert!(matches!(answer, Answer::NotFound), "{answer:?}");
    }
    assert_eq!(accounts(post.ada()).len(), 1);
}

#[test]
fn a_mailbox_that_was_switched_off_is_not_shown_and_not_asked() {
    let mut post = start();
    let mut server = post.app.server("imap.web.de", 993, Certificate::Valid);
    let id = add(&mut post, "ada@web.de");
    enter(&mut post, id, json!({"password": "word"}));
    signing_in(&mut server).0.send("a1 OK in\r\n").unwrap();
    allow(&mut post, "off");
    due(&mut post);
    assert!(server.visitor().is_err());
    assert_eq!(post.page("/")["frame"]["mailboxes"], json!([]));
    assert!(matches!(post.get(&format!("/?box={id}")), Answer::NotFound));
    allow(&mut post, "own");
    assert_eq!(
        post.page("/")["frame"]["mailboxes"][1]["address"],
        "ada@web.de"
    );
}

#[test]
fn a_mailbox_gets_a_name_of_its_owner_only() {
    let mut post = start();
    let id = add(&mut post, "ada@web.de");
    let path = format!("/mailboxes/{id}/name");
    post.put(&path, json!({"name": "  Club \n mail "}));
    assert_eq!(account(&mut post)["name"], "Club mail");
    let long = post.put(&path, json!({"name": "a".repeat(61)}));
    assert!(refused(long).contains("60"));
    post.ben();
    assert!(matches!(
        post.put(&path, json!({"name": "Mine"})),
        Answer::NotFound
    ));
}
