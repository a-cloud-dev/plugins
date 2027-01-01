use acloud::Error;
use acloud::db::statement;
use acloud::serde_json::json;

use super::forwarding::agreed;
use super::kit::{Post, letter};
use super::proving::{deliver, know};
use super::spam_known::{LENA, befriend, mark, report};

const WATCHES: &str = "Watches: cheap discount";
const LENAS: &str = "Lena <lena@example.com>";

fn wary() -> Post {
    let mut post = Post::start();
    post.learn();
    mark(&mut post, &["a@example.net", "b@example.net"]);
    post
}

fn spam(post: &mut Post) -> usize {
    let all = post.subjects("/?in=spam");
    all.iter().filter(|one| *one == WATCHES).count()
}

#[test]
fn a_stranger_in_a_conversation_with_a_customer_stays_a_stranger() {
    let mut post = Post::start();
    let customer = "customer@example.com";
    post.arrive(customer, "Order", "Two boats");
    let mut answer = letter("k", customer, "Re: Order", "Gladly");
    answer["to"][0]["name"] = json!("d@example.net, Dora");
    post.ask("/send", answer);
    post.deliver_all();
    post.arrive("c@example.net", "Re: Order", "Buy");
    let row = post.row("/", "Order");
    assert_eq!(row["count"], 3);
    let undo = post.deed("spam", &[row["id"].as_str().unwrap()], "inbox", "");
    assert_eq!(undo["learned"].as_array().unwrap().len(), 1);
    assert_eq!(undo["moved"][0]["messages"].as_array().unwrap().len(), 1);
    assert_eq!(post.subjects("/"), ["Order"]);
    let taught = post
        .app
        .run(|| statement("SELECT address FROM lesson").rows::<(String,)>());
    assert_eq!(taught.unwrap(), [("c@example.net".to_owned(),)]);

    post.arrive("d@example.net", "Re: Order", "Me too");
    for person in ["7", "8"] {
        report(&mut post, person, "d@example.net");
        report(&mut post, person, customer);
    }
    post.arrive("d@example.net", "Prize", "Claim it");
    post.arrive(customer, "Thanks", "They float");
    assert_eq!(post.subjects("/"), ["Thanks", "Order"]);
}

#[test]
fn only_mail_whose_origin_is_certain_comes_back() {
    let mut post = wary();
    know(
        &mut post,
        "mail.example.com",
        "v=spf1 ip4:192.0.2.0/24 -all",
    );
    know(&mut post, "example.net", "v=spf1 ip4:192.0.2.0/24 -all");
    deliver(&mut post, "x@other.example", LENA, WATCHES);
    deliver(&mut post, "x@example.net", LENA, WATCHES);
    deliver(&mut post, "x@mail.example.com", LENA, WATCHES);
    assert_eq!(spam(&mut post), 3);
    befriend(&mut post);
    post.learn();
    assert_eq!(post.subjects("/"), [WATCHES]);
    assert_eq!(post.row("/", WATCHES)["count"], 1);
    let left = "SELECT count(*) FROM letter l JOIN slot s ON s.letter = l.id \
                JOIN shelf f ON f.id = s.folder \
                WHERE f.kind = 'spam' AND l.address = 'lena@example.com'";
    let left = post.app.run(|| statement(left).one::<(i64,)>());
    assert_eq!(left.unwrap(), Some((2,)));
}

#[test]
fn a_silent_address_book_decides_nothing() {
    let mut post = wary();
    post.app
        .stand_ins()
        .peer("contacts::known", |_: (Vec<String>,)| {
            Err::<Vec<String>, _>(Error::denied())
        });
    post.arrive(LENAS, WATCHES, "Look");
    post.learn();
    assert_eq!(spam(&mut post), 1);
    befriend(&mut post);
    post.learn();
    assert_eq!(spam(&mut post), 0);
    assert_eq!(post.subjects("/"), [WATCHES]);
}

#[test]
fn a_mail_that_comes_back_is_filtered_and_passed_on_once() {
    let mut post = wary();
    agreed(&mut post, "2@example.org");
    let filter = json!({"conditions": {"from": "lena"}, "enabled": true,
        "actions": {"star": true, "forward": "2@example.org"}});
    post.ask("/filters", filter);
    post.arrive(LENAS, WATCHES, "Look");
    befriend(&mut post);
    post.learn();
    let row = post.row("/", WATCHES);
    assert_eq!(row["starred"], true);
    post.deed("unstar", &[row["id"].as_str().unwrap()], "inbox", "");
    post.learn();
    assert_eq!(post.row("/", WATCHES)["starred"], false);
    post.app.run_jobs().unwrap();
    let passed = post.app.run(|| {
        let sql = "SELECT count(*) FROM letter WHERE person = '2' AND subject = $1";
        statement(sql).bind(WATCHES.to_owned()).one::<(i64,)>()
    });
    assert_eq!(passed.unwrap(), Some((1,)));
}

#[test]
fn a_mail_that_comes_back_into_a_muted_conversation_stays_out_of_the_inbox() {
    let mut post = Post::start();
    post.arrive("mia@example.com", WATCHES, "Seen?");
    let row = post.row("/", WATCHES)["id"].clone();
    post.deed("mute", &[row.as_str().unwrap()], "inbox", "");
    mark(&mut post, &["a@example.net", "b@example.net"]);
    post.arrive(LENAS, &format!("Re: {WATCHES}"), "Look");
    befriend(&mut post);
    post.learn();
    assert!(post.subjects("/").is_empty());
    assert_eq!(post.row("/?in=all", WATCHES)["count"], 2);
}

#[test]
fn what_a_person_puts_into_spam_again_stays_there() {
    let mut post = wary();
    post.arrive(LENAS, WATCHES, "Look");
    let row = post.row("/?in=spam", WATCHES)["id"].clone();
    let row = row.as_str().unwrap();
    post.deed("inbox", &[row], "spam", "");
    post.deed("spam", &[row], "inbox", "");
    befriend(&mut post);
    post.learn();
    assert_eq!(spam(&mut post), 1);
}

#[test]
fn a_press_on_somebody_known_names_whom_to_block() {
    let mut post = Post::start();
    befriend(&mut post);
    post.arrive(LENA, "Boat", "At noon");
    post.arrive("b@example.net", "Oars", "Buy");
    for (subject, known) in [("Boat", json!([LENA])), ("Oars", json!([]))] {
        let row = post.row("/", subject)["id"].clone();
        let undo = post.deed("spam", &[row.as_str().unwrap()], "inbox", "");
        assert_eq!(undo["known"], known);
    }
}
