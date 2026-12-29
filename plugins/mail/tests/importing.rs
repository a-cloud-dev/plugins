use acloud::db::statement;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use super::kit::Post;

fn takeout(count: usize) -> String {
    let mut text = String::new();
    for number in 0..count {
        let labels = match number {
            0 => "Inbox,Unread,Work/Boats",
            1 => "Sent",
            2 => "Inbox,Starred,Opened,Work/Boats",
            _ => "Archived",
        };
        text.push_str(&format!(
            "From {number}@xxx Mon Jan 02 15:04:05 +0000 2023\nX-Gmail-Labels: {labels}\n\
             From: Lena Park <lena@example.com>\nTo: 1@example.org\nSubject: Old {number}\n\
             Message-ID: <old-{number}@example.com>\nDate: Mon, 2 Jan 2023 15:04:05 +0000\n\n\
             Words of {number}\n\n"
        ));
    }
    text
}

fn attach(post: &mut Post, name: &str, text: &str) {
    post.app
        .stand_ins()
        .attach(name, "application/mbox", text.as_bytes());
}

fn is_refused(answer: &Answer) -> bool {
    !matches!(answer, Answer::Data(_) | Answer::Done | Answer::Page(_))
}

fn listed(post: &mut Post) -> Value {
    post.page("/settings?tab=accounts")["imports"].clone()
}

fn carry(post: &mut Post, row: &Value) {
    let input = json!({"import": row["id"]}).to_string();
    for _ in 0..20 {
        post.app.run_job("carry", &input).unwrap();
    }
}

fn begin(post: &mut Post, name: &str, text: &str, wanted: &Value) -> Value {
    attach(post, name, text);
    let mut input = json!({"name": name, "size": text.len(), "last": true});
    for (key, value) in wanted.as_object().unwrap() {
        input[key] = value.clone();
    }
    post.ask("/imports", input)
}

fn import(post: &mut Post, name: &str, text: &str, wanted: Value) -> Value {
    begin(post, name, text, &wanted);
    let row = listed(post)[0].clone();
    assert_eq!(row["state"], "running");
    carry(post, &row);
    listed(post)[0].clone()
}

#[test]
fn a_box_from_google_comes_with_places_labels_and_stars() {
    let mut post = Post::start();
    let wanted = json!({"inbox": false, "label": false});
    let done = import(&mut post, "All mail.mbox", &takeout(205), wanted.clone());
    assert_eq!(done["state"], "done");
    assert_eq!((&done["added"], &done["part"]), (&json!(205), &json!(100)));

    let mut inbox = post.subjects("/");
    inbox.sort();
    assert_eq!(inbox, ["Old 0", "Old 2"]);
    assert_eq!(post.subjects("/?in=sent"), ["Old 1"]);
    assert_eq!(post.subjects("/?in=starred"), ["Old 2"]);
    assert_eq!(post.row("/", "Old 0")["unread"], true);
    let settings = post.page("/settings?tab=labels");
    let names: Vec<&Value> = settings["frame"]["labels"]
        .as_array()
        .unwrap()
        .iter()
        .map(|label| &label["name"])
        .collect();
    assert_eq!(names, ["Work/Boats"]);

    let again = import(&mut post, "All mail.mbox", &takeout(205), wanted);
    assert_eq!((&again["added"], &again["known"]), (&json!(0), &json!(205)));
}

#[test]
fn a_single_message_goes_where_one_wants_it() {
    let mut post = Post::start();
    let text =
        "From: tom@example.com\nSubject: Saved\nDate: Tue, 3 Jan 2023 10:00:00 +0000\n\nHi\n";
    let wanted = json!({"inbox": true, "label": true});
    let done = import(&mut post, "saved.eml", text, wanted);
    assert_eq!(done["added"], 1);
    assert_eq!(post.subjects("/"), ["Saved"]);
    let settings = post.page("/settings?tab=labels");
    assert_eq!(settings["frame"]["labels"][0]["name"], "saved.eml");
}

#[test]
fn what_is_no_mail_is_counted_and_nothing_is_left() {
    let mut post = Post::start();
    let wanted = json!({"inbox": false, "label": false});
    let done = import(&mut post, "photo.jpg", "\u{1}\u{2} no mail at all", wanted);
    assert_eq!((&done["added"], &done["broken"]), (&json!(0), &json!(1)));
    let held = post
        .app
        .run(|| statement("SELECT count(*) FROM letter").one::<(i64,)>());
    assert_eq!(held.unwrap(), Some((0,)));
}

#[test]
fn an_import_belongs_to_its_person_and_can_be_stopped() {
    let mut post = Post::start();
    let wanted = json!({"inbox": false, "label": false});
    begin(&mut post, "All mail.mbox", &takeout(3), &wanted);
    let row = listed(&mut post)[0].clone();
    let path = format!("/imports/{}", row["id"]);

    post.ben();
    assert_eq!(listed(&mut post), json!([]));
    assert!(matches!(post.delete(&path), Answer::NotFound));

    post.ada();
    post.delete(&path);
    assert_eq!(listed(&mut post), json!([]));
    carry(&mut post, &row);
    assert!(post.subjects("/?in=all").is_empty());
}

#[test]
fn an_import_nobody_carries_on_says_so_and_goes_on_when_asked() {
    let mut post = Post::start();
    let wanted = json!({"inbox": false, "label": false});
    begin(&mut post, "All mail.mbox", &takeout(3), &wanted);
    post.app
        .run(|| statement("UPDATE import SET moved_at = now() - interval '1 hour'").execute())
        .unwrap();
    post.app.run_job("sweep", "null").unwrap();
    let row = listed(&mut post)[0].clone();
    assert_eq!(row["state"], "stopped");

    post.post(&format!("/imports/{}/again", row["id"]), json!({}));
    carry(&mut post, &row);
    assert_eq!(listed(&mut post)[0]["state"], "done");
}

#[test]
fn a_large_file_comes_in_pieces_and_none_is_taken_twice() {
    let mut post = Post::start();
    let (whole, first) = (takeout(6), takeout(4));
    let wanted = json!({"inbox": false, "label": false, "size": whole.len(), "last": false});
    let begun = begin(&mut post, "All mail.mbox", &first, &wanted);
    let path = format!("/imports/{}/piece", begun["id"]);
    let next = json!({"start": first.len(), "last": true});

    attach(&mut post, "All mail.mbox", &whole[first.len()..]);
    assert!(is_refused(&post.post(&path, next.clone())));
    carry(&mut post, &begun);
    let row = listed(&mut post)[0].clone();
    assert_eq!(
        (&row["state"], &row["added"]),
        (&json!("wanting"), &json!(4))
    );
    assert_eq!(row["before"], first.len());
    assert!(row["part"].as_i64().unwrap() < 100);

    attach(&mut post, "All mail.mbox", &whole[first.len()..]);
    post.post(&path, next.clone());
    carry(&mut post, &begun);
    let row = listed(&mut post)[0].clone();
    assert_eq!((&row["state"], &row["added"]), (&json!("done"), &json!(6)));
    assert!(is_refused(&post.post(&path, next)));
}

#[test]
fn an_old_message_keeps_its_day_though_the_file_was_written_later() {
    let mut post = Post::start();
    let text = "From - Mon Dec 28 01:00:00 2026\nFrom: Lena Park <lena@example.com>\nSubject: Old\n\
                Message-ID: <kept@example.com>\nDate: Mon, 2 Jan 2023 15:04:05 +0000\n\nWords\n\n";
    import(
        &mut post,
        "Old.mbox",
        text,
        json!({"inbox": false, "label": false}),
    );
    let rows = post.page("/?in=all")["list"]["rows"].clone();
    assert!(
        rows[0]["at"].as_str().unwrap().starts_with("2023-01-02"),
        "{rows}"
    );
}
