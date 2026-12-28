use crate::kit::{Post, letter, refused, text};
use acloud::pages::Answer;
use acloud::serde_json::json;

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
    post.deliver_all();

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
fn a_draft_open_in_two_windows_becomes_two_drafts_with_their_files() {
    let mut post = Post::start();
    post.app
        .stand_ins()
        .attach("plan.pdf", "application/pdf", b"plan");
    let first = post.ask("/drafts", letter("a", "lena@example.com", "Boat", "Hi"));
    assert_eq!(first["split"], false);
    let next = |key: &str, words: &str| {
        let mut written = letter(key, "lena@example.com", "Boat", words);
        for (name, from) in [("draft", "draft"), ("line", "line"), ("kept", "files")] {
            written[name] = first[from].clone();
        }
        written
    };
    let theirs = post.ask("/drafts", next("b", "Theirs"));
    let mine = post.ask("/drafts", next("c", "Mine"));

    assert_eq!(
        (&theirs["split"], &mine["split"]),
        (&json!(false), &json!(true))
    );
    assert_ne!(mine["draft"], theirs["draft"]);
    assert_eq!(mine["files"][0]["name"], "plan.pdf");
    assert_eq!(post.subjects("/?in=drafts"), ["Boat", "Boat"]);
    let gone = first["draft"].as_str().unwrap();
    assert_eq!(post.delete(&format!("/drafts/{gone}")), Answer::Done);
    assert_eq!(post.subjects("/?in=drafts"), ["Boat", "Boat"]);
}

#[test]
fn a_draft_is_found_again_under_a_name_it_no_longer_has() {
    let mut post = Post::start();
    let first = post.ask("/drafts", letter("a", "lena@example.com", "Boat", "One"));
    let (old, line) = (first["draft"].clone(), first["line"].clone());
    let mut written = letter("b", "lena@example.com", "Boat", "One, two");
    written["draft"] = old.clone();
    written["line"] = line.clone();
    let next = post.ask("/drafts", written);
    assert_ne!(next["draft"], old);

    let bare = format!("/drafts/{}", old.as_str().unwrap());
    let named = format!("{bare}?line={}", line.as_str().unwrap());
    let found = Post::told(post.get(&named));
    assert_eq!(found["draft"], next["draft"]);
    assert_eq!(found["line"], line);
    assert_eq!(post.get(&bare), Answer::NotFound);
    assert_eq!(post.ben().get(&named), Answer::NotFound);
}

#[test]
fn a_file_that_is_gone_is_named_and_never_silently_left_out() {
    let mut post = Post::start();
    let mut written = letter("a", "lena@example.com", "Boat", "Hi");
    written["draft"] = json!("999");
    written["line"] = json!("l");
    written["kept"] = json!([{"message": "999", "index": 0, "name": "plan.pdf", "size": 4}]);

    let refusal = refused(post.post("/send", written.clone()));
    let saved = post.ask("/drafts", written);

    assert_eq!(refusal, "“plan.pdf” is no longer there. Attach it again.");
    assert_eq!(saved["lost"], json!(["plan.pdf"]));
    assert_eq!(saved["files"], json!([]));
}

#[test]
fn a_discarded_draft_can_be_brought_back() {
    let mut post = Post::start();
    let saved = post.ask("/drafts", letter("a", "lena@example.com", "Boat", "Hi"));
    let id = saved["draft"].as_str().unwrap().to_owned();

    assert_eq!(post.delete(&format!("/drafts/{id}")), Answer::Done);

    assert!(post.subjects("/?in=drafts").is_empty());
    assert_eq!(post.subjects("/?in=trash"), ["Boat"]);

    let mut again = letter("b", "lena@example.com", "Boat", "Hi");
    again["draft"] = json!(id);
    again["line"] = saved["line"].clone();
    let back = post.ask("/drafts", again);

    assert_eq!(back["split"], false);
    assert_eq!(post.subjects("/?in=drafts"), ["Boat"]);
    assert!(post.subjects("/?in=trash").is_empty());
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
fn colleagues_are_suggested_before_they_ever_wrote() {
    let mut post = Post::start();
    post.app.stand_ins().add_person("3", "Benita Vo\u{df}");
    post.app
        .stand_ins()
        .add_group("7", "Bench builders", &["1"]);
    let found = Post::told(post.get("/suggest?text=ben"));
    let people = json!([
        {"name": "Ben Cole", "address": "2@example.org"},
        {"name": "Benita Vo\u{df}", "address": "benita.voss@example.org"},
    ]);
    assert_eq!(found, people);
    assert_eq!(Post::told(post.get("/suggest?text=ben")), people);
    assert_eq!(Post::told(post.get("/suggest?text=ada")), json!([]));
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
    let map = [("map.pdf", "application/pdf", &b"map"[..])];
    let id = post.arrive_with("lena@example.com", "Map", "See", &map);
    let mut held = post.app.stand_ins();
    let folder = held.add_folder(None, "Trips");
    held.give_file("1", &folder, true);
    drop(held);

    let kept = post.post(
        "/keep",
        json!({"message": id, "index": 0, "folder": folder}),
    );

    assert_eq!(kept, Answer::Done);
}

#[test]
fn a_file_that_fits_into_the_draft_can_also_be_sent() {
    let mut post = Post::start();
    let attach = |post: &mut Post, name: &str, size: usize| {
        let kind = "application/octet-stream";
        post.app.stand_ins().attach(name, kind, &vec![7; size]);
    };
    attach(&mut post, "film.mp4", 25_000_000);
    let mut written = letter("k1", "lena@example.com", "Boat", "The film");
    let saved = post.ask("/drafts", written.clone());
    for (name, from) in [("draft", "draft"), ("line", "line"), ("kept", "files")] {
        written[name] = saved[from].clone();
    }
    let sent = post.post("/send", written);
    assert!(matches!(sent, Answer::Data(_)));

    attach(&mut post, "more.mp4", 26_000_000);
    let more = letter("k2", "lena@example.com", "Boat", "The film");
    let said = refused(post.post("/drafts", more));
    assert!(said.contains("25 MB"), "{said}");
}
