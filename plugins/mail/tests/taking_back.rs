use acloud::pages::Answer;

use super::kit::Post;
use super::provider::{Provider, mail};
use super::tidying::{boat, flags, later, start, talk, there, undo, wishes};
use super::tidying_cures::{rounds, stuck};

fn left_after(word: &str, is_undone: bool) -> (Post, Provider) {
    let (mut post, mut provider, boat) = boat();
    if word == "UID COPY" {
        provider.lacks = vec!["MOVE"];
    }
    let deed = post.deed("trash", &[&boat], "inbox", "");
    provider.cut_after(&mut post, word);
    if is_undone {
        undo(&mut post, deed);
    }
    (post, provider)
}

fn stuck_now(post: &mut Post) -> i64 {
    post.page("/")["frame"]["stuck"].as_i64().unwrap()
}

#[test]
fn an_undo_that_waits_for_a_look_is_no_trouble() {
    let (mut post, mut provider) = left_after("UID COPY", true);
    for _ in 0..3 {
        later(&mut post);
        provider.again(&mut post);
    }
    assert_eq!(stuck_now(&mut post), 0);
    assert_eq!(wishes(&mut post), 1);
    provider.whole(&mut post);
    provider.pass(&mut post);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 0);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 1);
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn taking_back_ends_also_where_a_folder_can_never_be_read() {
    let (mut post, mut provider) = left_after("UID COPY", true);
    provider.refuses = vec!["EXAMINE Trash"];
    rounds(&mut post, &mut provider, 5);
    assert_eq!(stuck_now(&mut post), 1);
    assert_eq!(post.delete("/stuck"), Answer::Done);
    rounds(&mut post, &mut provider, 5);
    assert_eq!(stuck_now(&mut post), 0);
    assert_eq!(wishes(&mut post), 0);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 1);
    assert_eq!(post.subjects("/").len(), 2);
}

#[test]
fn taking_back_a_move_ends_too_where_a_folder_can_never_be_read() {
    let (mut post, mut provider) = left_after("UID COPY", false);
    provider.refuses = vec!["EXAMINE Trash"];
    for _ in 0..2 {
        rounds(&mut post, &mut provider, 5);
        assert_eq!(stuck_now(&mut post), 1);
        assert_eq!(post.delete("/stuck"), Answer::Done);
    }
    rounds(&mut post, &mut provider, 5);
    assert_eq!(stuck_now(&mut post), 0);
    assert_eq!(wishes(&mut post), 0);
    assert_eq!(post.subjects("/").len(), 2);
}

#[test]
fn taking_back_does_not_move_back_what_the_provider_has_moved() {
    let (mut post, mut provider) = left_after("UID MOVE", false);
    stuck(&mut post);
    assert_eq!(post.delete("/stuck"), Answer::Done);
    rounds(&mut post, &mut provider, 4);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 1);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 0);
    assert_eq!(post.subjects("/?in=trash"), ["Boat"]);
    assert_eq!(post.subjects("/"), ["Plan"]);
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn the_mail_that_stays_is_whole_before_the_other_copy_goes() {
    let (mut post, mut provider, boat) = boat();
    provider.lacks = vec!["MOVE"];
    let deed = post.deed("trash", &[&boat], "inbox", "");
    provider.cut_after(&mut post, "+FLAGS");
    undo(&mut post, deed);
    later(&mut post);
    provider.cut_after(&mut post, "UID EXPUNGE");
    assert_eq!(there(&mut provider, "Trash", "Boat"), 0);
    assert!(!flags(&mut provider, "INBOX").contains("Deleted"));
}

#[test]
fn deleting_for_good_while_it_is_taken_back_counts() {
    let (mut post, mut provider) = left_after("UID COPY", false);
    stuck(&mut post);
    post.delete("/stuck");
    let boat = talk(&mut post, "/?in=trash", "Boat");
    post.deed("delete", &[&boat], "trash", "");
    rounds(&mut post, &mut provider, 5);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 0);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 0);
    assert_eq!(wishes(&mut post), 0);
}

#[test]
fn taking_back_leaves_the_copies_in_other_folders_where_they_are() {
    let (mut post, mut provider) = start(|program| {
        program.append("INBOX", "()", &mail("Boat"));
        program.done("CREATE Keep");
        program.append("Keep", "()", &mail("Boat"));
    });
    let boat = talk(&mut post, "/", "Boat");
    provider.refuses = vec!["SELECT Keep"];
    post.deed("trash", &[&boat], "inbox", "");
    rounds(&mut post, &mut provider, 6);
    assert_eq!(there(&mut provider, "Trash", "Boat"), 1);
    assert_eq!(there(&mut provider, "INBOX", "Boat"), 0);
    assert_eq!(stuck_now(&mut post), 1);
    provider.refuses.clear();
    provider.said.clear();
    assert_eq!(post.delete("/stuck"), Answer::Done);
    rounds(&mut post, &mut provider, 5);
    for word in ["EXPUNGE", "MOVE", "COPY"] {
        assert!(!provider.said.contains(word), "{}", provider.said);
    }
    assert_eq!(there(&mut provider, "Trash", "Boat"), 1);
    assert_eq!(there(&mut provider, "Keep", "Boat"), 1);
    assert_eq!(wishes(&mut post), 0);
}
