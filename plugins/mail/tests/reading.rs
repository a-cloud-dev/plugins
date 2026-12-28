use crate::kit::{File, Post, letter};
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
fn a_forwarded_message_says_what_it_was_about() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Plan", "Shall we?");
    let mut passed = letter("a", "tom@example.net", "Fwd: Plan", "Look.");
    passed["quote"] = acloud::serde_json::json!({"message": id, "forward": true});
    post.ask("/send", passed);
    post.deliver_all();

    let sent = post.page("/?in=sent")["list"]["rows"][0].clone();

    let preview = sent["preview"].as_str().unwrap();
    assert!(preview.starts_with("Look."), "{preview}");
    assert!(preview.contains("Subject: Plan"), "{preview}");
}

#[test]
fn an_answer_joins_the_conversation() {
    let mut post = Post::start();
    let id = post.arrive("Lena Park <lena@example.com>", "Plan", "Shall we?");
    let mut answer = letter("a", "lena@example.com", "Re: Plan", "We shall.");
    answer["quote"] = acloud::serde_json::json!({"message": id, "answers": id});
    post.ask("/send", answer);
    post.deliver_all();

    let page = post.page(&format!("/?open={id}"));

    let messages = page["open"]["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[1]["mine"], true);
    assert_eq!(page["list"]["rows"][0]["count"], 2);
    assert_eq!(page["list"]["rows"][0]["subject"], "Plan");
    assert_eq!(
        page["list"]["rows"][0]["people"],
        acloud::serde_json::json!(["Lena", ""])
    );
    assert_eq!(page["list"]["rows"][0]["face"], "Lena Park");
}

#[test]
fn a_discarded_answer_leaves_no_trace_in_the_conversation() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Plan", "Shall we?");
    let mut answer = letter("a", "lena@example.com", "Re: Plan", "We sh");
    answer["quote"] = json!({"message": id, "answers": id});
    let begun = post.ask("/drafts", answer);
    let draft = begun["draft"].as_str().unwrap();
    assert_eq!(post.delete(&format!("/drafts/{draft}")), Answer::Done);

    let open = post.page(&format!("/?open={id}"))["open"].clone();

    assert_eq!(open["messages"].as_array().unwrap().len(), 1);
    assert_eq!(open["hidden"], 0);
}

#[test]
fn a_draft_thrown_away_changes_no_number_and_no_other_mail() {
    for way in ["in its window", "called back", "from the list"] {
        let mut post = Post::start();
        let id = post.arrive("lena@example.com", "Plan", "Shall we?");
        let path = format!("/?open={id}");
        let before = post.page(&path);
        let mut answer = letter("a", "lena@example.com", "Re: Plan", "We sh");
        answer["quote"] = json!({"message": id, "answers": id});
        let mut begun = post.ask("/drafts", answer.clone());
        if way == "called back" {
            answer["draft"] = begun["draft"].clone();
            let sent = post.ask("/send", answer);
            begun = post.ask("/cancel", json!({"submission": sent["submission"]}));
        }
        if way == "from the list" {
            let talk = post.page("/?in=drafts")["list"]["rows"][0]["id"].clone();
            post.deed("trash", &[talk.as_str().unwrap()], "drafts", "");
        } else {
            let draft = begun["draft"].as_str().unwrap();
            assert_eq!(post.delete(&format!("/drafts/{draft}")), Answer::Done);
        }

        let after = post.page(&path);

        assert!(post.subjects("/?in=drafts").is_empty(), "{way}");
        assert_eq!(after["list"], before["list"], "{way}");
        assert_eq!(after["open"]["hidden"], 0, "{way}");
        for (now, then) in std::iter::zip(
            after["frame"]["folders"].as_array().unwrap(),
            before["frame"]["folders"].as_array().unwrap(),
        ) {
            assert_eq!(now["unread"], then["unread"], "{way}: {now}");
        }
    }
}

fn answered(id: &str, words: &str) -> acloud::serde_json::Value {
    let mut answer = letter(words, "lena@example.com", "Re: Plan", words);
    answer["quote"] = json!({"message": id, "answers": id});
    answer
}

#[test]
fn a_draft_discarded_in_the_list_comes_back_whole() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Plan", "Shall we?");
    post.app
        .stand_ins()
        .attach("plan.pdf", "application/pdf", b"plan");
    let mut answer = answered(&id, "We sh");
    answer["body"] = json!({"type": "doc", "content": [{"type": "paragraph", "content": [
        {"type": "text", "text": "We sh", "marks": [{"type": "bold"}]}]}]});
    let begun = post.ask("/drafts", answer);
    let path = format!("/drafts/{}", begun["draft"].as_str().unwrap());
    let before = Post::told(post.get(&path));
    assert_eq!(before["files"][0]["name"], "plan.pdf");
    let row = post.row("/?in=drafts", "Plan");

    let undo = post.deed("trash", &[row["id"].as_str().unwrap()], "drafts", "");
    assert!(post.subjects("/?in=drafts").is_empty());
    post.post("/undo", undo);

    assert_eq!(post.row("/?in=drafts", "Plan"), row);
    assert_eq!(Post::told(post.get(&path)), before);
}

#[test]
fn a_scheduled_answer_stays_when_the_draft_beside_it_is_discarded() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Plan", "Shall we?");
    let mut later = answered(&id, "Tomorrow");
    let at = acloud::Timestamp::now().plus(std::time::Duration::from_secs(90_000));
    later["send_at"] = json!(at);
    post.ask("/send", later);
    let scheduled = post.page("/?in=scheduled")["list"].clone();
    let begun = answered(&id, "We sh");
    post.ask("/drafts", begun);
    let talk = post.page("/?in=drafts")["list"]["rows"][0]["id"].clone();

    post.deed("trash", &[talk.as_str().unwrap()], "drafts", "");

    assert!(post.subjects("/?in=drafts").is_empty());
    assert_eq!(post.page("/?in=scheduled")["list"], scheduled);
    let messages = post.page(&format!("/?open={id}"))["open"]["messages"].clone();
    assert_eq!(messages.as_array().unwrap().len(), 2);
}

#[test]
fn attachments_are_handed_over_when_asked_for() {
    let mut post = Post::start();
    let map = [("map.png", "image/png", &b"picture"[..])];
    let id = post.arrive_with("lena@example.com", "Map", "See the picture.", &map);

    let Answer::Page(screen) = post.get(&format!("/?open={id}&files=1")) else {
        panic!("a page");
    };

    let tiles = &post.page("/")["list"]["rows"][0]["tiles"];
    let named = json!([{"message": id, "index": 0, "name": "map.png"}]);
    assert_eq!(tiles, &named);

    let keys: Vec<&str> = screen.files.iter().map(|file| file.key.as_str()).collect();
    assert_eq!(keys, [format!("{id}-0"), format!("{id}-0-picture")]);
    let Answer::Page(plain) = post.get(&format!("/?open={id}")) else {
        panic!("a page");
    };
    assert!(plain.files.is_empty());
}

#[test]
fn a_row_names_three_files_and_counts_the_rest() {
    let mut post = Post::start();
    let names: Vec<String> = (0..7).map(|at| format!("{at}.txt")).collect();
    let files: Vec<File<'_>> = names
        .iter()
        .map(|name| (name.as_str(), "text/plain", &b"rope"[..]))
        .collect();
    post.arrive_with("lena@example.com", "Lists", "All of them.", &files);

    let row = post.page("/")["list"]["rows"][0].clone();

    assert_eq!(row["tiles"].as_array().unwrap().len(), 3);
    assert_eq!(row["tiles"][0]["name"], "0.txt");
    assert_eq!(row["further"], 4);
}

#[test]
fn many_large_files_come_in_portions_and_the_asked_one_first() {
    let mut post = Post::start();
    let large = vec![b'x'; 14_000_000];
    let files = ["a", "b", "c"].map(|name| (name, "application/zip", large.as_slice()));
    let id = post.arrive_with("lena@example.com", "Plans", "Three plans.", &files);
    let mut ready = |file: &str| {
        let page = post.page(&format!("/?open={id}&files={file}"));
        let files = page["open"]["messages"][0]["body"]["files"].clone();
        [0, 1, 2].map(|at| files[at]["ready"] == true)
    };
    assert_eq!(ready("1"), [true, false, false]);
    assert_eq!(ready(&format!("{id}-2")), [true, false, true]);
    assert_eq!(ready("1"), [true, true, true]);
}

fn held(post: &mut Post) -> i64 {
    let count = || statement("SELECT count(*) FROM shown").one::<(i64,)>();
    post.app.run(count).unwrap().unwrap().0
}

#[test]
fn an_attachment_is_held_once_and_let_go_after_two_hours() {
    let mut post = Post::start();
    let map = [("map.png", "image/png", &b"picture"[..])];
    let id = post.arrive_with("lena@example.com", "Map", "See the picture.", &map);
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
    let long = format!("a{}", "ä".repeat(10_001));
    let files = [
        ("list.txt", "text/plain", "Rope, Käse".as_bytes()),
        ("old.csv", "application/octet-stream", b"K\xe4se;2"),
        ("long.txt", "text/plain", long.as_bytes()),
        ("map.zip", "application/zip", b"PK"),
    ];
    let id = post.arrive_with("lena@example.com", "Lists", "See the lists.", &files);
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
