use acloud::Error;
use acloud::db::statement;
use acloud::http::Json;
use acloud::serde_json::json;

use super::forwarding::agreed;
use super::kit::Post;
use super::proving::{deliver, know};
use super::spam_known::{LENA, befriend, mark};

const WATCHES: &str = "Watches: cheap discount";

fn silence(post: &mut Post) {
    let nothing = |_: (Vec<String>,)| Err::<Vec<String>, _>(Error::denied());
    post.app.stand_ins().peer("contacts::known", nothing);
}

fn press(post: &mut Post, act: &str, place: &str, subject: &str) -> acloud::serde_json::Value {
    let row = post.row(place, subject)["id"].clone();
    post.deed(act, &[row.as_str().unwrap()], place, "")
}

fn forwarded(post: &mut Post) -> i64 {
    post.app.run_jobs().unwrap();
    let sql = "SELECT count(*) FROM letter WHERE person = '2' AND address = 'lena@example.com'";
    let found = post.app.run(|| statement(sql).one::<(i64,)>());
    found.unwrap().unwrap().0
}

#[test]
fn a_press_while_the_address_book_is_silent_makes_no_friend_a_stranger() {
    let mut post = Post::start();
    agreed(&mut post, "2@example.org");
    let filter = json!({"conditions": {"from": "lena"}, "enabled": true,
        "actions": {"forward": "2@example.org"}});
    post.ask("/filters", filter);
    silence(&mut post);
    post.arrive(LENA, "Boat", "At noon");
    post.arrive("tom@example.net", "Oars", "Buy");
    assert_eq!(forwarded(&mut post), 1);
    for subject in ["Boat", "Oars"] {
        let undo = press(&mut post, "spam", "/", subject);
        assert_eq!(undo["learned"], json!([]));
    }
    post.learn();
    assert_eq!(post.subjects("/?in=spam"), ["Oars", "Boat"]);
    befriend(&mut post);
    post.learn();
    assert_eq!(post.subjects("/"), ["Boat"]);
    assert_eq!(post.subjects("/?in=spam"), ["Oars"]);
    assert_eq!(forwarded(&mut post), 1);
    post.arrive(LENA, "Sails", "Tomorrow");
    assert_eq!(post.subjects("/"), ["Sails", "Boat"]);
}

#[test]
fn a_forged_mail_offers_to_block_nobody() {
    let mut post = Post::start();
    know(&mut post, "example.net", "v=spf1 ip4:192.0.2.0/24 -all");
    befriend(&mut post);
    deliver(&mut post, "x@example.net", LENA, "Boat");
    let undo = press(&mut post, "spam", "/", "Boat");
    assert_eq!(undo["known"], json!([]));
}

#[test]
fn a_mail_forwarded_inside_the_cloud_keeps_its_proof() {
    let mut post = Post::start();
    let path = agreed(&mut post, "2@example.org");
    post.put(&path, json!({"on": true}));
    know(&mut post, "example.net", "v=spf1 ip4:192.0.2.0/24 -all");
    deliver(&mut post, "x@example.net", LENA, "Boat");
    assert_eq!(forwarded(&mut post), 1);
    let sql = "SELECT count(*) FROM letter a JOIN letter b ON b.proof = a.proof \
               WHERE a.person = '1' AND b.person = '2'";
    let same = post.app.run(|| statement(sql).one::<(i64,)>());
    assert_eq!(same.unwrap(), Some((1,)));
}

#[test]
fn what_another_tab_brought_back_is_not_passed_on_again() {
    let mut post = Post::start();
    post.learn();
    mark(&mut post, &["a@example.net", "b@example.net"]);
    agreed(&mut post, "2@example.org");
    let filter = json!({"conditions": {"from": "lena"}, "enabled": true,
        "actions": {"forward": "2@example.org"}});
    post.ask("/filters", filter);
    post.arrive(LENA, WATCHES, "Look");
    let other_tab = |(all,): (Vec<String>,)| {
        statement(
            "UPDATE slot SET keywords = '[]'::jsonb, folder = \
             (SELECT id FROM shelf WHERE person = '1' AND kind = 'inbox') \
             WHERE letter = (SELECT max(id) FROM letter WHERE address = 'lena@example.com')",
        )
        .execute()?;
        Ok(all)
    };
    post.app.stand_ins().peer("contacts::known", other_tab);
    post.learn();
    assert_eq!(forwarded(&mut post), 0);
}

#[test]
fn many_presses_at_once_push_nothing_out_for_good() {
    let mut post = Post::start();
    post.arrive("tom@example.net", WATCHES, "Hi");
    press(&mut post, "spam", "/", WATCHES);
    press(&mut post, "inbox", "/?in=spam", WATCHES);
    post.app
        .run(|| {
            statement(
                "INSERT INTO lesson (person, message, talk, address, words, spam) \
                 SELECT '1', 'm' || n, 't' || n, n || '@example.net', 'oars', true \
                 FROM jsonb_array_elements_text($1) n",
            )
            .bind(Json(json!((1..500).collect::<Vec<_>>())))
            .execute()
        })
        .unwrap();
    post.arrive("mia@example.net", "Oars", "Buy");
    post.arrive("mia@example.net", "Re: Oars", "Buy now");
    let undo = press(&mut post, "spam", "/", "Oars");
    assert_eq!(undo["learned"].as_array().map(Vec::len), Some(1));
    post.post("/undo", undo);
    let good = "SELECT count(*) FROM lesson WHERE NOT spam";
    let good = post.app.run(|| statement(good).one::<(i64,)>());
    assert_eq!(good.unwrap(), Some((1,)));
}
