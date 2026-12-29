use acloud::db::statement;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use super::kit::Post;
use super::outlet::{Outlet, letter, send};
use super::programs::Program;
use super::provider::{Provider, mail};

const WRITING: [&str; 7] = [
    "SELECT", "STORE", "EXPUNGE", "MOVE", "COPY", "CREATE", "DELETE",
];

pub fn start(fill: impl FnOnce(&mut Program)) -> (Post, Provider) {
    let (mut post, mut provider) = Provider::start(fill);
    provider.pass(&mut post);
    provider.said.clear();
    (post, provider)
}

pub fn boat() -> (Post, Provider, String) {
    let (mut post, provider) = start(|program| {
        program.append("INBOX", "()", &mail("Boat"));
        program.append("INBOX", "()", &mail("Plan"));
    });
    let boat = talk(&mut post, "/", "Boat");
    (post, provider, boat)
}

pub fn talk(post: &mut Post, path: &str, subject: &str) -> String {
    post.row(path, subject)["id"].as_str().unwrap().to_owned()
}

pub fn there(provider: &mut Provider, folder: &str, subject: &str) -> usize {
    provider.program.done(&format!("EXAMINE {folder}"));
    let said = provider.program.done(&format!("SEARCH SUBJECT {subject}"));
    let line = said.lines().find(|line| line.starts_with("* SEARCH"));
    line.map_or(0, |line| line.split_whitespace().skip(2).count())
}

pub fn flags(provider: &mut Provider, folder: &str) -> String {
    provider.program.done(&format!("EXAMINE {folder}"));
    provider.program.done("FETCH 1 FLAGS")
}

fn nothing_written(provider: &Provider) {
    for word in WRITING {
        assert!(!provider.said.contains(word), "{word}: {}", provider.said);
    }
}

pub fn wishes(post: &mut Post) -> i64 {
    let count = "SELECT count(*) FROM wish";
    let count = post.app.run(|| statement(count).one::<(i64,)>());
    count.unwrap().unwrap().0
}

pub fn undo(post: &mut Post, deed: Value) {
    assert_eq!(post.post("/undo", deed), Answer::Done);
}

#[test]
fn emptying_after_thirty_days_never_reaches_the_provider() {
    let (mut post, mut provider) = start(|program| {
        program.append("Trash", "()", &mail("Boat"));
        program.append("Junk", "()", &mail("Prize"));
    });
    assert_eq!(post.subjects("/?in=trash"), ["Boat"]);
    let later = "UPDATE slot SET since = now() - interval '31 days'
        WHERE folder IN (SELECT id FROM shelf WHERE person LIKE 'mailbox:%')";
    post.app.run(|| statement(later).execute()).unwrap();
    post.app.run_job("sweep", "").unwrap();
    assert!(post.subjects("/?in=trash").is_empty());
    provider.again(&mut post);
    provider.again(&mut post);
    nothing_written(&provider);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 1);
    assert_eq!(there(&mut provider, "Junk", "Prize"), 1);
    assert!(post.subjects("/?in=trash").is_empty(), "it does not return");
}

#[test]
fn leaving_the_provider_deletes_nothing_there() {
    let (mut post, mut provider, boat) = boat();
    post.deed("trash", &[&boat], "inbox", "");
    post.whose = None;
    let id = provider.id;
    post.delete(&format!("/mailboxes/{id}"));
    post.app.news_were_missed().unwrap();
    assert!(!provider.visited());
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 1);
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn looking_and_snoozing_send_nothing() {
    let (mut post, mut provider, boat) = boat();
    let until = acloud::prelude::Timestamp::now().plus(std::time::Duration::from_secs(3600));
    post.deed("snooze", &[&boat], "inbox", &until.to_string());
    post.deed("category", &[&boat], "inbox", "social");
    provider.again(&mut post);
    nothing_written(&provider);
}

#[test]
fn what_a_person_marks_is_marked_there() {
    let (mut post, mut provider, boat) = boat();
    post.deed("read", &[&boat], "inbox", "");
    post.deed("star", &[&boat], "inbox", "");
    provider.again(&mut post);
    let marked = flags(&mut provider, "INBOX");
    assert!(
        marked.contains("\\Seen") && marked.contains("\\Flagged"),
        "{marked}"
    );
    assert_eq!(wishes(&mut post), 0);
    post.deed("unread", &[&boat], "inbox", "");
    post.deed("unstar", &[&boat], "inbox", "");
    provider.again(&mut post);
    let marked = flags(&mut provider, "INBOX");
    assert!(
        !marked.contains("\\Seen") && !marked.contains("\\Flagged"),
        "{marked}"
    );
    provider.said.clear();
    provider.again(&mut post);
    nothing_written(&provider);
    assert_eq!(post.row("/", "Boat")["unread"], true);
}

#[test]
fn what_a_person_moves_is_moved_there() {
    let (mut post, mut provider, boat) = boat();
    let deed = post.deed("trash", &[&boat], "inbox", "");
    provider.again(&mut post);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 0);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 1);
    assert_eq!(wishes(&mut post), 0);
    provider.again(&mut post);
    assert_eq!(post.subjects("/?in=trash"), ["Boat"]);
    undo(&mut post, deed);
    provider.again(&mut post);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 1);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 0);
    provider.again(&mut post);
    assert!(post.subjects("/?in=trash").is_empty());
    assert!(post.subjects("/").contains(&"Boat".to_owned()));
}

#[test]
fn what_a_person_deletes_for_good_is_deleted_there() {
    let (mut post, mut provider, boat) = boat();
    post.deed("trash", &[&boat], "inbox", "");
    post.deed("delete", &[&boat], "trash", "");
    provider.again(&mut post);
    provider.again(&mut post);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 0);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 0);
    assert_eq!(there(&mut provider, "INBOX", "Plan"), 1);
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn a_trash_emptied_by_hand_is_emptied_there() {
    let (mut post, mut provider) = start(|program| {
        program.append("Trash", "()", &mail("Boat"));
        program.append("INBOX", "()", &mail("Plan"));
    });
    post.ask("/empty", json!({"place": "trash"}));
    provider.again(&mut post);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 0);
    assert_eq!(there(&mut provider, "INBOX", "Plan"), 1);
}

pub fn later(post: &mut Post) {
    let due = "UPDATE wish SET due_at = now() - interval '1 second'";
    post.app.run(|| statement(due).execute()).unwrap();
}

fn moved_in_each_way(lacks: &[&'static str]) {
    let (mut post, mut provider, boat) = boat();
    provider.lacks = lacks.to_vec();
    post.deed("trash", &[&boat], "inbox", "");
    provider.again(&mut post);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 1, "{lacks:?}");
    if lacks.len() == 2 {
        assert_eq!(
            there(&mut provider, "INBOX", "Boat"),
            1,
            "copy not seen yet"
        );
        provider.pass(&mut post);
    }
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 0, "{lacks:?}");
    assert_eq!(there(&mut provider, "Trash", "Boat"), 1, "{lacks:?}");
    assert_eq!(there(&mut provider, "INBOX", "Plan"), 1, "{lacks:?}");
    provider.whole(&mut post);
    provider.whole(&mut post);
    assert_eq!(post.subjects("/?in=trash"), ["Boat"], "{lacks:?}");
    assert_eq!(post.subjects("/"), ["Plan"], "{lacks:?}");
    assert_eq!(wishes(&mut post), 0, "{lacks:?}");
    let is_told = !lacks.contains(&"UIDPLUS");
    assert_eq!(provider.said.contains("BODY"), !is_told, "{lacks:?}");
}

#[test]
fn servers_that_can_less_get_the_same_done() {
    moved_in_each_way(&[]);
    moved_in_each_way(&["MOVE"]);
    moved_in_each_way(&["UIDPLUS"]);
    moved_in_each_way(&["MOVE", "UIDPLUS"]);
}

#[test]
fn mails_that_others_marked_for_deletion_are_not_deleted_along() {
    let (mut post, mut provider, boat) = boat();
    provider.lacks = vec!["MOVE", "UIDPLUS"];
    provider.program.done("SELECT INBOX");
    provider.program.done("STORE 2 +FLAGS (\\Deleted)");
    post.deed("trash", &[&boat], "inbox", "");
    provider.again(&mut post);
    assert_eq!(there(&mut provider, "INBOX", "Plan"), 1);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 1);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 0);
    assert_eq!(wishes(&mut post), 1, "it is tried again");
}

#[test]
fn an_answer_that_was_lost_changes_nothing() {
    let (mut post, mut provider, boat) = boat();
    post.deed("trash", &[&boat], "inbox", "");
    provider.cut_after(&mut post, "UID MOVE");
    assert_eq!(there(&mut provider, "Trash", "Boat"), 1);
    assert_eq!(wishes(&mut post), 1);
    later(&mut post);
    provider.whole(&mut post);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 1);
    assert_eq!(post.subjects("/?in=trash"), ["Boat"]);
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn an_undo_after_a_lost_answer_counts() {
    let (mut post, mut provider, boat) = boat();
    let deed = post.deed("trash", &[&boat], "inbox", "");
    provider.cut_after(&mut post, "UID MOVE");
    undo(&mut post, deed);
    provider.whole(&mut post);
    provider.pass(&mut post);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 1);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 0);
    provider.whole(&mut post);
    assert_eq!(post.subjects("/").len(), 2);
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn a_mark_after_a_lost_answer_counts() {
    let (mut post, mut provider, boat) = boat();
    post.deed("star", &[&boat], "inbox", "");
    provider.cut_after(&mut post, "UID STORE");
    post.deed("unstar", &[&boat], "inbox", "");
    provider.whole(&mut post);
    assert!(!flags(&mut provider, "INBOX").contains("\\Flagged"));
    provider.whole(&mut post);
    assert_eq!(post.row("/", "Boat")["starred"], false);
}

#[test]
fn offline_changes_are_brought_over_later() {
    let (mut post, mut provider, boat) = boat();
    post.deed("trash", &[&boat], "inbox", "");
    post.deed("star", &[&boat], "trash", "");
    for _ in 0..4 {
        later(&mut post);
        provider.call(&mut post);
        provider.meet(&mut post).0.leave().unwrap();
        post.app.run_workers().unwrap();
    }
    assert_eq!(post.subjects("/?in=trash"), ["Boat"], "never undone");
    assert_eq!(wishes(&mut post), 2);
    later(&mut post);
    provider.again(&mut post);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 1);
    assert!(flags(&mut provider, "Trash").contains("\\Flagged"));
}

#[test]
fn a_folder_that_is_gone_is_made_anew() {
    let (mut post, mut provider) = start(|program| {
        program.done("CREATE Boats");
        program.append("INBOX", "()", &mail("Boat"));
    });
    let page = post.page("/");
    let all = page["frame"]["folders"].as_array().unwrap();
    let boats = all.iter().find(|one| one["name"] == "Boats").unwrap();
    let boats = boats["id"].as_str().unwrap().to_owned();
    let boat = talk(&mut post, "/", "Boat");
    provider.program.done("DELETE Boats");
    post.deed("move", &[&boat], "inbox", &boats);
    provider.again(&mut post);
    assert_eq!(there(&mut provider, "Boats", "Boat"), 1);
    provider.whole(&mut post);
    provider.whole(&mut post);
    assert_eq!(post.subjects(&format!("/?in=folder:{boats}")), ["Boat"]);
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn when_both_sides_move_a_mail_the_provider_counts() {
    let (mut post, mut provider, boat) = boat();
    post.deed("trash", &[&boat], "inbox", "");
    provider.program.done("SELECT INBOX");
    provider.program.done("MOVE 1 Junk");
    provider.whole(&mut post);
    assert_eq!(post.subjects("/?in=spam"), ["Boat"]);
    assert!(post.subjects("/?in=trash").is_empty());
    assert_eq!(there(&mut provider, "Junk", "Boat"), 1);
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn a_mail_moved_there_while_it_is_deleted_here_comes_back() {
    let (mut post, mut provider) = start(|program| {
        program.append("Trash", "()", &mail("Boat"));
    });
    let boat = talk(&mut post, "/?in=trash", "Boat");
    provider.program.done("SELECT Trash");
    provider.program.done("MOVE 1 INBOX");
    post.deed("delete", &[&boat], "trash", "");
    provider.whole(&mut post);
    provider.whole(&mut post);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 1);
    assert_eq!(post.subjects("/"), ["Boat"]);
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn a_mail_deleted_there_while_it_is_moved_here_is_gone() {
    let (mut post, mut provider, boat) = boat();
    post.deed("trash", &[&boat], "inbox", "");
    provider.program.done("SELECT INBOX");
    provider.program.done("STORE 1 +FLAGS (\\Deleted)");
    provider.program.done("EXPUNGE");
    provider.whole(&mut post);
    assert!(post.subjects("/?in=trash").is_empty());
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn a_mark_and_a_move_of_the_two_sides_both_count() {
    let (mut post, mut provider, boat) = boat();
    post.deed("star", &[&boat], "inbox", "");
    provider.program.done("SELECT INBOX");
    provider.program.done("STORE 1 +FLAGS (\\Seen)");
    provider.whole(&mut post);
    let marked = flags(&mut provider, "INBOX");
    assert!(
        marked.contains("\\Seen") && marked.contains("\\Flagged"),
        "{marked}"
    );
    let row = post.row("/", "Boat");
    assert_eq!(
        (&row["unread"], &row["starred"]),
        (&json!(false), &json!(true))
    );
}

pub fn theirs(post: &mut Post, provider: &mut Provider) -> String {
    let draft = mail("Boat").replace("lena@", "ben@");
    provider.program.append("Drafts", "(\\Draft)", &draft);
    provider.whole(post);
    let page = post.page("/?in=drafts");
    let talk = page["list"]["rows"][0]["id"].as_str().unwrap().to_owned();
    let page = post.page(&format!("/?in=drafts&open={talk}"));
    let draft = &page["open"]["messages"][0]["id"];
    draft.as_str().unwrap().to_owned()
}

pub fn written(key: &str, draft: &str) -> Value {
    let mut written = letter(key, &["lena@example.com"], "Boat");
    written["draft"] = json!(draft);
    written
}

#[test]
fn a_draft_from_there_that_is_sent_here_disappears_there() {
    let (mut post, mut provider, mut outlet) = Outlet::start();
    let draft = theirs(&mut post, &mut provider);
    let saved = post.ask("/drafts", written("s1", &draft));
    let saved = saved["draft"].as_str().unwrap().to_owned();
    let saved = post.ask("/drafts", written("s2", &saved));
    let saved = saved["draft"].as_str().unwrap().to_owned();
    provider.said.clear();
    provider.whole(&mut post);
    nothing_written(&provider);
    assert_eq!(post.subjects("/?in=drafts"), ["Boat"], "only once");
    send(&mut post, written("k1", &saved));
    provider.whole(&mut post);
    assert_eq!(there(&mut provider, "Drafts", "Boat"), 1, "not sent yet");
    outlet.take();
    provider.again(&mut post);
    assert_eq!(there(&mut provider, "Drafts", "Boat"), 0);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 0);
    provider.whole(&mut post);
    assert!(post.subjects("/?in=drafts").is_empty());
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn a_draft_whose_mail_is_refused_stays_there() {
    let (mut post, mut provider, mut outlet) = Outlet::start();
    let draft = theirs(&mut post, &mut provider);
    send(&mut post, written("k1", &draft));
    let mut client = outlet.entered();
    client.received().unwrap();
    client.send("553 5.7.1 not owned by you\r\n").unwrap();
    provider.whole(&mut post);
    assert_eq!(there(&mut provider, "Drafts", "Boat"), 1);
    assert_eq!(post.subjects("/?in=drafts"), ["Boat"]);
}

#[test]
fn a_draft_from_there_that_is_discarded_here_goes_to_the_trash_there() {
    let (mut post, mut provider, _outlet) = Outlet::start();
    let draft = theirs(&mut post, &mut provider);
    let saved = post.ask("/drafts", written("s1", &draft));
    let saved = saved["draft"].as_str().unwrap().to_owned();
    assert_eq!(post.delete(&format!("/drafts/{saved}")), Answer::Done);
    provider.again(&mut post);
    assert_eq!(there(&mut provider, "Drafts", "Boat"), 0);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 1);
    provider.whole(&mut post);
    assert_eq!(post.subjects("/?in=trash"), ["Boat"], "only once");
}

#[test]
fn a_change_that_is_refused_is_told_and_tried_again() {
    let (mut post, mut provider, boat) = boat();
    provider.lacks = vec!["MOVE", "UIDPLUS"];
    provider.program.done("SELECT INBOX");
    provider.program.done("STORE 2 +FLAGS (\\Deleted)");
    post.deed("trash", &[&boat], "inbox", "");
    for told in [0, 0, 0, 1] {
        assert_eq!(post.page("/")["frame"]["stuck"], told);
        later(&mut post);
        provider.again(&mut post);
    }
    assert_eq!(post.subjects("/?in=trash"), ["Boat"]);
    provider.program.done("STORE 2 -FLAGS (\\Deleted)");
    assert_eq!(post.post("/stuck", json!({})), Answer::Done);
    assert_eq!(post.page("/")["frame"]["stuck"], 0);
    provider.again(&mut post);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 1);
    provider.pass(&mut post);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 0);
    provider.whole(&mut post);
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn a_change_that_got_stuck_can_be_left() {
    let (mut post, mut provider, boat) = boat();
    post.deed("star", &[&boat], "inbox", "");
    let stuck = "UPDATE wish SET tries = 3, due_at = now() + interval '1 hour'";
    post.app.run(|| statement(stuck).execute()).unwrap();
    assert_eq!(post.delete("/stuck"), Answer::Done);
    assert_eq!(wishes(&mut post), 0);
    provider.whole(&mut post);
    nothing_written(&provider);
    assert_eq!(post.row("/", "Boat")["starred"], true);
}

#[test]
fn everything_chosen_at_once_goes_there_too() {
    let (mut post, mut provider, _boat) = boat();
    post.ask(
        "/everything",
        json!({"act": "trash", "place": "inbox", "q": ""}),
    );
    provider.again(&mut post);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 1);
    assert_eq!(there(&mut provider, "Trash", "Plan"), 1);
}

#[test]
fn what_a_filter_does_stays_here() {
    let (mut post, mut provider, _boat) = boat();
    let actions = json!({"star": true, "read": true, "archive": true});
    let filter = json!({"conditions": {"words": "Later"}, "actions": actions});
    post.ask("/filters", filter);
    provider.program.append("INBOX", "()", &mail("Later"));
    provider.whole(&mut post);
    assert!(!post.subjects("/").contains(&"Later".to_owned()));
    provider.said.clear();
    provider.whole(&mut post);
    nothing_written(&provider);
}

#[test]
fn a_folder_that_was_numbered_anew_undoes_nothing() {
    let (mut post, mut provider, boat) = boat();
    post.deed("trash", &[&boat], "inbox", "");
    let anew = "UPDATE shelf SET validity = validity + 7 WHERE person = '2'";
    post.app.run(|| statement(anew).execute()).unwrap();
    provider.whole(&mut post);
    assert_eq!(post.subjects("/?in=trash"), ["Boat"]);
    assert_eq!(post.subjects("/"), ["Plan"]);
    provider.pass(&mut post);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 1);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 0);
    assert_eq!(wishes(&mut post), 0);
}
