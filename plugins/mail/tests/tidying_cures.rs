use acloud::db::statement;
use acloud::pages::Answer;
use acloud::serde_json::json;
use mail::mailbox;

use super::kit::{Post, refused};
use super::provider::{Provider, mail};
use super::tidying::{boat, flags, later, nothing_written, start, talk, there, undo, wishes};

pub fn rounds(post: &mut Post, provider: &mut Provider, count: usize) {
    for _ in 0..count {
        later(post);
        provider.whole(post);
    }
}

pub fn stuck(post: &mut Post) {
    let stuck = "UPDATE wish SET tries = 3, due_at = now() + interval '1 hour'";
    post.app.run(|| statement(stuck).execute()).unwrap();
}

#[test]
fn an_undo_after_a_copy_whose_answer_was_lost_leaves_one_mail() {
    let (mut post, mut provider, boat) = boat();
    provider.lacks = vec!["MOVE"];
    let deed = post.deed("trash", &[&boat], "inbox", "");
    provider.cut_after(&mut post, "UID COPY");
    undo(&mut post, deed);
    rounds(&mut post, &mut provider, 5);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 1);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 0);
    assert_eq!(post.subjects("/").len(), 2);
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn an_undo_while_the_original_is_being_erased_leaves_it_whole() {
    let (mut post, mut provider, boat) = boat();
    provider.lacks = vec!["MOVE"];
    let deed = post.deed("trash", &[&boat], "inbox", "");
    provider.cut_after(&mut post, "+FLAGS");
    assert!(flags(&mut provider, "INBOX").contains("Deleted"));
    undo(&mut post, deed);
    rounds(&mut post, &mut provider, 5);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 1);
    assert!(!flags(&mut provider, "INBOX").contains("Deleted"));
    assert_eq!(there(&mut provider, "Trash", "Boat"), 0);
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn a_copy_that_is_never_recognised_is_made_three_times_at_most() {
    let (mut post, mut provider, boat) = boat();
    provider.lacks = vec!["MOVE"];
    provider.twists = true;
    post.deed("trash", &[&boat], "inbox", "");
    rounds(&mut post, &mut provider, 8);
    let made = there(&mut provider, "Trash", "Boat");
    assert!((1..=3).contains(&made), "{made} copies");
    rounds(&mut post, &mut provider, 4);
    assert_eq!(there(&mut provider, "Trash", "Boat"), made);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 1);
    assert_eq!(post.page("/")["frame"]["stuck"], 1);
    post.post("/stuck", json!({}));
    rounds(&mut post, &mut provider, 1);
    assert_eq!(there(&mut provider, "Trash", "Boat"), made + 1);
}

#[test]
fn what_another_device_fetched_back_is_not_deleted() {
    let (mut post, mut provider, boat) = boat();
    let deed = post.deed("trash", &[&boat], "inbox", "");
    let page = post.page("/");
    let mut all = page["frame"]["folders"].as_array().into_iter().flatten();
    let trash = all.find(|one| one["kind"] == "trash").unwrap()["id"].clone();
    let trash = trash.as_str().unwrap().to_owned();
    let letter =
        "SELECT max(l.id) FROM letter l WHERE l.subject = 'Boat' AND l.person LIKE 'mailbox:%'";
    let letter = post.app.run(|| statement(letter).one::<(i64,)>());
    let letter = letter.unwrap().unwrap().0.to_string();
    undo(&mut post, deed);
    let owner = provider.owner();
    let expelled = post.app.run(|| {
        mailbox::on_behalf_of(&owner, || {
            mailbox::expel(std::slice::from_ref(&letter), &trash)
        })
    });
    let expelled = expelled.unwrap();
    assert!(expelled.taken.is_empty() && expelled.gone.is_empty());
    rounds(&mut post, &mut provider, 3);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 1);
}

#[test]
fn a_deletion_that_is_taken_back_brings_the_mail_back() {
    let (mut post, mut provider) = start(|program| {
        program.append("Trash", "()", &mail("Boat"));
    });
    let boat = talk(&mut post, "/?in=trash", "Boat");
    post.deed("delete", &[&boat], "trash", "");
    provider.cut_after(&mut post, "+FLAGS");
    assert!(flags(&mut provider, "Trash").contains("Deleted"));
    stuck(&mut post);
    assert!(post.subjects("/?in=trash").is_empty());
    assert_eq!(post.delete("/stuck"), Answer::Done);
    assert_eq!(post.page("/")["frame"]["stuck"], 0);
    rounds(&mut post, &mut provider, 3);
    assert_eq!(post.subjects("/?in=trash"), ["Boat"]);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 1);
    assert!(!flags(&mut provider, "Trash").contains("Deleted"));
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn a_move_that_is_taken_back_shows_the_mail_where_it_lies_there() {
    let (mut post, mut provider, boat) = boat();
    post.deed("trash", &[&boat], "inbox", "");
    stuck(&mut post);
    assert_eq!(post.delete("/stuck"), Answer::Done);
    assert_eq!(post.subjects("/").len(), 2);
    assert!(post.subjects("/?in=trash").is_empty());
    rounds(&mut post, &mut provider, 3);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 1);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 0);
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn a_folder_of_a_connected_mailbox_is_changed_only_at_its_provider() {
    let (mut post, mut provider) = start(|program| {
        program.done("CREATE Boats");
        program.append("Boats", "()", &mail("Boat"));
    });
    let page = post.page("/");
    let mut all = page["frame"]["folders"].as_array().into_iter().flatten();
    let boats = all.find(|one| one["name"] == "Boats").unwrap()["id"].clone();
    let boats = boats.as_str().unwrap().to_owned();
    let path = format!("/folders/{boats}");
    refused(post.put(&path, json!({"name": "Ships"})));
    refused(post.delete(&path));
    refused(post.post("/folders", json!({"name": "New"})));
    provider.whole(&mut post);
    assert_eq!(there(&mut provider, "Boats", "Boat"), 1);
    assert_eq!(post.subjects(&format!("/?in=folder:{boats}")), ["Boat"]);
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
    assert_eq!(post.row("/", "Boat")["starred"], false);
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
fn trying_again_makes_no_second_copy_before_somebody_looked() {
    let (mut post, mut provider, boat) = boat();
    provider.lacks = vec!["MOVE"];
    post.deed("trash", &[&boat], "inbox", "");
    provider.cut_after(&mut post, "UID COPY");
    stuck(&mut post);
    assert_eq!(post.post("/stuck", json!({})), Answer::Done);
    rounds(&mut post, &mut provider, 4);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 1);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 0);
    assert_eq!(wishes(&mut post), 0);
}
