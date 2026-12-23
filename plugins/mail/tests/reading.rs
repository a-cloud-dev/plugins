mod kit;

use acloud::pages::Answer;
use kit::{Post, letter};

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
