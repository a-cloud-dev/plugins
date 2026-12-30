use acloud::db::statement;
use acloud::serde_json::json;

use super::kit::Post;
use super::provider::Provider;

const UPDATES: &str = "/?in=category:updates";
const STEPS: usize = 2000;

fn from(address: &str, subject: &str) -> String {
    format!(
        "From: <{address}>\r\nTo: <ben@web.de>\r\nSubject: {subject}\r\n\
         Message-ID: <{subject}@example.com>\r\n\r\nAbout {subject}.\r\n"
    )
}

fn written_to(address: &str) -> String {
    format!(
        "From: <ben@web.de>\r\nTo: <{address}>\r\nSubject: Question\r\n\
         Message-ID: <question@web.de>\r\n\r\nIs it open?\r\n"
    )
}

fn sorted(post: &mut Post, path: &str) -> Vec<String> {
    let mut found = post.subjects(path);
    found.sort();
    found
}

fn count(post: &mut Post, owner: &str) -> i64 {
    let owner = owner.to_owned();
    let text = "SELECT count(*) FROM letter WHERE person = $1";
    let found = post.app.run(|| statement(text).bind(owner).one::<(i64,)>());
    found.unwrap().map_or(0, |(count,)| count)
}

#[test]
fn mail_is_sorted_once_it_is_known_whom_the_person_wrote_to() {
    let (mut post, mut provider) = Provider::start(|program| {
        program.append("INBOX", "()", &from("service@library.example", "Book"));
        program.append("INBOX", "()", &from("service@shop.example", "Shoes"));
        program.append("INBOX", "()", &from("service@bank.example", "Card"));
        program.append("Sent", "(\\Seen)", &written_to("service@library.example"));
    });
    let mut both = provider.meet(&mut post);
    let mut steps = 0;
    while count(&mut post, &provider.owner()) < 3 {
        provider.carry(&mut both, 1);
        steps += 1;
        assert!(steps < STEPS, "no mail arrived");
    }
    post.learn();
    assert_eq!(sorted(&mut post, "/"), ["Book", "Card", "Shoes"]);
    assert!(post.subjects(UPDATES).is_empty());
    let card = post.row("/", "Card")["id"].as_str().unwrap().to_owned();
    post.deed("category", &[&card], "inbox", "primary");

    provider.carry(&mut both, 100_000);

    assert_eq!(sorted(&mut post, "/"), ["Book", "Card"]);
    assert_eq!(post.subjects(UPDATES), ["Shoes"]);
    assert_eq!(post.ask("/index", json!({}))["complete"], true);
    assert_eq!(post.subjects(UPDATES), ["Shoes"]);
}

#[test]
fn a_mailbox_without_sent_mail_is_sorted_at_once() {
    let (mut post, mut provider) = Provider::start(|program| {
        program.append("INBOX", "()", &from("service@shop.example", "Shoes"));
    });
    provider.pass(&mut post);
    post.learn();
    assert!(post.subjects("/").is_empty());
    assert_eq!(post.subjects(UPDATES), ["Shoes"]);
}
