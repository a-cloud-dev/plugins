use super::kit::Post;
use acloud::db::statement;
use acloud::serde_json::{Value, json};

const LEAVE: &str = "New tents.\n\nUnsubscribe: https://example.net/leave?id=7";

pub fn prefs(changes: Value) -> Value {
    let mut all = json!({
        "undo_seconds": 10, "pane": "none", "after": "list", "reply_all": false,
        "previews": true, "layout": "tabs", "density": "normal", "notices": "main", "reminders": true,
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

    let rows = post.page("/settings?tab=filters")["subscriptions"].clone();
    assert_eq!(rows.as_array().unwrap().len(), 1);
    assert_eq!(rows[0]["address"], "newsletter@example.net");
    assert_eq!(rows[0]["link"], "https://example.net/leave?id=7");

    let others = post.ben().page("/settings?tab=filters");
    assert_eq!(others["subscriptions"], json!([]));
}

#[test]
fn messages_of_a_sender_are_counted_once_and_for_30_days() {
    let mut post = Post::start();
    let first = post.arrive("newsletter@example.net", "Tents", LEAVE);
    post.arrive("newsletter@example.net", "Stoves", LEAVE);
    post.learn();
    let count =
        |post: &mut Post| post.page("/settings?tab=filters")["subscriptions"][0]["count"].clone();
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
    let owner = post.owner();
    let left = post.app.run(|| {
        let kept = statement("SELECT count(*) FROM letter WHERE person = $1");
        kept.bind(owner).one::<(i64,)>()
    });
    assert_eq!(left.unwrap(), Some((2,)));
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
fn words_of_mail_that_is_always_read_make_a_stranger_important() {
    let mut post = Post::start();
    post.page("/");
    post.put("/prefs", prefs(json!({"layout": "priority"})));
    for number in 0..3 {
        let from = format!("clerk{number}@example.net");
        let id = post.arrive(&from, "Harbour lease renewal", "Text");
        post.deed("read", &[&id], "inbox", "");
        let from = format!("shop{number}@example.net");
        post.arrive(&from, "Garden furniture catalogue", "Text");
    }
    for number in 0..3 {
        let from = format!("fresh{number}@example.net");
        post.arrive(&from, "Harbour lease, not seen yet", "Text");
    }
    post.arrive(
        "new@example.net",
        "Question about the harbour lease",
        "Text",
    );
    post.arrive(
        "other@example.net",
        "Renewal of the garden catalogue",
        "Text",
    );

    let section = |post: &mut Post, subject: &str| post.row("/", subject)["section"].clone();
    assert_eq!(
        section(&mut post, "Question about the harbour lease"),
        "important"
    );
    assert_eq!(
        section(&mut post, "Renewal of the garden catalogue"),
        "rest"
    );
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
    let nobody = acloud::farewell::GivenTo::Nobody;
    post.app.stand_ins().remove_person("1", nobody);
    post.app.deliver(gone, "1").unwrap();

    assert_eq!(lessons(&mut post), 0);
}
