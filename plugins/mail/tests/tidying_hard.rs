use acloud::db::statement;
use acloud::serde_json::json;

use super::kit::Post;
use super::outlet::{Outlet, send};
use super::provider::{Provider, mail};
use super::tidying::{boat, flags, later, start, talk, there, wishes};
use super::tidying_drafts::{theirs, written};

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
    let (mut post, mut provider, boat) = boat();
    let filter = json!({"conditions": {"words": "Later"}, "actions": {"trash": true}});
    post.ask("/filters", filter);
    provider.program.append("INBOX", "()", &mail("Later"));
    provider.whole(&mut post);
    assert_eq!(post.subjects("/?in=trash"), ["Later"]);
    assert_eq!(post.page("/?in=trash")["kept"], 1);
    assert_eq!(post.page("/?in=spam")["kept"], 0);
    post.deed("trash", &[&boat], "inbox", "");
    let page = post.page("/?in=trash");
    assert_eq!(
        (&page["kept"], &page["frame"]["on_the_way"]),
        (&json!(1), &json!(1))
    );
    provider.again(&mut post);
    let page = post.page("/?in=trash");
    assert_eq!(
        (&page["kept"], &page["frame"]["on_the_way"]),
        (&json!(1), &json!(0))
    );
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

#[test]
fn a_folder_made_for_a_copy_gets_it_only_once() {
    let (mut post, mut provider) = start(|program| {
        program.done("CREATE Boats");
        program.append("INBOX", "()", &mail("Boat"));
    });
    provider.lacks = vec!["MOVE"];
    let boat = talk(&mut post, "/", "Boat");
    let page = post.page("/");
    let mut all = page["frame"]["folders"].as_array().into_iter().flatten();
    let boats = all.find(|one| one["name"] == "Boats").unwrap();
    let boats = boats["id"].as_str().unwrap().to_owned();
    provider.program.done("DELETE Boats");
    post.deed("move", &[&boat], "inbox", &boats);
    everywhere(&mut post, &mut provider);
    assert_eq!(there(&mut provider, "Boats", "Boat"), 1);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 0);
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn a_target_numbered_anew_gets_the_copy_only_once() {
    let (mut post, mut provider, boat) = boat();
    provider.lacks = vec!["MOVE"];
    let anew = "UPDATE shelf SET validity = validity + 7 WHERE person = '2' AND kind = 'trash'";
    post.app.run(|| statement(anew).execute()).unwrap();
    post.deed("trash", &[&boat], "inbox", "");
    provider.whole(&mut post);
    provider.pass(&mut post);
    provider.whole(&mut post);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 1);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 0);
    assert_eq!(post.subjects("/?in=trash"), ["Boat"]);
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn a_copy_out_of_sight_is_not_made_again() {
    let (mut post, mut provider, boat) = boat();
    provider.lacks = vec!["MOVE", "UIDPLUS"];
    provider.refuses = vec!["EXAMINE Trash"];
    post.deed("trash", &[&boat], "inbox", "");
    for _ in 0..4 {
        later(&mut post);
        provider.whole(&mut post);
    }
    assert_eq!(there(&mut provider, "Trash", "Boat"), 1);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 1);
    assert_eq!(post.subjects("/?in=trash"), ["Boat"]);
}

#[test]
fn a_mail_in_trash_and_spam_is_deleted_for_good_in_both() {
    let (mut post, mut provider) = start(|program| {
        program.append("Trash", "()", &mail("Boat"));
        program.append("Junk", "()", &mail("Boat"));
    });
    post.ask("/empty", json!({"place": "trash"}));
    post.ask("/empty", json!({"place": "spam"}));
    everywhere(&mut post, &mut provider);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 0);
    assert_eq!(there(&mut provider, "Junk", "Boat"), 0);
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn a_discarded_draft_that_is_fetched_back_and_sent_leaves_nothing_there() {
    let (mut post, mut provider, mut outlet) = Outlet::start();
    let draft = theirs(&mut post, &mut provider);
    let saved = post.ask("/drafts", written("s1", &draft));
    let saved = saved["draft"].as_str().unwrap().to_owned();
    post.delete(&format!("/drafts/{saved}"));
    everywhere(&mut post, &mut provider);
    let boat = talk(&mut post, "/?in=trash", "Boat");
    let drafts = "SELECT id FROM shelf WHERE person LIKE 'mailbox:%' AND kind = 'drafts'";
    let drafts = post.app.run(|| statement(drafts).one::<(i64,)>());
    let drafts = drafts.unwrap().unwrap().0.to_string();
    post.deed("move", &[&boat], "trash", &drafts);
    everywhere(&mut post, &mut provider);
    assert_eq!(there(&mut provider, "Drafts", "Boat"), 1);
    assert!(post.subjects("/?in=trash").is_empty());
    send(&mut post, written("k1", &saved));
    outlet.take();
    everywhere(&mut post, &mut provider);
    assert_eq!(there(&mut provider, "Drafts", "Boat"), 0);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 0);
}

#[test]
fn a_copy_whose_answer_was_lost_is_not_made_again() {
    let (mut post, mut provider, boat) = boat();
    provider.lacks = vec!["MOVE"];
    let plan = talk(&mut post, "/", "Plan");
    post.deed("trash", &[&boat], "inbox", "");
    provider.cut_after(&mut post, "UID COPY");
    post.deed("star", &[&plan], "inbox", "");
    provider.again(&mut post);
    later(&mut post);
    provider.again(&mut post);
    for _ in 0..2 {
        later(&mut post);
        provider.whole(&mut post);
    }
    assert_eq!(there(&mut provider, "Trash", "Boat"), 1);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 0);
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn a_target_that_vanishes_after_a_lost_answer_is_made_anew() {
    let (mut post, mut provider) = start(|program| {
        program.done("CREATE Boats");
        program.append("INBOX", "()", &mail("Boat"));
    });
    provider.lacks = vec!["MOVE"];
    let boat = talk(&mut post, "/", "Boat");
    let page = post.page("/");
    let mut all = page["frame"]["folders"].as_array().into_iter().flatten();
    let boats = all.find(|one| one["name"] == "Boats").unwrap();
    let boats = boats["id"].as_str().unwrap().to_owned();
    post.deed("move", &[&boat], "inbox", &boats);
    provider.cut_after(&mut post, "UID COPY");
    provider.program.done("DELETE Boats");
    for _ in 0..4 {
        later(&mut post);
        provider.whole(&mut post);
    }
    assert_eq!(there(&mut provider, "Boats", "Boat"), 1);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 0);
    assert_eq!(wishes(&mut post), 0);
}
