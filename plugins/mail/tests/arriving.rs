use crate::kit::Post;
use acloud::db::statement;
use acloud::notifications::Notification;
use acloud::serde_json::{Value, json};

fn argument(notice: &Notification, name: &str) -> String {
    let mut all = notice.arguments.iter();
    let found = all.find(|(known, _)| known == name);
    found.expect("the argument").1.clone()
}

fn told(post: &mut Post) -> Vec<String> {
    let stand_ins = post.app.stand_ins();
    let all = stand_ins.notifications.iter();
    all.map(|(_, notice)| argument(notice, "subject")).collect()
}

fn started() -> Post {
    let mut post = Post::start();
    post.page("/");
    post.ben();
    post
}

fn set(post: &mut Post, notices: &str) {
    let wished: Value = json!({"undo_seconds": 10, "pane": "none", "after": "list",
        "reply_all": false, "previews": true, "layout": "tabs", "categories": ["promotions"],
        "density": "normal", "notices": notices});
    post.ada().put("/prefs", wished);
    post.ben();
}

fn places(post: &mut Post) -> Vec<(String, String)> {
    let text = "SELECT l.subject, f.kind FROM slot p JOIN letter l ON l.id = p.letter
        JOIN shelf f ON f.id = p.folder ORDER BY l.id";
    let found = post.app.run(|| statement(text).rows::<(String, String)>());
    found.unwrap()
}

#[test]
fn a_filter_for_words_works_while_nobody_looks() {
    let mut post = Post::start();
    post.page("/");
    let filter = json!({"conditions": {"words": "harbour"}, "actions": {"trash": true}});
    post.ask("/filters", filter);
    post.ben();

    post.arrive("tom@example.com", "Fee", "Please pay the harbour fee");
    post.arrive("lena@example.com", "Boat", "At noon");
    post.app.run_jobs().unwrap();

    let named = |subject: &str, kind: &str| (subject.to_owned(), kind.to_owned());
    assert_eq!(
        places(&mut post),
        [named("Fee", "trash"), named("Boat", "inbox")]
    );
    assert_eq!(told(&mut post), ["Boat"]);
}

#[test]
fn mail_for_a_person_who_never_came_waits_for_them() {
    let mut post = Post::start();
    post.ben();
    post.arrive("lena@example.com", "Boat", "At noon");
    post.app.run_jobs().unwrap();

    assert!(told(&mut post).is_empty());
    assert_eq!(post.ada().subjects("/"), ["Boat"]);
}

#[test]
fn new_mail_is_told_once_to_its_owner() {
    let mut post = started();
    post.arrive("lena@example.com", "Boat", "At noon");
    post.app.run_jobs().unwrap();
    post.app.run_job("sort", r#"{"person": "1"}"#).unwrap();
    post.ada().page("/");

    let stand_ins = post.app.stand_ins();
    let [(people, notice)] = stand_ins.notifications.as_slice() else {
        panic!("{}", stand_ins.notifications.len());
    };
    assert_eq!(*people, ["1"]);
    assert_eq!(argument(notice, "sender"), "lena");
}

#[test]
fn a_person_chooses_what_is_told() {
    let mut post = started();
    let offer = "New tents.\n\nUnsubscribe: https://example.net/leave?id=7";
    for (notices, heard) in [("main", 0), ("all", 1), ("none", 1)] {
        set(&mut post, notices);
        post.arrive("newsletter@example.net", "20% off tents", offer);
        post.app.run_jobs().unwrap();
        assert_eq!(told(&mut post).len(), heard, "{notices}");
    }
}
