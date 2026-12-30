use acloud::db::statement;
use acloud::serde_json::json;
use mail::connected;

use super::kit::{Post, mailbox};
use super::proving::{deliver, know};

const LENA: &str = "lena@example.com";
const CHEAP: &str = "Discount cheap watches";

fn report(post: &mut Post, person: &str, address: &str) {
    let text = "INSERT INTO lesson (person, message, address, words, spam) \
                VALUES ($1, $1 || $2, $2, '', true)";
    let row = statement(text)
        .bind(person.to_owned())
        .bind(address.to_owned());
    post.app.run(|| row.execute()).expect("a lesson");
}

fn mark(post: &mut Post, senders: &[&str]) {
    for sender in senders {
        let id = post.arrive(sender, CHEAP, "Buy");
        let talk = "SELECT talk FROM letter WHERE id = cast($1 AS bigint)";
        let talk = post.app.run(|| statement(talk).bind(id).one::<(i64,)>());
        let talk = talk.unwrap().unwrap().0.to_string();
        let undo = post.deed("spam", &[&talk], "inbox", "");
        assert_eq!(undo["learned"].as_array().unwrap().len(), 1);
    }
}

fn befriend(post: &mut Post) {
    let known = |(all,): (Vec<String>,)| {
        let held = all.into_iter().filter(|one| one == LENA);
        Ok(held.collect::<Vec<_>>())
    };
    post.app.stand_ins().peer("contacts::known", known);
}

#[test]
fn one_press_on_a_conversation_of_two_strangers_counts_each_word_once() {
    let mut post = Post::start();
    post.arrive("a@example.net", CHEAP, "Buy");
    post.arrive("b@example.net", &format!("Re: {CHEAP}"), "Buy");
    let row = post.row("/", CHEAP);
    assert_eq!(row["count"], 2);
    post.deed("spam", &[row["id"].as_str().unwrap()], "inbox", "");
    post.arrive("c@example.net", "Cheap discount watches", "Hello");
    assert_eq!(post.subjects("/"), ["Cheap discount watches"]);
    mark(&mut post, &["d@example.net"]);
    post.arrive("e@example.net", "Watches cheap discount", "Buy");
    assert_eq!(post.subjects("/"), ["Cheap discount watches"]);
}

#[test]
fn somebody_in_the_address_book_comes_back_out_of_spam() {
    let mut post = Post::start();
    post.learn();
    befriend(&mut post);
    for person in ["7", "8"] {
        report(&mut post, person, LENA);
        report(&mut post, person, "prize@example.net");
    }
    mark(&mut post, &["a@example.net", "b@example.net"]);
    let boat = post.arrive(LENA, "Boat", "At noon");
    post.deed("category", &[&boat], "spam", "updates");
    post.arrive("prize@example.net", "Prize", "Claim it");
    post.arrive("Lena <lena@example.com>", "Watches: cheap discount", "Look");
    post.learn();
    assert_eq!(post.subjects("/?in=spam"), ["Prize", CHEAP, CHEAP]);
    let mut shown = post.subjects("/?in=all");
    shown.sort_unstable();
    assert_eq!(shown, ["Boat", "Watches: cheap discount"]);
}

#[test]
fn what_a_person_or_the_origin_check_put_into_spam_stays_there() {
    let mut post = Post::start();
    know(&mut post, "_dmarc.example.com", "v=DMARC1; p=reject");
    post.learn();
    befriend(&mut post);
    deliver(&mut post, "x@example.net", LENA, "Password");
    let boat = post.arrive(LENA, "Boat", "At noon");
    post.deed("spam", &[&boat], "inbox", "");
    post.learn();
    assert_eq!(post.subjects("/?in=spam"), ["Boat", "Password"]);
}

#[test]
fn a_press_spares_the_known_people_of_the_conversation() {
    let mut post = Post::start();
    befriend(&mut post);
    post.arrive(LENA, "Boat", "At noon");
    post.arrive("b@example.net", "Re: Boat", "Buy");
    let row = post.row("/", "Boat")["id"].clone();
    let undo = post.deed("spam", &[row.as_str().unwrap()], "inbox", "");
    assert_eq!(undo["learned"].as_array().unwrap().len(), 1);
    assert_eq!(post.subjects("/"), ["Boat"]);
    assert_eq!(post.subjects("/?in=spam").len(), 1);
    post.arrive(LENA, "Oars", "Hi");
    post.arrive("b@example.net", "Sails", "Buy");
    assert_eq!(post.subjects("/"), ["Oars", "Boat"]);
}

#[test]
fn a_forged_sender_does_not_condemn_the_real_one() {
    let mut post = Post::start();
    know(&mut post, "example.net", "v=spf1 ip4:192.0.2.0/24 -all");
    know(&mut post, "_dmarc.example.com", "v=DMARC1; p=none");
    deliver(&mut post, "x@example.net", LENA, "Password");
    let row = post.row("/", "Password")["id"].clone();
    let undo = post.deed("spam", &[row.as_str().unwrap()], "inbox", "");
    assert_eq!(undo.get("learned"), Some(&json!([])));
    assert_eq!(post.subjects("/?in=spam"), ["Password"]);
    post.arrive(LENA, "Boat", "At noon");
    assert_eq!(post.subjects("/"), ["Boat"]);
}

#[test]
fn a_person_with_several_mailboxes_reports_once() {
    let mut post = Post::start();
    let id = post.app.run(|| mailbox("7", "7@example.com")).unwrap();
    let left = "INSERT INTO inherited (owner, person, address) VALUES ('9', '7', '9@example.org')";
    post.app.run(|| statement(left).execute()).unwrap();
    for person in ["7", "9", &connected::owner(id)] {
        report(&mut post, person, "prize@example.net");
    }
    post.arrive("prize@example.net", "Prize", "Claim it");
    assert_eq!(post.subjects("/"), ["Prize"]);
    report(&mut post, "8", "prize@example.net");
    post.arrive("prize@example.net", "Again", "Claim it");
    assert_eq!(post.subjects("/"), ["Prize"]);
}

#[test]
fn a_very_long_conversation_does_not_hide_what_was_read_lately() {
    let mut post = Post::start();
    let long = post.arrive("mia@example.com", "Harbour", "Hello");
    let good = post.arrive("tom@example.com", CHEAP, "For the museum");
    post.deed("read", &[&long, &good], "inbox", "");
    let grow = || {
        for _ in 0..10 {
            let sql = "INSERT INTO letter (person, talk, blob, size, arrived_at, subject, topic, \
                       sender, address, recipients, copies, files, preview, shape) \
                       SELECT person, talk, blob, size, arrived_at - interval '1 day', subject, \
                       topic, sender, address, recipients, copies, files, preview, shape \
                       FROM letter WHERE subject = 'Harbour'";
            statement(sql).execute()?;
        }
        let sql = "INSERT INTO slot (folder, uid, letter, seq, seen, answered, flagged, deleted, \
                   draft, keywords, since) SELECT s.folder, 1000 + l.id, l.id, 1000 + l.id, true, \
                   false, false, false, false, '[]'::jsonb, s.since FROM letter l \
                   JOIN letter f ON f.talk = l.talk AND f.id < l.id JOIN slot s ON s.letter = f.id \
                   WHERE l.subject = 'Harbour'";
        statement(sql).execute()
    };
    assert!(post.app.run(grow).unwrap() > 1000);
    mark(&mut post, &["a@example.net", "b@example.net"]);
    post.arrive("c@example.net", "Cheap discount watches", "Buy");
    let place = "SELECT f.kind FROM letter l JOIN slot s ON s.letter = l.id \
                 JOIN shelf f ON f.id = s.folder WHERE l.subject = 'Cheap discount watches'";
    let place = post.app.run(|| statement(place).one::<(String,)>());
    assert_eq!(place.unwrap().unwrap().0, "inbox");
}
