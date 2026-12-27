use std::time::Duration;

use crate::kit::{Post, refused};
use acloud::Timestamp;
use acloud::db::statement;
use acloud::pages::Answer;
use acloud::serde_json::json;

fn in_seconds(seconds: u64) -> String {
    let at = Timestamp::now().plus(Duration::from_secs(seconds));
    json!(at).as_str().unwrap().to_owned()
}

fn an_hour_passes(post: &mut Post) {
    let earlier = "UPDATE snooze SET until = until - interval '61 minutes'";
    let moved = post.app.run(|| statement(earlier).execute());
    assert_eq!(moved.unwrap(), 1);
}

#[test]
fn a_snoozed_conversation_comes_back_unread() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Boat", "Text");
    post.deed("read", &[&id], "inbox", "");

    post.deed("snooze", &[&id], "inbox", &in_seconds(3600));
    assert!(post.subjects("/").is_empty());
    assert_eq!(post.subjects("/?in=snoozed"), ["Boat"]);
    an_hour_passes(&mut post);

    assert_eq!(post.row("/", "Boat")["unread"], true);
    assert!(post.subjects("/?in=snoozed").is_empty());
}

#[test]
fn the_end_of_a_snooze_is_told_once() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Boat", "Text");
    post.page("/");
    post.deed("snooze", &[&id], "inbox", &in_seconds(3600));
    an_hour_passes(&mut post);

    let waking = json!({"person": "1", "talk": id}).to_string();
    post.app.run_job("wake", &waking).unwrap();
    post.app.run_job("wake", &waking).unwrap();

    assert_eq!(post.app.stand_ins().notifications.len(), 1);
    let moved = "SELECT f.kind FROM slot p JOIN shelf f ON f.id = p.folder";
    let kinds = post.app.run(|| statement(moved).rows::<(String,)>());
    assert_eq!(kinds.unwrap(), [("inbox".to_owned(),)]);
}

#[test]
fn snoozing_is_undone_and_needs_a_time_ahead() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Boat", "Text");
    let undo = post.deed("snooze", &[&id], "inbox", &in_seconds(600));
    post.post("/undo", undo);
    assert_eq!(post.subjects("/"), ["Boat"]);

    let past = json!({"act": "snooze", "talks": [id], "value": "2020-01-01T00:00:00Z"});
    assert_eq!(
        refused(post.post("/do", past)),
        "Choose a time in the next 12 months."
    );
}

#[test]
fn a_simple_filter_works_without_anybody_looking() {
    let mut post = Post::start();
    let filter = json!({"conditions": {"from": "news@example.com"}, "actions": {"archive": true, "read": true}});
    post.ask("/filters", filter);

    post.arrive("news@example.com", "Offers", "Text");

    assert_eq!(post.app.badge().unwrap(), 0);
    assert!(post.subjects("/").is_empty());
    assert_eq!(post.subjects("/?in=all"), ["Offers"]);
}

#[test]
fn a_filter_with_several_conditions_labels_new_mail_only() {
    let mut post = Post::start();
    post.arrive("tom@example.com", "Invoice 1", "Please pay the harbour fee");
    let label = post.ask("/labels", json!({"name": "Bills", "colour": "red"}));
    let conditions = json!({"from": "tom", "words": "harbour", "without": "reminder"});
    let actions = json!({"labels": [label["keyword"]], "star": true});
    post.ask(
        "/filters",
        json!({"conditions": conditions, "actions": actions}),
    );

    post.arrive("tom@example.com", "Invoice 2", "Please pay the harbour fee");
    post.arrive("tom@example.com", "Invoice 3", "harbour, last reminder");
    post.arrive("lena@example.com", "Trip", "harbour at noon");

    assert_eq!(post.subjects("/?in=label:bills"), ["Invoice 2"]);
    assert_eq!(post.subjects("/?in=starred"), ["Invoice 2"]);
}

#[test]
fn a_filter_is_applied_to_older_mail() {
    let mut post = Post::start();
    post.arrive("tom@example.com", "Invoice 1", "Text");
    post.arrive("lena@example.com", "Boat", "Text");
    let filter = json!({"conditions": {"subject": "invoice"}, "actions": {"archive": true}});
    let id = post.ask("/filters", filter);

    let done = post.ask(&format!("/filters/{id}/apply"), json!({}));

    assert_eq!(done["changed"], 1);
    assert_eq!(post.subjects("/"), ["Boat"]);
}

#[test]
fn filters_belong_to_one_person() {
    let mut post = Post::start();
    let filter = json!({"conditions": {"subject": "x"}, "actions": {"read": true}});
    let id = post.ask("/filters", filter.clone());
    let path = format!("/filters/{id}");
    assert_eq!(post.ben().delete(&path), Answer::NotFound);
    assert_eq!(post.ben().put(&path, filter), Answer::NotFound);
    assert_eq!(post.page("/settings?tab=filters")["filters"], json!([]));
    assert_eq!(post.ada().page("/settings")["filters"][0]["at_once"], true);
}

#[test]
fn a_blocked_sender_lands_in_spam() {
    let mut post = Post::start();
    let input = json!({"address": "bad@example.com", "on": true});
    post.post("/block", input);
    let id = post.arrive("bad@example.com", "Win", "Text");

    assert_eq!(post.subjects("/?in=spam"), ["Win"]);
    let open = post.page(&format!("/?in=spam&open={id}"))["open"].clone();
    assert_eq!(open["messages"][0]["blocked"], true);
    post.post("/block", json!({"address": "bad@example.com", "on": false}));
    post.arrive("bad@example.com", "Again", "Text");
    assert_eq!(post.subjects("/"), ["Again"]);
}

#[test]
fn the_absence_reply_is_kept() {
    let mut post = Post::start();
    let empty = json!({"enabled": true, "subject": "", "text": " ", "start": null, "end": null, "known": true});
    assert_eq!(
        refused(post.put("/absence", empty)),
        "Write the reply people get."
    );
    let away = json!({"enabled": true, "subject": "Away", "text": "Back on Monday", "start": null, "end": null, "known": true});
    assert_eq!(post.put("/absence", away), Answer::Done);
    assert_eq!(post.page("/")["frame"]["away"], true);
}

#[test]
fn nothing_of_a_removed_person_stays() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Boat", "Text");
    post.ask("/labels", json!({"name": "Trips", "colour": "blue"}));
    post.deed("snooze", &[&id], "inbox", &in_seconds(600));

    let removed = acloud::events::platform::PERSON_REMOVED;
    post.app.deliver(removed, "1").unwrap();

    assert_eq!(post.page("/")["frame"]["labels"], json!([]));
    assert_eq!(post.page("/")["frame"]["snoozed"], 0);
}

#[test]
fn changed_mail_reloads_open_pages() {
    let mut post = Post::start();
    post.arrive("lena@example.com", "Boat", "Hi");
    assert_eq!(post.app.stand_ins().changes[0].kind, "box");
}

#[test]
fn a_changed_setting_stays_while_mail_is_sorted_and_indexed() {
    let mut post = Post::start();
    post.arrive("lena@example.com", "Boat", "Text");
    post.page("/");
    let stale = "SELECT density, index_token FROM preference WHERE person = '1'";
    let read = |post: &mut Post| {
        let rows = post.app.run(|| statement(stale).rows::<(String, String)>());
        rows.unwrap().remove(0)
    };
    let before = read(&mut post);

    let wished = json!({"undo_seconds": 10, "pane": "none", "after": "list", "reply_all": false,
        "previews": true, "layout": "tabs", "categories": ["promotions"], "density": "compact",
        "notices": "none"});
    post.put("/prefs", wished);
    post.ask("/index", json!({}));
    post.page("/");

    let after = read(&mut post);
    assert_eq!(after.0, "compact");
    assert_ne!(after.1, before.1);
}
