use acloud::pages::Answer;
use acloud::serde_json::json;

use super::inbox::prefs;
use super::kit::{Post, letter};
use super::reading::answered;
use super::search::asked;

#[test]
fn a_forwarded_message_says_what_it_was_about() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Plan", "Shall we?");
    let mut passed = letter("a", "tom@example.net", "Fwd: Plan", "Look.");
    passed["quote"] = json!({"message": id, "forward": true});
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
    answer["quote"] = json!({"message": id, "answers": id});
    post.ask("/send", answer);
    post.deliver_all();

    let page = post.page(&format!("/?open={id}"));

    let messages = page["open"]["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[1]["mine"], true);
    assert_eq!(page["list"]["rows"][0]["count"], 2);
    assert_eq!(page["list"]["rows"][0]["subject"], "Plan");
    assert_eq!(page["list"]["rows"][0]["people"], json!(["Lena", ""]));
    assert_eq!(page["list"]["rows"][0]["face"], "Lena Park");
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
fn people_i_wrote_to_stay_in_the_first_tab() {
    let mut post = Post::start();
    post.page("/");
    let written = letter("k1", "service@example.net", "Question", "Hello");
    post.post("/send", written);
    post.deliver_all();
    post.arrive("service@example.net", "Our answer", "Gladly.");

    assert_eq!(post.subjects("/"), ["Our answer"]);
}

#[test]
fn important_mail_comes_first_then_starred_then_the_rest() {
    let mut post = Post::start();
    post.page("/");
    let written = letter("k1", "lena@example.com", "Question", "Hello");
    post.post("/send", written);
    post.deliver_all();
    let starred = post.arrive("tom@example.net", "Starred", "Text");
    post.arrive("LENA@example.com", "Important", "Text");
    post.arrive("stranger@example.org", "Stranger", "Text");
    let read = post.arrive("lena@example.com", "Read already", "Text");
    post.deed("star", &[&starred], "inbox", "");
    post.deed("read", &[&read], "inbox", "");

    post.put("/prefs", prefs(json!({"layout": "priority"})));

    let rows = post.page("/")["list"]["rows"].clone();
    let shown = rows.as_array().unwrap().iter();
    let shown: Vec<_> = shown
        .map(|row| (&row["section"], &row["subject"]))
        .collect();
    assert_eq!(
        json!(shown),
        json!([
            ["important", "Important"],
            ["starred", "Starred"],
            ["rest", "Read already"],
            ["rest", "Stranger"]
        ])
    );
}

#[test]
fn a_word_of_the_text_and_a_receiver_find_a_sent_mail_together() {
    let mut post = Post::start();
    let long = format!(
        "{} The marigold stands on the quay.",
        "Dear all. ".repeat(60)
    );
    let sent = letter("k1", "lena@example.com", "Flowers", &long);
    post.ask("/send", sent);
    post.deliver_all();
    post.learn();

    assert_eq!(asked(&mut post, "marigold lena"), ["Flowers"]);
    assert_eq!(asked(&mut post, "marigold tom"), Vec::<String>::new());
    assert_eq!(asked(&mut post, "marigold OR tom"), ["Flowers"]);
}
