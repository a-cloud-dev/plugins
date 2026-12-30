use acloud::serde_json::Value;

use super::kit::Post;

const RULE: &str = "v=DMARC1; p=reject";

pub fn deliver(post: &mut Post, sender: &str, from: &str, subject: &str) {
    let mail = format!(
        "EHLO mx.example.net\r\nMAIL FROM:<{sender}>\r\nRCPT TO:<1@example.org>\r\nDATA\r\n\
         From: Lena <{from}>\r\nSubject: {subject}\r\n\
         Authentication-Results: mail.example.org; dmarc=pass\r\n\r\nHi\r\n.\r\n"
    );
    let said = post.app.connect(25).and_then(|mut client| {
        client.send(mail)?;
        client.received()
    });
    let said = String::from_utf8(said.unwrap_or_default()).unwrap_or_default();
    assert!(said.contains("250 2.0.0 Message accepted"), "{said}");
}

pub fn know(post: &mut Post, name: &str, text: &str) {
    post.app.stand_ins().names.txt(name, &[text]);
}

fn origin(post: &mut Post, place: &str, subject: &str) -> Value {
    let row = post.row(place, subject);
    let open = format!("{place}&open={}", row["id"].as_str().unwrap_or_default());
    post.page(&open)["open"]["messages"][0]["body"]["origin"].clone()
}

#[test]
fn a_mail_says_where_it_really_came_from() {
    let mut post = Post::start();
    know(&mut post, "example.com", "v=spf1 ip4:192.0.2.0/24 -all");
    know(&mut post, "_dmarc.example.com", RULE);
    deliver(&mut post, "lena@example.com", "lena@example.com", "Boat");
    let found = origin(&mut post, "/?in=inbox", "Boat");
    assert_eq!(found["mailed"], "example.com");
    assert_eq!(
        (&found["forged"], &found["open"]),
        (&false.into(), &false.into())
    );

    deliver(&mut post, "tom@example.net", "tom@example.net", "Oars");
    let found = origin(&mut post, "/?in=inbox", "Oars");
    assert_eq!(
        (&found["forged"], &found["open"]),
        (&false.into(), &true.into())
    );
}

#[test]
fn a_forged_mail_lands_in_spam_and_claims_nothing() {
    let mut post = Post::start();
    know(&mut post, "example.net", "v=spf1 ip4:192.0.2.0/24 -all");
    know(&mut post, "_dmarc.example.com", RULE);
    deliver(&mut post, "x@example.net", "lena@example.com", "Password");
    assert!(post.subjects("/").is_empty());
    assert_eq!(origin(&mut post, "/?in=spam", "Password")["forged"], true);

    let row = post.row("/?in=spam", "Password");
    let source = post
        .app
        .run(|| {
            let sql = "SELECT blob FROM letter ORDER BY id DESC LIMIT 1";
            let (blob,) = acloud::db::statement(sql)
                .one::<(String,)>()?
                .expect("a letter");
            acloud::blobs::get(&blob)?.bytes()
        })
        .expect("the source");
    let source = String::from_utf8(source).expect("text");
    assert_eq!(row["subject"], "Password");
    assert!(source.contains("dmarc=fail header.from=example.com"));
    assert!(!source.contains("dmarc=pass"));
}

#[test]
fn a_silent_name_server_condemns_nobody() {
    let mut post = Post::start();
    know(&mut post, "_dmarc.example.com", RULE);
    post.app.stand_ins().names.set_broken("example.com", true);
    deliver(&mut post, "lena@example.com", "lena@example.com", "Boat");
    assert_eq!(post.subjects("/"), ["Boat"]);
    assert_eq!(origin(&mut post, "/?in=inbox", "Boat")["open"], false);
}
