use crate::kit::Post;
use acloud::db::statement;
use acloud::serde_json::{Value, json};

const LEAVE: &str = "New tents.\n\nUnsubscribe: https://example.net/leave?id=7";

fn prefs(changes: Value) -> Value {
    let mut all = json!({
        "undo_seconds": 10, "pane": "none", "after": "list", "reply_all": false,
        "previews": true, "layout": "tabs", "density": "normal", "notices": "main",
        "categories": ["promotions", "social", "updates"],
    });
    for (name, value) in changes.as_object().unwrap() {
        all[name] = value.clone();
    }
    all
}

#[test]
fn new_mail_is_sorted_into_tabs() {
    let mut post = Post::start();
    post.arrive("lena@example.com", "Boat", "Text");
    post.page("/");
    post.arrive("newsletter@example.net", "20% off tents", LEAVE);
    post.arrive("noreply@example.com", "Your invoice", "Attached.");
    post.arrive("mia@example.com", "Dinner", "At eight?");

    assert_eq!(post.subjects("/"), ["Dinner", "Boat"]);
    assert_eq!(post.subjects("/?in=category:promotions"), ["20% off tents"]);
    assert_eq!(post.subjects("/?in=category:updates"), ["Your invoice"]);
    let page = post.page("/");
    assert_eq!(page["tabs"][0], json!({"name": "promotions", "unread": 1}));
    assert_eq!(page["tabs"][1], json!({"name": "social", "unread": 0}));
}

#[test]
fn older_mail_is_sorted_while_it_is_learned() {
    let mut post = Post::start();
    post.put("/prefs", prefs(json!({"layout": "unread"})));
    post.page("/");
    post.arrive("newsletter@example.net", "20% off tents", LEAVE);
    assert_eq!(post.subjects("/"), ["20% off tents"]);

    post.learn();
    post.put("/prefs", prefs(json!({})));

    assert!(post.subjects("/").is_empty());
    assert_eq!(post.subjects("/?in=category:promotions"), ["20% off tents"]);
}

#[test]
fn the_first_visit_finds_sorted_mail() {
    let mut post = Post::start();
    post.arrive("newsletter@example.net", "20% off tents", LEAVE);
    post.arrive("lena@example.com", "Boat", "Text");

    assert_eq!(post.subjects("/"), ["Boat"]);
}

#[test]
fn moving_a_message_teaches_its_sender_and_is_undone() {
    let mut post = Post::start();
    post.page("/");
    let id = post.arrive("newsletter@example.net", "Tents", LEAVE);
    post.page("/");

    let undo = post.deed("category", &[&id], "category:promotions", "primary");
    post.arrive("newsletter@example.net", "More tents", LEAVE);
    assert_eq!(post.subjects("/"), ["More tents", "Tents"]);

    post.post("/undo", undo);
    post.arrive("newsletter@example.net", "Even more tents", LEAVE);
    assert_eq!(post.subjects("/"), ["More tents"]);
    assert_eq!(post.subjects("/?in=category:promotions").len(), 2);
}

#[test]
fn people_i_wrote_to_stay_in_the_first_tab() {
    let mut post = Post::start();
    post.page("/");
    let letter = crate::kit::letter("k1", "service@example.net", "Question", "Hello");
    post.post("/send", letter);
    post.deliver_all();
    post.arrive("service@example.net", "Our answer", "Gladly.");

    assert_eq!(post.subjects("/"), ["Our answer"]);
}

#[test]
fn a_tab_that_is_switched_off_shows_its_mail_in_the_first() {
    let mut post = Post::start();
    post.page("/");
    post.arrive("newsletter@example.net", "Tents", LEAVE);
    assert!(post.subjects("/").is_empty());

    post.put("/prefs", prefs(json!({"categories": ["social"]})));

    assert_eq!(post.subjects("/"), ["Tents"]);
}

#[test]
fn everything_in_the_first_tab_leaves_the_others_alone() {
    let mut post = Post::start();
    post.page("/");
    post.arrive("newsletter@example.net", "Tents", LEAVE);
    post.arrive("lena@example.com", "Boat", "Text");
    post.page("/");

    let input = json!({"act": "archive", "place": "inbox", "after": null});
    assert_eq!(post.ask("/everything", input)["changed"], 1);

    assert!(post.subjects("/").is_empty());
    assert_eq!(post.subjects("/?in=category:promotions"), ["Tents"]);
}

#[test]
fn unread_or_starred_mail_comes_first() {
    let mut post = Post::start();
    let first = post.arrive("lena@example.com", "Oldest", "Text");
    let second = post.arrive("lena@example.net", "Middle", "Text");
    let third = post.arrive("lena@example.org", "Newest", "Text");
    post.deed("read", &[&second, &third], "inbox", "");
    post.deed("star", &[&second], "inbox", "");

    post.put("/prefs", prefs(json!({"layout": "unread"})));
    assert_eq!(post.subjects("/"), ["Oldest", "Newest", "Middle"]);
    assert_eq!(post.row("/", "Oldest")["section"], "unread");
    assert_eq!(post.row("/", "Newest")["section"], "rest");

    post.put("/prefs", prefs(json!({"layout": "starred"})));
    assert_eq!(post.subjects("/"), ["Middle", "Newest", "Oldest"]);
    assert_eq!(post.row("/", "Oldest")["id"], json!(first));
}

#[test]
fn senders_with_a_way_out_are_listed_for_their_reader_only() {
    let mut post = Post::start();
    post.arrive("newsletter@example.net", "Tents", LEAVE);
    post.arrive("lena@example.com", "Boat", "Text");
    post.learn();

    let rows = post.page("/settings?tab=subscriptions")["subscriptions"].clone();
    assert_eq!(rows.as_array().unwrap().len(), 1);
    assert_eq!(rows[0]["address"], "newsletter@example.net");
    assert_eq!(rows[0]["link"], "https://example.net/leave?id=7");

    let others = post.ben().page("/settings?tab=subscriptions");
    assert_eq!(others["subscriptions"], json!([]));
}

#[test]
fn messages_of_a_sender_are_counted_once_and_for_30_days() {
    let mut post = Post::start();
    let first = post.arrive("newsletter@example.net", "Tents", LEAVE);
    post.arrive("newsletter@example.net", "Stoves", LEAVE);
    post.learn();
    let count = |post: &mut Post| {
        post.page("/settings?tab=subscriptions")["subscriptions"][0]["count"].clone()
    };
    assert_eq!(count(&mut post), 2);

    post.deed("star", &[&first], "inbox", "");
    post.learn();
    assert_eq!(count(&mut post), 2);

    let old = "UPDATE subscription SET recent = 'gone@1 ' || recent";
    post.app.run(|| statement(old).execute()).unwrap();
    assert_eq!(count(&mut post), 2);
}

fn a_month_passes(post: &mut Post) {
    post.app
        .run(|| statement("UPDATE slot SET since = since - interval '31 days'").execute())
        .unwrap();
}

#[test]
fn the_trash_empties_itself_after_30_days() {
    let mut post = Post::start();
    let old = post.arrive("lena@example.com", "Old", "Text");
    let back = post.arrive("mia@example.com", "Back again", "Text");
    post.arrive("tom@example.com", "Kept", "Text");
    post.deed("trash", &[&old, &back], "inbox", "");
    post.learn();
    assert_eq!(post.subjects("/?in=trash").len(), 2);

    a_month_passes(&mut post);
    post.deed("inbox", &[&back], "trash", "");
    post.deed("trash", &[&back], "inbox", "");
    post.app.run_job("sweep", "null").unwrap();

    assert_eq!(post.subjects("/?in=trash"), ["Back again"]);
    assert_eq!(post.subjects("/"), ["Kept"]);
    let left = post
        .app
        .run(|| statement("SELECT count(*) FROM letter WHERE person = '1'").one::<(i64,)>());
    assert_eq!(left.unwrap(), Some((2,)));
}

#[test]
fn spam_teaches_by_sender_and_not_spam_takes_it_back() {
    let mut post = Post::start();
    let bad = post.arrive("prize@example.net", "You won", "Claim it");
    let undo = post.deed("spam", &[&bad], "inbox", "");
    post.arrive("prize@example.net", "Last reminder", "Claim it");
    post.arrive("lena@example.com", "Boat", "Text");
    post.learn();
    assert_eq!(post.subjects("/"), ["Boat"]);
    assert_eq!(post.subjects("/?in=spam").len(), 2);

    post.post("/undo", undo);
    post.arrive("prize@example.net", "Undone", "Text");
    post.learn();
    assert!(post.subjects("/").contains(&"Undone".to_owned()));

    let again = post.row("/", "Undone")["id"].as_str().unwrap().to_owned();
    post.deed("spam", &[&again], "inbox", "");
    post.deed("inbox", &[&again], "spam", "");
    post.arrive("prize@example.net", "Wanted now", "Text");
    post.learn();
    assert!(post.subjects("/").contains(&"Wanted now".to_owned()));
}

#[test]
fn spam_teaches_by_words_but_never_hides_known_people() {
    let mut post = Post::start();
    for sender in ["a", "b", "c"] {
        let address = format!("{sender}@example.net");
        let id = post.arrive(&address, "Cheap watches discount today", "Buy");
        post.deed("spam", &[&id], "inbox", "");
    }
    let letter = crate::kit::letter("k1", "lena@example.com", "Question", "Hello");
    post.post("/send", letter);
    post.deliver_all();

    post.arrive("d@example.org", "Discount: cheap watches!", "Buy");
    post.arrive("lena@example.com", "Cheap watches: discount", "Look");
    post.arrive(
        "e@example.org",
        "Repairing cheap watches with my father",
        "Hi",
    );
    post.learn();

    let shown = post.subjects("/");
    assert_eq!(shown.len(), 2, "{shown:?}");
    assert!(!shown.contains(&"Discount: cheap watches!".to_owned()));
    let mine = post.ben().subjects("/");
    assert!(mine.is_empty());
}

#[test]
fn important_mail_comes_first_then_starred_then_the_rest() {
    let mut post = Post::start();
    post.page("/");
    let letter = crate::kit::letter("k1", "lena@example.com", "Question", "Hello");
    post.post("/send", letter);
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
fn whoever_was_marked_important_stays_so_until_it_is_undone() {
    let mut post = Post::start();
    let stranger = post.arrive("Stranger@example.org", "First", "Text");
    post.put("/prefs", prefs(json!({"layout": "priority"})));
    let sections = |post: &mut Post| -> Vec<String> {
        let rows = post.page("/")["list"]["rows"].clone();
        let rows = rows.as_array().unwrap().iter();
        rows.map(|row| row["section"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(sections(&mut post), ["rest"]);

    let undo = post.deed("important", &[&stranger], "inbox", "");
    post.arrive("stranger@example.org", "Second", "Text");
    assert_eq!(sections(&mut post), ["important", "important"]);

    post.deed("unimportant", &[&stranger], "inbox", "");
    assert_eq!(sections(&mut post), ["rest", "rest"]);

    post.post("/undo", undo);
    assert_eq!(sections(&mut post), ["rest", "rest"]);
    let undo = post.deed("important", &[&stranger], "inbox", "");
    post.post("/undo", undo);
    assert_eq!(sections(&mut post), ["rest", "rest"]);
}

#[test]
fn whose_mail_is_always_read_becomes_important_unless_marked_otherwise() {
    let mut post = Post::start();
    post.page("/");
    post.put("/prefs", prefs(json!({"layout": "priority"})));
    for number in 0..3 {
        let id = post.arrive("nora@example.net", &format!("Old {number}"), "Text");
        post.deed("read", &[&id], "inbox", "");
        post.arrive("tom@example.net", &format!("Left {number}"), "Text");
    }
    let newest = post.arrive("nora@example.net", "Newest", "Text");
    post.arrive("tom@example.net", "Another", "Text");

    assert_eq!(post.row("/", "Newest")["section"], "important");
    assert_eq!(post.row("/", "Another")["section"], "rest");

    post.deed("unimportant", &[&newest], "inbox", "");
    assert_eq!(post.row("/", "Newest")["section"], "rest");
}

#[test]
fn unread_mail_beyond_the_first_section_is_not_lost() {
    let mut post = Post::start();
    for number in 0..70 {
        post.arrive("lena@example.com", &format!("Note {number}"), "Text");
    }
    post.put("/prefs", prefs(json!({"layout": "unread"})));

    let list = post.page("/")["list"].clone();
    let mut subjects: Vec<String> = Vec::new();
    let mut next = Some(list);
    while let Some(list) = next {
        for row in list["rows"].as_array().unwrap() {
            subjects.push(row["subject"].as_str().unwrap().to_owned());
        }
        next = list["next"]
            .as_str()
            .map(|after| Post::told(post.get(&format!("/more?in=inbox&after={after}"))));
    }
    subjects.sort();
    subjects.dedup();
    assert_eq!(subjects.len(), 70);
}

#[test]
fn nothing_of_a_removed_person_is_kept() {
    let mut post = Post::start();
    let id = post.arrive("prizes@example.net", "You won a boat", "Text");
    post.deed("spam", &[&id], "inbox", "");
    let lessons = |post: &mut Post| {
        let counted = post
            .app
            .run(|| statement("SELECT count(*) FROM lesson").one::<(i64,)>());
        counted.unwrap().unwrap().0
    };
    assert_eq!(lessons(&mut post), 1);

    let gone = acloud::events::platform::PERSON_REMOVED;
    post.app.deliver(gone, "1").unwrap();

    assert_eq!(lessons(&mut post), 0);
}
