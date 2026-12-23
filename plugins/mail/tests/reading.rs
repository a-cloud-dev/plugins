use crate::kit::{Post, letter};
use acloud::db::statement;
use acloud::pages::Answer;
use acloud::serde_json::json;

#[test]
fn the_inbox_lists_the_newest_first_with_counts() {
    let mut post = Post::start();
    post.arrive("lena@example.com", "Boat keys", "They are in the shed.");
    post.arrive("tom@example.com", "Lunch", "At noon?");

    let page = post.page("/");

    assert_eq!(page["place"], "inbox");
    assert_eq!(page["list"]["rows"][0]["subject"], "Lunch");
    assert_eq!(page["list"]["rows"][1]["people"][0], "lena");
    assert_eq!(page["list"]["rows"][0]["unread"], true);
    let inbox = &page["frame"]["folders"][0];
    assert_eq!(
        (&inbox["kind"], &inbox["unread"]),
        (&"inbox".into(), &2.into())
    );
}

#[test]
fn a_conversation_shows_its_text_and_trims_what_was_quoted() {
    let mut post = Post::start();
    let words = "Yes, https://example.com/plan works.\n\nOn Monday, Ada wrote:\n> Does it?";
    let id = post.arrive("lena@example.com", "Plan", words);

    let open = post.page(&format!("/?open={id}"))["open"].clone();

    let body = &open["messages"][0]["body"];
    let link = &body["text"]["content"][0]["content"][1];
    assert_eq!(
        link["marks"][0]["attrs"]["href"],
        "https://example.com/plan"
    );
    assert!(body["trimmed"].to_string().contains("Does it?"));
    assert!(!body["text"].to_string().contains("Does it?"));
}

#[test]
fn an_answer_joins_the_conversation() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Plan", "Shall we?");
    let mut answer = letter("a", "lena@example.com", "Re: Plan", "We shall.");
    answer["quote"] = acloud::serde_json::json!({"message": id, "answers": id, "when": "Monday"});
    post.ask("/send", answer);
    post.app.stand_ins().mail.send_waiting();

    let page = post.page(&format!("/?open={id}"));

    let messages = page["open"]["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[1]["mine"], true);
    assert_eq!(page["list"]["rows"][0]["count"], 2);
    assert_eq!(
        page["list"]["rows"][0]["people"],
        acloud::serde_json::json!(["lena", ""])
    );
}

#[test]
fn attachments_are_handed_over_when_asked_for() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Map", "See the picture.");
    let mut held = post.app.stand_ins();
    held.add_mail_attachment("1", &id, "map.png", "image/png", b"picture");
    drop(held);

    let Answer::Page(screen) = post.get(&format!("/?open={id}&files=1")) else {
        panic!("a page");
    };

    let keys: Vec<&str> = screen.files.iter().map(|file| file.key.as_str()).collect();
    assert_eq!(keys, [format!("{id}-0"), format!("{id}-0-picture")]);
    let Answer::Page(plain) = post.get(&format!("/?open={id}")) else {
        panic!("a page");
    };
    assert!(plain.files.is_empty());
}

fn held(post: &mut Post) -> i64 {
    let count = || statement("SELECT count(*) FROM shown").one::<(i64,)>();
    post.app.run(count).unwrap().unwrap().0
}

#[test]
fn an_attachment_is_held_once_and_let_go_after_two_hours() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Map", "See the picture.");
    let mut stand_ins = post.app.stand_ins();
    stand_ins.add_mail_attachment("1", &id, "map.png", "image/png", b"picture");
    drop(stand_ins);
    let path = format!("/?open={id}&files=1");
    post.get(&path);
    post.get(&path);
    assert_eq!(held(&mut post), 1);

    post.app.run_job("sweep", "null").unwrap();
    assert_eq!(held(&mut post), 1);
    let old = "UPDATE shown SET seen_at = seen_at - interval '3 hours'";
    post.app.run(|| statement(old).execute()).unwrap();
    post.app.run_job("sweep", "null").unwrap();
    assert_eq!(held(&mut post), 0);

    let page = post.ben().page(&path);
    assert_eq!(page["gone"], true);
    assert_eq!(held(&mut post), 0);
}

#[test]
fn a_text_attachment_can_be_looked_into() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Lists", "See the lists.");
    let long = "ä".repeat(10_001);
    let mut held = post.app.stand_ins();
    held.add_mail_attachment("1", &id, "list.txt", "text/plain", "Rope, Käse".as_bytes());
    held.add_mail_attachment(
        "1",
        &id,
        "old.csv",
        "application/octet-stream",
        b"K\xe4se;2",
    );
    held.add_mail_attachment(
        "1",
        &id,
        "long.txt",
        "text/plain",
        format!("a{long}").as_bytes(),
    );
    held.add_mail_attachment("1", &id, "map.pdf", "application/pdf", b"%PDF");
    drop(held);
    let part = |index: u32| json!({"message": id, "index": index});

    let short = post.ask("/peek", part(0));
    assert_eq!(short, json!({"text": "Rope, Käse", "cut": false}));
    assert_eq!(post.ask("/peek", part(1))["text"], "Käse;2");
    let cut = post.ask("/peek", part(2));
    assert_eq!(cut["cut"], true);
    assert!(cut["text"].as_str().unwrap().ends_with('ä'));
    assert_eq!(post.post("/peek", part(3)), Answer::NotFound);
    assert_eq!(post.ben().post("/peek", part(0)), Answer::NotFound);
}

#[test]
fn nobody_reads_the_mail_of_somebody_else() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Private", "For Ada only.");
    post.page("/");

    let page = post.ben().page(&format!("/?open={id}"));

    assert_eq!(page["list"]["rows"].as_array().unwrap().len(), 0);
    assert_eq!(page["gone"], true);
    assert_eq!(post.get(&format!("/original/{id}")), Answer::NotFound);
    assert_eq!(post.get(&format!("/drafts/{id}")), Answer::NotFound);
}

#[test]
fn a_long_list_continues_where_it_ended() {
    let mut post = Post::start();
    for number in 0..60 {
        post.arrive("lena@example.com", &format!("Note {number}"), "Text");
    }

    let first = post.page("/");
    let next = first["list"]["next"].as_str().expect("there is more");
    let more = Post::told(post.get(&format!("/more?in=inbox&after={next}")));

    assert_eq!(first["list"]["rows"].as_array().unwrap().len(), 50);
    assert_eq!(more["rows"].as_array().unwrap().len(), 10);
    assert_eq!(more["next"], acloud::serde_json::Value::Null);
}

#[test]
fn the_original_shows_what_arrived() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Raw", "As it came.");

    let page = post.page(&format!("/original/{id}"));

    assert_eq!(page["subject"], "Raw");
    assert!(page["text"].as_str().unwrap().contains("As it came."));
}

#[test]
fn the_badge_counts_unread_mail() {
    let mut post = Post::start();
    post.arrive("lena@example.com", "One", "Text");
    assert_eq!(post.app.badge().unwrap(), 1);
}
