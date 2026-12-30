use acloud::db::statement;
use acloud::secrets;
use acloud::serde_json::json;
use mail::office::{self, Receiving};
use mail::smtp::Handed;

use super::judge::Judge;
use super::kit::letter;
use super::signing::{delivered, signing, start};

fn talk(client: &mut acloud::testing::Client, line: &str) {
    client.send(format!("{line}\r\n")).unwrap();
    client.received().unwrap();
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
        (
            "=?utf-8?q?\"?= <2@example.org>, =?utf-8?q?\"?= <1@example.org>",
            "553",
        ),
        ("\"=?utf-8?q?Ada?=\" <1@example.org>", "250"),
        ("1@example.org (Ada (at home))", "553"),
        ("1@example.org (Ada)", "250"),
        ("Ada (Office) [North] <1@example.org>", "250"),
        ("Ada (2@example.org) <1@example.org>", "553"),
        ("=?utf-8?q?Ada?= (Office) <1@example.org>", "553"),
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
        assert_eq!(said.contains("The form of the"), code == "553", "{said}");
    }
}

#[test]
fn a_loose_from_line_is_written_anew_and_signed() {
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
    let mail = "from: 1@example.org (Cron, at home)\r\n\r\nHi\r\n.\r\n";
    client.send(mail).unwrap();
    client.received().unwrap();
    let mail = delivered(&mut post, &mut server);
    assert!(mail.contains("from: \"Cron, at home\"\r\n <1@example.org>\r\n"));
    assert!(mail.starts_with("DKIM-Signature"));
}

#[test]
fn a_mail_that_cannot_be_signed_waits_and_never_leaves_unsigned() {
    let (mut post, mut server) = start();
    signing(&mut post);
    post.app.run(|| secrets::remove("acloud-a")).unwrap();
    post.ask(
        "/send",
        letter("Boat", "lena@example.com", "Boat", "At noon"),
    );
    post.deliver_all();
    post.app.run_workers().unwrap();
    assert!(server.visitor().is_err());
    let waiting = "SELECT attempts, said FROM errand";
    let waiting = move || statement(waiting).one::<(i32, String)>();
    let (attempts, said) = post.app.run(waiting).unwrap().unwrap();
    assert_eq!(
        (attempts, said.as_str()),
        (1, "The mail could not be signed yet")
    );

    post.app.run(|| secrets::public_key("acloud-a")).unwrap();
    let due = "UPDATE errand SET next_at = now()";
    let again = move || {
        statement(due).execute()?;
        mail::gate::call(mail::gate::OUTBOX)
    };
    post.app.run(again).unwrap();
    assert!(delivered(&mut post, &mut server).starts_with("DKIM-Signature"));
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
fn a_file_taken_from_a_broken_mail_is_encoded_anew() {
    let (mut post, mut server) = start();
    signing(&mut post);
    let raw = "From: <lena@example.com>\r\nTo: <1@example.org>\r\nSubject: Map\r\n\
        MIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=edge\r\n\r\n--edge\r\n\
        Content-Type: text/plain\r\nContent-Disposition: attachment; filename=a.txt\r\n\
        Content-Transfer-Encoding: base64\r\n\r\n\
        QSBt\rYXAg\nb2Yg\r\ndGhlIGJheQ==\r\n--edge--\r\n";
    let mail = Handed {
        from: "lena@example.com".to_owned(),
        to: vec!["1@example.org".to_owned()],
        helo: "out.example.com".to_owned(),
        peer: "192.0.2.7".to_owned(),
        secure: true,
        proof: None,
        pieces: Vec::new(),
        last: raw.into(),
    };
    let host = "mail.example.org".to_owned();
    let taken = post.app.run(|| office::receive(&Receiving { host, mail }));
    assert_eq!(taken.unwrap().code, 250);
    let newest = || statement("SELECT max(id) FROM letter").one::<(i64,)>();
    let (id,) = post.app.run(newest).unwrap().unwrap();

    let mut answer = letter("Map", "lena@example.com", "Map", "Here");
    answer["kept"] = json!([{"message": id.to_string(), "index": 0, "name": "a.txt", "size": 9}]);
    post.ask("/send", answer);
    post.deliver_all();
    let mail = delivered(&mut post, &mut server);

    assert!(
        mail.contains("\r\n\r\nQSBtYXAgb2YgdGhlIGJheQ==\r\n"),
        "{mail}"
    );
    let judge = Judge::new("acloud-a");
    assert!(judge.holds(&judge.sealed(&mail)));
}

#[test]
fn a_mail_that_begins_with_a_folded_line_is_refused() {
    let (mut post, _server) = start();
    post.app.app_password("1", "ada", "word");
    let mut client = post.app.connect(465).unwrap();
    for line in [
        "EHLO phone",
        "AUTH PLAIN AGFkYQB3b3Jk",
        "MAIL FROM:<1@example.org>",
        "RCPT TO:<2@example.org>",
        "DATA",
    ] {
        talk(&mut client, line);
    }
    client
        .send(" From: 1@example.org\r\n\r\nHi\r\n.\r\n")
        .unwrap();
    let said = String::from_utf8(client.received().unwrap()).unwrap();
    assert!(said.starts_with("553"), "{said}");
}
