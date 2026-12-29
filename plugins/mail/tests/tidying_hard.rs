use acloud::db::statement;
use acloud::serde_json::json;

use super::kit::Post;
use super::outlet::{Outlet, send};
use super::provider::{Provider, mail};
use super::tidying::{boat, flags, later, start, talk, theirs, there, wishes, written};

fn everywhere(post: &mut Post, provider: &mut Provider) {
    for _ in 0..3 {
        provider.whole(post);
    }
}

fn kept_too() -> (Post, Provider) {
    start(|program| {
        program.done("CREATE Keep");
        program.append("Trash", "()", &mail("Boat"));
        program.append("Keep", "()", &mail("Boat"));
    })
}

fn keep_of(post: &mut Post) -> String {
    let page = post.page("/");
    let mut all = page["frame"]["folders"].as_array().into_iter().flatten();
    let keep = all.find(|one| one["name"] == "Keep").expect("the folder");
    format!("/?in=folder:{}", keep["id"].as_str().expect("its number"))
}

#[test]
fn emptying_the_trash_leaves_a_copy_in_another_folder() {
    let (mut post, mut provider) = kept_too();
    let keep = keep_of(&mut post);
    post.ask("/empty", json!({"place": "trash"}));
    assert_eq!(post.subjects(&keep), ["Boat"]);
    everywhere(&mut post, &mut provider);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 0);
    assert_eq!(there(&mut provider, "Keep", "Boat"), 1);
    assert_eq!(post.subjects(&keep), ["Boat"]);
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn deleting_for_good_leaves_a_copy_in_another_folder() {
    let (mut post, mut provider) = kept_too();
    let keep = keep_of(&mut post);
    let boat = talk(&mut post, "/?in=trash", "Boat");
    post.deed("delete", &[&boat], "trash", "");
    everywhere(&mut post, &mut provider);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 0);
    assert_eq!(there(&mut provider, "Keep", "Boat"), 1);
    assert_eq!(post.subjects(&keep), ["Boat"]);
}

#[test]
fn what_only_a_filter_threw_away_is_not_destroyed_there() {
    let (mut post, mut provider, _boat) = boat();
    let filter = json!({"conditions": {"words": "Later"}, "actions": {"trash": true}});
    post.ask("/filters", filter);
    provider.program.append("INBOX", "()", &mail("Later"));
    provider.whole(&mut post);
    assert_eq!(post.subjects("/?in=trash"), ["Later"]);
    post.ask("/empty", json!({"place": "trash"}));
    everywhere(&mut post, &mut provider);
    assert_eq!(there(&mut provider, "INBOX", "Later"), 0);
    assert_eq!(there(&mut provider, "Trash", "Later"), 1);
    assert!(post.subjects("/?in=trash").is_empty());
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn a_mail_fetched_back_there_survives_the_emptying_here() {
    let (mut post, mut provider, boat) = boat();
    post.deed("trash", &[&boat], "inbox", "");
    provider.again(&mut post);
    provider.program.done("SELECT Trash");
    provider.program.done("MOVE 1 INBOX");
    post.ask("/empty", json!({"place": "trash"}));
    everywhere(&mut post, &mut provider);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 1);
    assert_eq!(post.subjects("/").len(), 2);
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn a_copy_that_cannot_be_finished_is_made_only_once() {
    let (mut post, mut provider, boat) = boat();
    provider.lacks = vec!["MOVE"];
    provider.refuses = vec!["EXPUNGE"];
    post.deed("trash", &[&boat], "inbox", "");
    for _ in 0..4 {
        later(&mut post);
        provider.whole(&mut post);
    }
    assert_eq!(there(&mut provider, "Trash", "Boat"), 1);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 1);
    assert!(!flags(&mut provider, "INBOX").contains("Deleted"));
    assert_eq!(post.page("/")["frame"]["stuck"], 1);
    provider.refuses.clear();
    later(&mut post);
    everywhere(&mut post, &mut provider);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 1);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 0);
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn a_change_that_always_breaks_the_connection_is_told() {
    let (mut post, mut provider, boat) = boat();
    post.deed("star", &[&boat], "inbox", "");
    for _ in 0..3 {
        later(&mut post);
        provider.cut_after(&mut post, "SELECT");
    }
    assert_eq!(post.page("/")["frame"]["stuck"], 1);
}

#[test]
fn a_draft_whose_folder_is_numbered_anew_still_goes_when_it_is_sent() {
    let (mut post, mut provider, mut outlet) = Outlet::start();
    let draft = theirs(&mut post, &mut provider);
    let saved = post.ask("/drafts", written("s1", &draft));
    let saved = saved["draft"].as_str().unwrap().to_owned();
    let anew = "UPDATE shelf SET validity = validity + 7 WHERE person = '2'";
    post.app.run(|| statement(anew).execute()).unwrap();
    everywhere(&mut post, &mut provider);
    send(&mut post, written("k1", &saved));
    outlet.take();
    everywhere(&mut post, &mut provider);
    assert_eq!(there(&mut provider, "Drafts", "Boat"), 0);
    assert!(post.subjects("/?in=drafts").is_empty());
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn a_folder_with_an_umlaut_can_be_made_there() {
    let (mut post, mut provider, boat) = boat();
    let made = "INSERT INTO shelf (person, name, kind, validity, next_uid, seq, total, unread)
        SELECT person, 'Übersee & mehr', 'folder', 7, 1, 1, 0, 0 FROM shelf
        WHERE person LIKE 'mailbox:%' AND kind = 'inbox' RETURNING id";
    let id = post.app.run(|| statement(made).one::<(i64,)>());
    let id = id.unwrap().unwrap().0.to_string();
    post.deed("move", &[&boat], "inbox", &id);
    everywhere(&mut post, &mut provider);
    assert_eq!(there(&mut provider, "\"&ANw-bersee &- mehr\"", "Boat"), 1);
    assert_eq!(post.subjects(&format!("/?in=folder:{id}")), ["Boat"]);
    assert_eq!(wishes(&mut post), 0);
}
