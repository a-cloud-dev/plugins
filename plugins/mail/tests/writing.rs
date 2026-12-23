mod kit;

use acloud::pages::Answer;
use acloud::serde_json::json;
use kit::{Post, letter, refused, text};

#[test]
fn a_message_is_sent_and_can_be_called_back() {
    let mut post = Post::start();
    let sent = post.ask("/send", letter("a", "lena@example.com", "Boat", "Hello"));
    assert_eq!(sent["undo_seconds"], 10);
    assert!(post.subjects("/?in=drafts").is_empty());

    let back = post.ask("/cancel", json!({"submission": sent["submission"]}));

    let id = back["draft"].as_str().unwrap().to_owned();
    let draft = Post::told(post.get(&format!("/drafts/{id}")));
    assert_eq!(draft["body"], text("Hello"));
    assert_eq!(draft["to"][0]["address"], "lena@example.com");
    assert_eq!(post.subjects("/?in=drafts"), ["Boat"]);
}

#[test]
fn it_is_too_late_once_it_left() {
    let mut post = Post::start();
    let sent = post.ask("/send", letter("a", "lena@example.com", "Boat", "Hello"));
    post.app.stand_ins().mail.send_waiting();

    let late = post.post("/cancel", json!({"submission": sent["submission"]}));

    assert_eq!(refused(late), "This message is already on its way.");
    assert_eq!(post.subjects("/?in=sent"), ["Boat"]);
}

#[test]
fn sending_twice_with_one_key_sends_once() {
    let mut post = Post::start();
    let first = post.ask("/send", letter("a", "lena@example.com", "Boat", "Hello"));
    let second = post.ask("/send", letter("a", "lena@example.com", "Boat", "Hello"));
    assert_eq!(first["submission"], second["submission"]);
}

#[test]
fn a_draft_keeps_its_formatting_and_attachments() {
    let mut post = Post::start();
    post.app
        .stand_ins()
        .attach("plan.pdf", "application/pdf", b"plan");
    let bold = json!({"type": "doc", "content": [{"type": "paragraph", "content": [
        {"type": "text", "text": "Now", "marks": [{"type": "bold"}]}]}]});
    let mut written = letter("a", "lena@example.com", "Boat", "");
    written["body"] = bold.clone();
    let saved = post.ask("/drafts", written.clone());
    assert_eq!(saved["files"][0]["name"], "plan.pdf");

    written["key"] = json!("b");
    written["draft"] = saved["draft"].clone();
    written["kept"] = saved["files"].clone();
    let again = post.ask("/drafts", written);

    assert_ne!(again["draft"], saved["draft"]);
    assert_eq!(again["files"][0]["message"], again["draft"]);
    assert_eq!(post.subjects("/?in=drafts"), ["Boat"]);
    let id = again["draft"].as_str().unwrap();
    assert_eq!(Post::told(post.get(&format!("/drafts/{id}")))["body"], bold);
}

#[test]
fn a_discarded_draft_can_be_brought_back() {
    let mut post = Post::start();
    let saved = post.ask("/drafts", letter("a", "lena@example.com", "Boat", "Hi"));
    let id = saved["draft"].as_str().unwrap().to_owned();

    assert_eq!(post.delete(&format!("/drafts/{id}")), Answer::Done);

    assert!(post.subjects("/?in=drafts").is_empty());
    assert_eq!(post.subjects("/?in=trash"), ["Boat"]);
}

#[test]
fn a_message_needs_a_real_recipient() {
    let mut post = Post::start();
    let mut nobody = letter("a", "x", "Boat", "Hi");
    let wrong = refused(post.post("/send", nobody.clone()));
    nobody["to"] = json!([]);
    let empty = refused(post.post("/send", nobody));
    assert_eq!(wrong, "“x” is not an email address.");
    assert_eq!(empty, "Add at least one recipient.");
}

#[test]
fn a_message_waits_until_its_time() {
    let mut post = Post::start();
    let mut later = letter("a", "lena@example.com", "Boat", "Hi");
    let at = acloud::Timestamp::now().plus(std::time::Duration::from_secs(90_000));
    later["send_at"] = json!(at);

    let sent = post.ask("/send", later);

    assert_eq!(sent["scheduled"], true);
    let page = post.page("/?in=scheduled");
    assert_eq!(page["frame"]["scheduled"], 1);
    assert_eq!(page["list"]["rows"][0]["submission"], sent["submission"]);
    post.ask("/cancel", json!({"submission": sent["submission"]}));
    assert!(post.subjects("/?in=scheduled").is_empty());
    assert_eq!(post.subjects("/?in=drafts"), ["Boat"]);
}

#[test]
fn people_are_suggested_from_earlier_mail() {
    let mut post = Post::start();
    post.arrive("lena@example.com", "Boat", "Hi");
    let found = Post::told(post.get("/suggest?text=len"));
    assert_eq!(found[0]["address"], "lena@example.com");
    assert_eq!(Post::told(post.ben().get("/suggest?text=len")), json!([]));
}

#[test]
fn templates_belong_to_one_person() {
    let mut post = Post::start();
    post.post(
        "/templates",
        json!({"name": "Offer", "subject": "Offer", "body": text("Dear")}),
    );
    let made = Post::told(post.get("/templates"));
    let path = format!("/templates/{}", made[0]["id"]);

    assert_eq!(post.ben().delete(&path), Answer::NotFound);
    assert_eq!(Post::told(post.ben().get("/templates")), json!([]));
    assert_eq!(post.ada().delete(&path), Answer::Done);
}

#[test]
fn one_signature_is_for_new_messages() {
    let mut post = Post::start();
    for name in ["Short", "Long"] {
        let input = json!({"name": name, "body": text(name), "for_new": true});
        assert_eq!(post.post("/signatures", input), Answer::Done);
    }

    let rows = post.page("/")["frame"]["signatures"].clone();

    assert_eq!(
        (&rows[0]["for_new"], &rows[1]["for_new"]),
        (&json!(false), &json!(true))
    );
}

#[test]
fn an_attachment_goes_to_the_files() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Map", "See");
    let mut held = post.app.stand_ins();
    held.add_mail_attachment("1", &id, "map.pdf", "application/pdf", b"map");
    let folder = held.add_folder(None, "Trips");
    held.give_file("1", &folder, true);
    drop(held);

    let kept = post.post(
        "/keep",
        json!({"message": id, "index": 0, "folder": folder}),
    );

    assert_eq!(kept, Answer::Done);
}
